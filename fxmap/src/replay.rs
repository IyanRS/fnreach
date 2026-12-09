//! History replay: re-derive the tree at every first-parent commit of a repo
//! and measure how summaries change. No LLM involved.
//!
//! The question: if an agent keeps the coarse view (module summaries) in
//! context across commits, how much of it goes stale per commit, compared to
//! keeping raw files?

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::analyze::analyze;
use crate::lock::{compare, Change};
use crate::model::*;
use crate::parse::load_crate;

pub struct Opts {
    pub repo: PathBuf,
    pub subdir: String,
    pub limit: Option<usize>,
    pub out: PathBuf,
}

struct Snap {
    facts: Facts,
    file: String,
    is_mod: bool,
    parent: Option<String>,
}

#[derive(Default)]
struct Row {
    idx: usize,
    sha: String,
    date: String,
    status: &'static str,
    rs_changed: usize,
    changed_bytes: u64,
    src_bytes: u64,
    changed_nontest: u64,
    src_nontest: u64,
    diff_bytes: u64,
    fns: usize,
    mods: usize,
    fn_body_only: usize,
    fn_summary: usize,
    fn_new: usize,
    fn_removed: usize,
    mod_summary: usize,
    mod_iface: usize,
    mod_effects: usize,
    mod_errors: usize,
    mod_new: usize,
    mod_removed: usize,
    root_changed: bool,
    propagated_outside: usize,
    max_height: usize,
    coarse_chars: u64,
    coarse_invalid_chars: u64,
    warnings: usize,
}

const HEADER: &str = "idx,sha,date,status,rs_changed,changed_bytes,src_bytes,changed_nontest,src_nontest,diff_bytes,fns,mods,fn_body_only,fn_summary,fn_new,fn_removed,mod_summary,mod_iface,mod_effects,mod_errors,mod_new,mod_removed,root_changed,propagated_outside,max_height,coarse_chars,coarse_invalid_chars,warnings";

