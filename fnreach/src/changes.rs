//! `fnreach changes [REV]`: what a change does to the crate's effects. The crate is analyzed
//! twice, as it is in the working tree and as it was at REV (read from git), and every
//! function's effects are compared.
//!
//! A change is reported once, where it enters: for an effect a function gained, follow its
//! witness chain down to the last function that did not have the effect at REV. That function
//! (the origin) makes the new call, or the new direct use; the functions above it gain the
//! effect through it and are listed as the callers that inherit it. Lost effects are traced the
//! same way on REV's chains, and so are effects that became certain or uncertain.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::check::witness_steps;
use crate::model::{Crate, Reason};
use crate::scip::Hunk;

/// How many inheriting callers are named per change (all are counted).
const NAMES_CAP: usize = 8;

fn git(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout)
}

fn git_str(dir: &Path, args: &[&str]) -> Result<String, String> {
    git(dir, args).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// The repository's `.rs` files and `Cargo.toml`s at `rev` (the whole repository, so that
/// path dependencies are there too), written under a new temporary directory. Returns that
/// directory, to remove after, and the crate's directory in it.
pub fn export(root: &Path, rev: &str) -> Result<(PathBuf, PathBuf), String> {
    let list = git(root, &["ls-tree", "-r", "-z", "--name-only", "--full-tree", rev])?;
    let files: Vec<String> = list
        .split(|&b| b == 0)
        .filter_map(|p| std::str::from_utf8(p).ok())
        .filter(|p| p.ends_with(".rs") || *p == "Cargo.toml" || p.ends_with("/Cargo.toml"))
        .map(str::to_string)
        .collect();
    let dir = std::env::temp_dir().join(format!("fnreach-changes-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    // One `cat-file --batch` for every blob, by its path from the top of the repository.
    let prefix = git_str(root, &["rev-parse", "--show-prefix"])?.trim().to_string();
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        // The blobs as stored: a CRLF checkout differs only in line endings, which the body
        // hash ignores.
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git: {e}"))?;
    let input: String = files.iter().map(|f| format!("{rev}:{f}\n")).collect();
    let mut stdin = child.stdin.take().expect("piped");
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let out = child.wait_with_output().map_err(|e| format!("git cat-file: {e}"))?;
    writer.join().map_err(|_| "git cat-file: writer failed")?.map_err(|e| format!("git cat-file: {e}"))?;
    let mut rest: &[u8] = &out.stdout;
    for f in &files {
        let nl = rest.iter().position(|&b| b == b'\n').ok_or("git cat-file: short output")?;
        let header = String::from_utf8_lossy(&rest[..nl]).into_owned();
        rest = &rest[nl + 1..];
        let size: usize = match header.split(' ').collect::<Vec<_>>()[..] {
            [_, "blob", n] => n.parse().map_err(|_| format!("git cat-file: bad header `{header}`"))?,
            _ => return Err(format!("git cat-file {rev}:{f}: {header}")),
        };
        if size > rest.len() {
            return Err("git cat-file: short output".into());
        }
        let p = dir.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).map_err(|e| format!("{}: {e}", p.display()))?;
        std::fs::write(&p, &rest[..size]).map_err(|e| format!("{}: {e}", p.display()))?;
        rest = &rest[(size + 1).min(rest.len())..];
    }
    let krate = dir.join(&prefix);
    Ok((dir, krate))
}

/// The hunks of `git diff -U0 FROM [TO]` (TO: the working tree if None) for the crate's files,
/// by crate-relative path on the TO side.
pub fn hunks(root: &Path, from: &str, to: Option<&str>) -> Result<BTreeMap<String, Vec<Hunk>>, String> {
    let mut args =
        vec!["diff", "-U0", "--no-color", "--no-ext-diff", "--no-renames", "--relative", "--src-prefix=a/", "--dst-prefix=b/", from];
    if let Some(t) = to {
        args.push(t);
    }
    args.extend(["--", "."]);
    let text = git_str(root, &args)?;
    let mut out: BTreeMap<String, Vec<Hunk>> = BTreeMap::new();
    let mut cur: Option<String> = None;
    let num = |s: &str| -> (usize, usize) {
        let (a, b) = s.split_once(',').unwrap_or((s, "1"));
        (a.parse().unwrap_or(0), b.parse().unwrap_or(1))
    };
    for l in text.lines() {
        if let Some(p) = l.strip_prefix("+++ ") {
            cur = p.strip_prefix("b/").map(str::to_string);
        } else if let (Some(f), Some(h)) = (&cur, l.strip_prefix("@@ -")) {
            let Some((old, rest)) = h.split_once(" +") else { continue };
            let Some((new, _)) = rest.split_once(" @@") else { continue };
            let ((os, ol), (ns, nl)) = (num(old), num(new));
            out.entry(f.clone()).or_default().push((os, ol, ns, nl));
        }
    }
    Ok(out)
}

/// Changed `.rs` files of the crate since `base` (the working tree against it).
pub fn changed_files(root: &Path, base: &str) -> Result<Vec<String>, String> {
    Ok(git_str(root, &["diff", "--name-only", "--no-renames", "--relative", base, "--", "."])?
        .lines()
        .filter(|l| l.ends_with(".rs"))
        .map(str::to_string)
        .collect())
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Kind {
    Gained,
    NowSure,
    NowUnsure,
    Lost,
}

impl Kind {
    fn sign(self) -> &'static str {
        match self {
            Kind::Gained => "+",
            Kind::Lost => "-",
            Kind::NowSure | Kind::NowUnsure => "~",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Kind::Gained => "gained",
            Kind::Lost => "lost",
            Kind::NowSure => "now certain",
            Kind::NowUnsure => "now uncertain",
        }
    }
}

/// A function's effect: Some(uncertain?) if it has it.
fn effect(k: &Crate, id: &str, e: &str) -> Option<bool> {
    let f = k.fns.get(id)?;
    f.effects.contains_key(e).then(|| f.unsure.contains(e))
}

/// The crate functions on `id`'s witness chain for `e`, from `id` down.
fn chain_fns(k: &Crate, id: &str, e: &str) -> Vec<String> {
    let mut out = vec![id.to_string()];
    let mut cur = id.to_string();
    for _ in 0..64 {
        match k.fns.get(&cur).and_then(|f| f.effects.get(e)) {
            Some(Reason::Via { callee, .. }) if k.fns.contains_key(callee) && !out.contains(callee) => {
                out.push(callee.clone());
                cur = callee.clone();
            }
            _ => break,
        }
    }
    out
}

pub struct Change {
    kind: Kind,
    effect: String,
    origin: String,
    /// The origin's body or signature changed, or it is new.
    origin_edited: bool,
    /// The chain from the origin, each step with its call site (in the version it is from).
    chain: Vec<(String, Option<String>)>,
    /// Functions that inherit the change through the origin.
    callers: Vec<String>,
}

pub struct Report {
    base: String,
    files: Vec<String>,
    edited: Vec<String>,
    added: Vec<String>,
    removed: Vec<String>,
    changes: Vec<Change>,
    /// Edited or added functions whose effects did not change.
    same: Vec<String>,
    /// Changed files that are not part of the crate fnreach read (another target, such as a
    /// binary's own modules, or files no module declares).
    outside: Vec<String>,
    note: Option<String>,
}

/// Compare `old` (the crate at `base`) with `new` (the working tree).
pub fn compare(old: &Crate, new: &Crate, base: &str, files: Vec<String>, note: Option<String>) -> Report {
    // Closures are named by line, so an edit above one renames it: they count as part of the
    // function they are written in, whose body and effects include theirs.
    let ids: BTreeSet<&String> =
        old.fns.values().chain(new.fns.values()).filter(|f| f.owner.is_none()).map(|f| &f.id).collect();
    let (mut edited, mut added, mut removed) = (vec![], vec![], vec![]);
    for id in &ids {
        match (old.fns.get(*id), new.fns.get(*id)) {
            (Some(o), Some(n)) if o.body_hash != n.body_hash || o.sig_norm != n.sig_norm => edited.push((*id).clone()),
            (None, Some(_)) => added.push((*id).clone()),
            (Some(_), None) => removed.push((*id).clone()),
            _ => {}
        }
    }
    let touched: BTreeSet<&String> = edited.iter().chain(&added).collect();

    // Every (function, effect) that changed, grouped by kind, effect and origin.
    let mut groups: BTreeMap<(Kind, String, String), Vec<String>> = BTreeMap::new();
    let mut changed_fns: BTreeSet<String> = BTreeSet::new();
    for id in &ids {
        let effs: BTreeSet<&String> = [old, new].iter().filter_map(|k| k.fns.get(*id)).flat_map(|f| f.effects.keys()).collect();
        for e in effs {
            let kind = match (effect(old, id, e), effect(new, id, e)) {
                (None, Some(_)) => Kind::Gained,
                (Some(_), None) => Kind::Lost,
                (Some(true), Some(false)) => Kind::NowSure,
                (Some(false), Some(true)) => Kind::NowUnsure,
                _ => continue,
            };
            changed_fns.insert((*id).clone());
            // A function on the chain changed the same way if its own effect changed that way:
            // the origin is the last such function (below it, the effect was already there).
            let same = |f: &str| match kind {
                Kind::Gained => effect(old, f, e).is_none(),
                Kind::Lost => effect(new, f, e).is_none(),
                Kind::NowSure => effect(old, f, e) == Some(true),
                Kind::NowUnsure => effect(old, f, e) == Some(false),
            };
            let k = if kind == Kind::Lost { old } else { new };
            let origin = chain_fns(k, id, e).into_iter().rev().find(|f| same(f)).unwrap_or_else(|| (*id).clone());
            groups.entry((kind, e.clone(), origin)).or_default().push((*id).clone());
        }
    }
    let gone: BTreeSet<&String> = removed.iter().collect();
    let mut changes: Vec<Change> = groups
        .into_iter()
        // A removed function loses every effect it had; that says nothing when no function
        // that is still there loses the effect with it (`removed` lists it already).
        .filter(|((kind, _, _), members)| !(*kind == Kind::Lost && members.iter().all(|m| gone.contains(m))))
        .map(|((kind, effect, origin), members)| {
            let k = if kind == Kind::Lost { old } else { new };
            let mut callers: Vec<String> = members.into_iter().filter(|m| *m != origin).collect();
            callers.sort_by_key(|a| (!k.fns.get(a).is_some_and(|f| f.is_pub), a.clone()));
            Change {
                chain: witness_steps(k, &origin, &effect),
                origin_edited: touched.contains(&origin),
                kind,
                effect,
                origin,
                callers,
            }
        })
        .collect();
    // Gains first, then by how many functions inherit the change.
    changes.sort_by_key(|c| (c.kind, std::cmp::Reverse(c.callers.len()), c.origin.clone()));
    let same = touched.into_iter().filter(|id| !changed_fns.contains(*id)).cloned().collect();
    let read: BTreeSet<String> = [old, new]
        .iter()
        .flat_map(|k| {
            k.modules.values().map(move |m| m.file.strip_prefix(&k.root).unwrap_or(&m.file).to_string_lossy().replace('\\', "/"))
        })
        .collect();
    let outside = files.iter().filter(|f| !read.contains(f.as_str())).cloned().collect();
    Report { base: base.to_string(), files, edited, added, removed, changes, same, outside, note }
}

fn names(k: &Crate, ids: &[String]) -> String {
    let shown: Vec<&str> = ids.iter().take(NAMES_CAP).map(String::as_str).collect();
    let more = ids.len().saturating_sub(NAMES_CAP);
    let pubs = ids.iter().filter(|i| k.fns.get(*i).is_some_and(|f| f.is_pub)).count();
    format!(
        "{} function{} ({pubs} pub): {}{}",
        ids.len(),
        if ids.len() == 1 { "" } else { "s" },
        shown.join(", "),
        if more > 0 { format!(", and {more} more") } else { String::new() }
    )
}

fn plural(n: usize, w: &str) -> String {
    format!("{n} {w}{}", if n == 1 { "" } else { "s" })
}

impl Report {
    /// Files under these directories (path dependencies, relative to the crate) were compared
    /// too, through the effects of the calls into them.
    pub fn also_read(&mut self, dirs: &[String]) {
        self.outside.retain(|f| !dirs.iter().any(|d| f.starts_with(&format!("{}/", d.trim_end_matches('/')))));
    }
}

pub fn render(r: &Report, old: &Crate, new: &Crate) -> String {
    let mut out = format!(
        "fnreach changes since {}: {} changed; {} edited, {} added, {} removed.\n",
        r.base,
        plural(r.files.len(), "file"),
        plural(r.edited.len(), "function"),
        r.added.len(),
        r.removed.len()
    );
    if let Some(n) = &r.note {
        out.push_str(&format!("({n})\n"));
    }
    if !r.outside.is_empty() {
        out.push_str(&format!(
            "Not compared, outside the crate fnreach reads (such as a binary target's own files): {}\n",
            r.outside.join(", ")
        ));
    }
    if r.changes.is_empty() {
        out.push_str("\nNo function's effects changed.\n");
    }
    // Changes with the same kind, origin and first step (one new call that brings several
    // effects) are one entry.
    let mut entries: Vec<(&Change, Vec<&Change>)> = vec![];
    for c in &r.changes {
        let key = |x: &Change| (x.kind, x.origin.clone(), x.chain.first().cloned());
        match entries.iter_mut().find(|(head, _)| key(head) == key(c)) {
            Some((_, all)) => all.push(c),
            None => entries.push((c, vec![c])),
        }
    }
    // Certain changes first; those that hold only if a call matched by name goes where it may
    // (an uncertain `?` effect) after them.
    let unsure = |c: &Change| {
        let k = if c.kind == Kind::Lost { old } else { new };
        c.kind != Kind::NowUnsure && effect(k, &c.origin, &c.effect) == Some(true)
    };
    entries.sort_by_key(|(_, all)| all.iter().all(|x| unsure(x)));
    for (c, all) in &entries {
        let k = if c.kind == Kind::Lost { old } else { new };
        let labels: Vec<String> = all
            .iter()
            .map(|x| match x.kind {
                Kind::Lost if effect(old, &x.origin, &x.effect) == Some(true) => format!("{}?", x.effect),
                Kind::Lost => x.effect.clone(),
                Kind::NowUnsure => format!("{} -> {}?", x.effect, x.effect),
                Kind::NowSure => format!("{}? -> {}", x.effect, x.effect),
                Kind::Gained if effect(new, &x.origin, &x.effect) == Some(true) => format!("{}?", x.effect),
                Kind::Gained => x.effect.clone(),
            })
            .collect();
        let label = if labels.len() == 1 { labels[0].clone() } else { format!("{{{}}}", labels.join(", ")) };
        let how = if r.added.contains(&c.origin) {
            "new function"
        } else if r.removed.contains(&c.origin) {
            "removed"
        } else if c.origin_edited {
            "edited"
        } else {
            "not edited: something it calls changed, in a dependency, or a call resolves differently"
        };
        out.push_str(&format!("
{} {label}  {} at {}  ({how})
", c.kind.sign(), c.kind.name(), c.origin));
        let site = c.chain.first().and_then(|(_, s)| s.as_deref()).map(|s| format!("   (call at {s})")).unwrap_or_default();
        let (verb, at) = if c.kind == Kind::Lost { ("was", format!(" [at {}]", r.base)) } else { ("now", String::new()) };
        let step = if all.len() == 1 {
            crate::render::short_witness(&c.chain.iter().map(|(h, _)| h.clone()).collect::<Vec<_>>())
        } else {
            c.chain.first().map(|(h, _)| h.clone()).unwrap_or_default()
        };
        out.push_str(&format!("    {verb}: {step}{site}{at}
"));
        if all.len() > 1 && c.kind != Kind::Lost {
            out.push_str(&format!("    (each effect's whole chain: fnreach show {} --effect NAME)
", c.origin));
        }
        let mut callers: Vec<String> = all.iter().flat_map(|x| x.callers.iter().cloned()).collect();
        callers.sort_by_key(|a| (!k.fns.get(a).is_some_and(|f| f.is_pub), a.clone()));
        callers.dedup();
        if !callers.is_empty() {
            out.push_str(&format!("    inherited by {}
", names(k, &callers)));
        }
    }
    if !r.same.is_empty() {
        out.push_str(&format!("\nEdited or added, effects unchanged: {}\n", names(new, &r.same)));
    }
    if !r.removed.is_empty() {
        out.push_str(&format!("Removed: {}\n", names(old, &r.removed)));
    }
    out
}

pub fn json(r: &Report) -> String {
    let changes: Vec<serde_json::Value> = r
        .changes
        .iter()
        .map(|c| {
            serde_json::json!({
                "kind": c.kind.name(), "effect": c.effect, "origin": c.origin, "origin_edited": c.origin_edited,
                "chain": c.chain.iter().map(|(h, s)| serde_json::json!({"step": h, "site": s})).collect::<Vec<_>>(),
                "callers": c.callers,
            })
        })
        .collect();
    serde_json::to_string_pretty(&serde_json::json!({
        "base": r.base, "files": r.files, "edited": r.edited, "added": r.added, "removed": r.removed,
        "changes": changes, "unchanged": r.same, "not_analyzed": r.outside, "note": r.note,
    }))
    .expect("json")
}

/// `changes --sarif`: one result per effect gained or made certain, at the call that brings it
/// into its origin. Effects in `fail_on` are errors; lost effects are not findings.
pub fn sarif(r: &Report, new: &Crate, fail_on: &[String], prefix: &str) -> String {
    let findings: Vec<crate::sarif::Finding> = r
        .changes
        .iter()
        .filter(|c| matches!(c.kind, Kind::Gained | Kind::NowSure))
        .map(|c| {
            let (rule, what) = match c.kind {
                Kind::Gained => ("fnreach/gained", "gains"),
                _ => ("fnreach/now-certain", "now certainly has"),
            };
            let mut message = format!("`{}` {what} `{}` since {}", c.origin, c.effect, r.base);
            if !c.callers.is_empty() {
                message.push_str(&format!("; inherited by {}", names(new, &c.callers)));
            }
            let chain: Vec<&str> = c.chain.iter().map(|(h, _)| h.as_str()).collect();
            if !chain.is_empty() {
                message.push_str(&format!(". Chain: {}", chain.join(" -> ")));
            }
            crate::sarif::Finding {
                rule: rule.to_string(),
                level: if fail_on.contains(&c.effect) {
                    "error"
                } else if c.kind == Kind::Gained {
                    "warning"
                } else {
                    "note"
                },
                message,
                at: crate::sarif::effect_site(new, &c.origin, &c.effect).or_else(|| crate::sarif::node_site(new, &c.origin)),
            }
        })
        .collect();
    let rules: Vec<(&str, &str)> =
        ["fnreach/gained", "fnreach/now-certain"].iter().map(|id| (*id, crate::sarif::rule_text(id))).collect();
    crate::sarif::render(&findings, &rules, prefix)
}

/// Whether a change gains one of `effects`, or makes one certain (for `--fail-on`).
pub fn fails(r: &Report, effects: &[String]) -> bool {
    r.changes.iter().any(|c| matches!(c.kind, Kind::Gained | Kind::NowSure) && effects.contains(&c.effect))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn krate(name: &str, store: &str) -> Crate {
        let dir = std::env::temp_dir().join(format!("fnreach-test-changes-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            "pub mod store;\npub fn run() { store::save(\"x\"); }\npub fn other() -> usize { store::size() }\n",
        )
        .unwrap();
        std::fs::write(dir.join("src/store.rs"), store).unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        crate::analyze::analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let _ = std::fs::remove_dir_all(&dir);
        k
    }

    #[test]
    fn a_change_is_reported_where_it_enters_with_its_inheritors() {
        let old = krate(
            "old",
            "pub fn save(s: &str) { helper(s); }\nfn helper(s: &str) { let _ = s.len(); }\n\
             pub fn size() -> usize { std::fs::metadata(\"a\").map(|m| m.len() as usize).unwrap_or(0) }\n\
             pub fn gone() { std::process::Command::new(\"ls\").status().ok(); }\n",
        );
        let new = krate(
            "new",
            "pub fn save(s: &str) { helper(s); }\nfn helper(s: &str) { std::fs::write(\"o\", s).ok(); }\n\
             pub fn size() -> usize { 0 }\npub fn fresh() { std::process::Command::new(\"ls\").status().ok(); }\n",
        );
        let r = compare(&old, &new, "HEAD", vec!["src/store.rs".into()], None);
        let find = |kind: Kind, e: &str| r.changes.iter().find(|c| c.kind == kind && c.effect == e).unwrap();
        let w = find(Kind::Gained, "fs.write");
        assert_eq!(w.origin, "crate::store::helper");
        assert!(w.origin_edited);
        assert_eq!(w.callers, ["crate::run", "crate::store::save"]);
        assert_eq!(find(Kind::Gained, "process").origin, "crate::store::fresh");
        let l = find(Kind::Lost, "fs.read");
        assert_eq!((l.origin.as_str(), l.callers.as_slice()), ("crate::store::size", &["crate::other".to_string()][..]));
        assert_eq!(r.added, ["crate::store::fresh"]);
        assert_eq!(r.removed, ["crate::store::gone"]);
        assert!(!r.changes.iter().any(|c| c.origin == "crate::store::gone"));
        assert_eq!(r.edited, ["crate::store::helper", "crate::store::size"]);
        assert!(fails(&r, &["fs.write".into()]) && !fails(&r, &["net".into()]));
        let s: serde_json::Value = serde_json::from_str(&sarif(&r, &new, &["fs.write".into()], "crates/demo/")).unwrap();
        let results = s["runs"][0]["results"].as_array().unwrap();
        let w = results.iter().find(|x| x["message"]["text"].as_str().unwrap().contains("`fs.write`")).unwrap();
        assert_eq!(w["level"], "error");
        assert_eq!(w["locations"][0]["physicalLocation"]["artifactLocation"]["uri"], "crates/demo/src/store.rs");
        assert_eq!(w["locations"][0]["physicalLocation"]["region"]["startLine"], 2);
        assert!(results.iter().all(|x| !x["message"]["text"].as_str().unwrap().contains("fs.read")));
        assert!(r.outside.is_empty());
        let r = compare(&old, &new, "HEAD", vec!["src/store.rs".into(), "src/bin/tool.rs".into()], None);
        assert_eq!(r.outside, ["src/bin/tool.rs"]);
    }
}