impl Row {
    fn csv(&self) -> String {
        format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.idx, self.sha, self.date, self.status, self.rs_changed, self.changed_bytes, self.src_bytes,
            self.changed_nontest, self.src_nontest, self.diff_bytes,
            self.fns, self.mods, self.fn_body_only, self.fn_summary, self.fn_new, self.fn_removed,
            self.mod_summary, self.mod_iface, self.mod_effects, self.mod_errors, self.mod_new, self.mod_removed,
            self.root_changed as u8, self.propagated_outside, self.max_height, self.coarse_chars,
            self.coarse_invalid_chars, self.warnings
        )
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// What a reader holding the coarse view sees for a module: its line plus
/// its interface. Characters are a proxy for tokens (~4 chars per token).
fn coarse_len(id: &str, f: &Facts) -> u64 {
    let mut n = id.len() + 2;
    n += f.effects.iter().map(|e| e.len() + 2).sum::<usize>() + 10;
    n += f.errors.iter().map(|e| e.len() + 2).sum::<usize>();
    n += f.interface.iter().map(|l| l.len() + 5).sum::<usize>();
    n as u64
}

/// (bytes, estimated bytes excluding `#[cfg(test)]` code) of a source file.
fn file_bytes(k: &Crate, f: &Path) -> (u64, u64) {
    let Ok(text) = std::fs::read_to_string(f) else { return (0, 0) };
    let all = text.len() as u64;
    let lines = text.lines().count().max(1);
    let test = k.test_lines.get(f).copied().unwrap_or(0).min(lines);
    (all, all * (lines - test) as u64 / lines as u64)
}

fn snapshot(k: &Crate) -> BTreeMap<String, Snap> {
    let mut out = BTreeMap::new();
    for (id, _) in k.tree_order() {
        let (file, is_mod) = match k.modules.get(&id) {
            Some(m) => (k.rel(&m.file), true),
            None => (k.rel(&k.fns[&id].file), false),
        };
        out.insert(id.clone(), Snap { facts: k.facts(&id).unwrap(), file, is_mod, parent: k.parent_of(&id) });
    }
    out
}

pub fn replay(o: &Opts) -> Result<String, String> {
    let repo = o.repo.canonicalize().map_err(|e| format!("{}: {e}", o.repo.display()))?;
    // Windows returns `\\?\C:\...`, which git does not accept.
    let repo = PathBuf::from(repo.to_string_lossy().trim_start_matches(r"\\?\").to_string());
    let log = git(&repo, &["log", "--first-parent", "--reverse", "--format=%H %cs", "HEAD"])?;
    let mut commits: Vec<(String, String)> =
        log.lines().filter_map(|l| l.split_once(' ')).map(|(a, b)| (a.to_string(), b.to_string())).collect();
    if let Some(n) = o.limit {
        let skip = commits.len().saturating_sub(n);
        commits.drain(..skip);
    }
    let name = repo.file_name().and_then(|s| s.to_str()).unwrap_or("repo");
    let wt = repo.with_file_name(format!("{name}-replay"));
    if !wt.exists() {
        let wts = wt.to_string_lossy().into_owned();
        git(&repo, &["worktree", "add", "--detach", "-f", &wts, &commits[0].0])?;
    }
    let crate_root = wt.join(&o.subdir);
    let src_prefix = if o.subdir == "." || o.subdir.is_empty() { "src/".to_string() } else { format!("{}/src/", o.subdir.trim_end_matches('/')) };

    let mut rows: Vec<Row> = vec![];
    let mut prev: Option<(String, BTreeMap<String, Snap>)> = None;
    let total = commits.len();
    for (i, (sha, date)) in commits.iter().enumerate() {
        let mut row = Row { idx: i, sha: sha[..10].to_string(), date: date.clone(), ..Default::default() };
        let changed: Vec<String> = match &prev {
            Some((psha, _)) => git(&repo, &["diff", "--name-only", psha, sha, "--", &src_prefix])?
                .lines()
                .filter(|l| l.ends_with(".rs"))
                .map(|l| l.strip_prefix(&src_prefix).map(|s| format!("src/{s}")).unwrap_or_else(|| l.to_string()))
                .collect(),
            None => vec![],
        };
        if prev.is_some() && changed.is_empty() {
            row.status = "no-src-change";
            rows.push(row);
            prev.as_mut().unwrap().0 = sha.clone();
            continue;
        }
        git(&wt, &["checkout", "-q", "--detach", "-f", sha])?;
        let mut k = match load_crate(&crate_root) {
            Ok(k) => k,
            Err(e) => {
                row.status = "load-error";
                eprintln!("[{i}/{total}] {}: {e}", &sha[..10]);
                rows.push(row);
                // Keep comparing against the last good snapshot.
                if let Some(p) = prev.as_mut() {
                    p.0 = sha.clone();
                }
                continue;
            }
        };
        analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let snap = snapshot(&k);
        row.warnings = k.warnings.len();
        row.fns = k.fns.len();
        row.mods = k.modules.len();
        let files: BTreeSet<&PathBuf> = k.modules.values().map(|m| &m.file).collect();
        for f in &files {
            let (all, nontest) = file_bytes(&k, f);
            row.src_bytes += all;
            row.src_nontest += nontest;
        }
        row.rs_changed = changed.len();
        for f in &changed {
            let (all, nontest) = file_bytes(&k, &crate_root.join(f));
            row.changed_bytes += all;
            row.changed_nontest += nontest;
        }
        if let Some((psha, _)) = &prev {
            row.diff_bytes = git(&repo, &["diff", psha, sha, "--", &src_prefix])?.len() as u64;
        }
        row.coarse_chars = snap.iter().filter(|(_, s)| s.is_mod).map(|(id, s)| coarse_len(id, &s.facts)).sum();

        match &prev {
            None => row.status = "baseline",
            Some((_, old)) => {
                row.status = "analyzed";
                measure(&mut row, old, &snap, &changed);
            }
        }
        if i % 100 == 0 {
            eprintln!("[{i}/{total}] {} {}", &sha[..10], date);
        }
        rows.push(row);
        prev = Some((sha.clone(), snap));
    }

    let mut csv = String::from(HEADER);
    csv.push('\n');
    for r in &rows {
        csv.push_str(&r.csv());
        csv.push('\n');
    }
    if let Some(dir) = o.out.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&o.out, csv).map_err(|e| format!("{}: {e}", o.out.display()))?;
    Ok(summarize(&rows))
}

fn measure(row: &mut Row, old: &BTreeMap<String, Snap>, new: &BTreeMap<String, Snap>, changed: &[String]) {
    let changed: BTreeSet<&str> = changed.iter().map(String::as_str).collect();
    let mut summary_changed: BTreeSet<&str> = BTreeSet::new();
    for (id, s) in new {
        match old.get(id) {
            None => {
                summary_changed.insert(id);
                if s.is_mod {
                    row.mod_new += 1;
                    row.coarse_invalid_chars += coarse_len(id, &s.facts);
                } else {
                    row.fn_new += 1;
                }
            }
            Some(o) => match compare(&o.facts, &s.facts) {
                Change::Same | Change::New => {}
                Change::BodyOnly => row.fn_body_only += 1,
                Change::Summary(d) => {
                    summary_changed.insert(id);
                    if !changed.contains(s.file.as_str()) {
                        row.propagated_outside += 1;
                    }
                    if s.is_mod {
                        row.mod_summary += 1;
                        row.coarse_invalid_chars += coarse_len(id, &s.facts);
                        row.mod_iface += d.iter().any(|x| x.starts_with("interface")) as usize;
                        row.mod_effects += d.iter().any(|x| x.starts_with("effects")) as usize;
                        row.mod_errors += d.iter().any(|x| x.starts_with("errors")) as usize;
                        if id == "crate" {
                            row.root_changed = true;
                        }
                    } else {
                        row.fn_summary += 1;
                    }
                }
            },
        }
    }
    for (id, s) in old.iter().filter(|(id, _)| !new.contains_key(*id)) {
        if s.is_mod {
            row.mod_removed += 1;
            row.coarse_invalid_chars += coarse_len(id, &s.facts);
        } else {
            row.fn_removed += 1;
        }
    }
    // How many levels up did each changed function's summary change travel?
    for id in summary_changed.iter().filter(|id| new.get(**id).is_some_and(|s| !s.is_mod)) {
        let mut h = 0;
        let mut cur = new[*id].parent.clone();
        while let Some(p) = cur {
            if !summary_changed.contains(p.as_str()) {
                break;
            }
            h += 1;
            cur = new[&p].parent.clone();
        }
        row.max_height = row.max_height.max(h);
    }
}

fn pct(n: usize, d: usize) -> String {
    if d == 0 { "-".into() } else { format!("{:.1}%", 100.0 * n as f64 / d as f64) }
}

fn median(mut v: Vec<f64>) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

fn mean(v: &[f64]) -> f64 {
    if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 }
}

fn summarize(rows: &[Row]) -> String {
    let mut s = String::new();
    let count = |st: &str| rows.iter().filter(|r| r.status == st).count();
    let a: Vec<&Row> = rows.iter().filter(|r| r.status == "analyzed").collect();
    let n = a.len();
    let _ = writeln!(s, "commits: {} (analyzed with src changes: {n}, no src change: {}, load errors: {})", rows.len(), count("no-src-change"), count("load-error"));
    if let Some(last) = rows.iter().rev().find(|r| r.fns > 0) {
        let _ = writeln!(s, "final size: {} fns, {} modules, {} KB of source, coarse view {} KB", last.fns, last.mods, last.src_bytes / 1024, last.coarse_chars / 1024);
    }
    let none = a.iter().filter(|r| r.fn_summary + r.fn_new + r.fn_removed + r.mod_summary + r.mod_new + r.mod_removed == 0).count();
    let fn_only = a.iter().filter(|r| r.fn_summary + r.fn_new + r.fn_removed > 0 && r.mod_summary + r.mod_new + r.mod_removed == 0).count();
    let mod_ch = a.iter().filter(|r| r.mod_summary + r.mod_new + r.mod_removed > 0).count();
    let root = a.iter().filter(|r| r.root_changed).count();
    let _ = writeln!(s, "\nper commit that touched src (n={n}):");
    let _ = writeln!(s, "  no summary changed anywhere (bodies/comments/formatting only): {}", pct(none, n));
    let _ = writeln!(s, "  some fn summary changed, no module summary changed:           {}", pct(fn_only, n));
    let _ = writeln!(s, "  at least one module summary changed (or module added/removed): {}", pct(mod_ch, n));
    let _ = writeln!(s, "  crate root summary changed:                                     {}", pct(root, n));
    let iface = a.iter().filter(|r| r.mod_iface > 0).count();
    let eff = a.iter().filter(|r| r.mod_effects > 0).count();
    let err = a.iter().filter(|r| r.mod_errors > 0).count();
    let _ = writeln!(s, "  module summary change kinds (commits): interface {}, effects {}, errors {}", pct(iface, n), pct(eff, n), pct(err, n));
    let prop = a.iter().filter(|r| r.propagated_outside > 0).count();
    let _ = writeln!(s, "  summaries changed in files the commit did not touch:           {}", pct(prop, n));

    let coarse_frac: Vec<f64> = a.iter().map(|r| r.coarse_invalid_chars as f64 / r.coarse_chars.max(1) as f64).collect();
    let file_frac: Vec<f64> = a.iter().map(|r| r.changed_bytes as f64 / r.src_bytes.max(1) as f64).collect();
    let coarse_abs: Vec<f64> = a.iter().map(|r| r.coarse_invalid_chars as f64 / 4.0).collect();
    let file_abs: Vec<f64> = a.iter().map(|r| r.changed_bytes as f64 / 4.0).collect();
    let file_nt_abs: Vec<f64> = a.iter().map(|r| r.changed_nontest as f64 / 4.0).collect();
    let diff_abs: Vec<f64> = a.iter().map(|r| r.diff_bytes as f64 / 4.0).collect();
    let held_nt: Vec<f64> = a.iter().map(|r| r.src_nontest as f64 / 4.0).collect();
    let file_nt_frac: Vec<f64> = a.iter().map(|r| r.changed_nontest as f64 / r.src_nontest.max(1) as f64).collect();
    let held_coarse: Vec<f64> = a.iter().map(|r| r.coarse_chars as f64 / 4.0).collect();
    let held_files: Vec<f64> = a.iter().map(|r| r.src_bytes as f64 / 4.0).collect();
    let _ = writeln!(s, "\ncontext held vs invalidated per commit (tokens ~ chars/4)      median      mean");
    let _ = writeln!(s, "  held:        coarse view (all module summaries)         {:>9.0} {:>9.0}", median(held_coarse.clone()), mean(&held_coarse));
    let _ = writeln!(s, "  held:        raw files (all of src/)                    {:>9.0} {:>9.0}", median(held_files.clone()), mean(&held_files));
    let _ = writeln!(s, "  held:        raw files without inline tests (estimate)  {:>9.0} {:>9.0}", median(held_nt.clone()), mean(&held_nt));
    let _ = writeln!(s, "  invalidated: coarse view                                {:>9.0} {:>9.0}", median(coarse_abs.clone()), mean(&coarse_abs));
    let _ = writeln!(s, "  invalidated: raw files (changed files re-read)          {:>9.0} {:>9.0}", median(file_abs.clone()), mean(&file_abs));
    let _ = writeln!(s, "  invalidated: changed files without inline tests          {:>9.0} {:>9.0}", median(file_nt_abs.clone()), mean(&file_nt_abs));
    let _ = writeln!(s, "  update by reading the git diff (3 lines of context)     {:>9.0} {:>9.0}", median(diff_abs.clone()), mean(&diff_abs));
    let _ = writeln!(s, "  invalidated share: coarse view                          {:>8.1}% {:>8.1}%", 100.0 * median(coarse_frac.clone()), 100.0 * mean(&coarse_frac));
    let _ = writeln!(s, "  invalidated share: raw files                            {:>8.1}% {:>8.1}%", 100.0 * median(file_frac.clone()), 100.0 * mean(&file_frac));
    let _ = writeln!(s, "  invalidated share: raw files without inline tests       {:>8.1}% {:>8.1}%", 100.0 * median(file_nt_frac.clone()), 100.0 * mean(&file_nt_frac));
    let heights: BTreeMap<usize, usize> = a.iter().fold(BTreeMap::new(), |mut m, r| {
        *m.entry(r.max_height).or_insert(0) += 1;
        m
    });
    let _ = writeln!(s, "\nmax levels a fn summary change travelled up (commits): {heights:?}");
    s
}
