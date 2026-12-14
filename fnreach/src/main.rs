//! `fnreach`: what each function of a Rust crate can do through any chain of calls
//! (its effects: fs, net, process, env, ...), with the call chain as evidence.
//!
//! Bottom-up, every node's summary (interface, effects, errors) is derived
//! deterministically from code, and a change only propagates upward while the
//! summary keeps changing. Top-down, `fnreach.toml` declares what each node is for
//! and may do; code is checked against it, and when a node's spec changes its
//! children are marked stale until reviewed.

mod analyze;
mod changes;
mod check;
mod deps;
mod hash;
mod lock;
mod model;
mod overview;
mod typeflow;
mod parse;
mod query;
mod render;
mod replay;
mod sarif;
mod scaffold;
mod scip;
mod spec;

use std::path::PathBuf;
use std::process::ExitCode;

use check::Severity;

const HELP: &str = "\
fnreach: effect maps of a Rust crate (what each function can do through any chain of calls)

usage: fnreach [--root DIR] [--scip FILE] <command> [args]

commands:
  overview           the crate's design on one screen: its parts and the calls between
                     them, entry points, dispatching `match`es, central types, shared
                     functions. Start here in a crate you do not know
  type NAME          where values of one of the crate's types come from and go: the
                     functions that make one, take one (`&mut`, `&`, by value), the struct
                     fields that hold one, its methods by callers from other parts
  tree [--from MOD] [--depth N] [--all] [--json]
                     zoomable summary tree (pub items only unless --all)
  show NODE.. [--full] [--effect NAME[,NAME..]]
                     nodes in detail (several in one run): each effect with every
                     place it happens, what is not ruled out and the calls that
                     hinges on, its own calls (the condition each is under and the
                     effects it brings), callers. --effect: the call chain to an
                     effect (several: `net,process`), with the code at each step;
                     --full: all
  in FILE [A B]      the functions defined in FILE (lines A to B), one line each:
                     effects, number of callers and callees
  in [FILE] --json   the same for every function (or FILE's), with spans, as JSON
  callers NODE [--depth N] [--full]
                     who calls NODE, as a tree upward (all of it when short), then every
                     transitive caller by module: what a change to NODE can affect
  path FROM TO       a shortest call chain from FROM to TO, with each call site
  check [--sarif]    spec vs code, stale reviews, stale docs (exit 1 on errors);
                     --sarif: as SARIF 2.1.0, for code scanning
  changes [REV] [--json | --sarif] [--fail-on E,..]
                     what the working tree's changes since REV (default HEAD) do to
                     effects: each effect gained, lost or made (un)certain, where it
                     enters (the function that makes the new call) and which callers
                     inherit it. --fail-on net,process: exit 1 if one is gained.
                     --sarif: gains as SARIF 2.1.0 results (--fail-on ones as errors)
  diff               which summaries changed since the last snapshot, and where
                     propagation stopped
  snapshot           accept current facts into fnreach.lock.json
  ack NODE.. [-r]    mark nodes reviewed against their parent's current spec
                     (-r: the whole subtree)
  scaffold           create modules/items declared in fnreach.toml as todo!() stubs
  replay --repo DIR [--crate SUBDIR] [--limit N] [--out FILE.csv]
                     re-derive the tree at every first-parent commit of a git
                     repo and measure how summaries change (no LLM involved)

NODE is a path like crate::storage or crate::model::Note::new, a unique tail
of one (Note::new), or FILE.rs:LINE for the function holding that line. For callers and path, a module stands for all its functions.
callers also takes a dependency's function (cargo_util::paths::remove_dir_all): this crate's
calls of it that lead to an effect.
--assume NAME=true|false (anywhere, repeatable): read this crate's `if`s on a variable,
field or argument-less method named NAME as having that value (`--assume dry_run=true`;
`--assume spec.is_empty=true` for `opts.spec.is_empty()` but not other `is_empty()`s).
DIR is the crate root (with Cargo.toml, src/ and fnreach.toml); default: current dir.
FILE is a SCIP index of the crate (`rust-analyzer scip DIR`). With it, calls are
resolved by rust-analyzer instead of by name, so effects and callers are exact
for the code the index covers (the target it was made for).
--scip-rev REV says the index was made at git revision REV: lines of files edited since
are looked up where they were then (changed lines resolve by name). `changes` assumes
the index is of its REV unless --scip-rev says otherwise.
";

fn main() -> ExitCode {
    // Parsing and the call graph walks recurse as deep as the code nests; Windows gives the
    // main thread 1 MiB, which a debug build of a large crate can outgrow.
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(real_main)
        .expect("spawning the main thread")
        .join()
        .unwrap_or(ExitCode::FAILURE)
}

fn real_main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            // On stdout, where the answer would have been: agents drop stderr to hide the
            // warnings, and an ambiguous name then left them with no output at all.
            println!("fnreach: {e}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut root = PathBuf::from(".");
    if let Some(i) = args.iter().position(|a| a == "--root") {
        root = PathBuf::from(args.get(i + 1).ok_or("--root needs a value")?);
        args.drain(i..i + 2);
    }
    let mut scip_path = None;
    if let Some(i) = args.iter().position(|a| a == "--scip") {
        scip_path = Some(PathBuf::from(args.get(i + 1).ok_or("--scip needs a value")?));
        args.drain(i..i + 2);
    }
    let mut scip_rev = None;
    if let Some(i) = args.iter().position(|a| a == "--scip-rev") {
        scip_rev = Some(args.get(i + 1).ok_or("--scip-rev needs a value")?.clone());
        args.drain(i..i + 2);
    }
    // `--assume NAME=true|false` (repeatable, anywhere): read the crate as if those conditions
    // had that value.
    let mut assume = vec![];
    while let Some(i) = args.iter().position(|a| a == "--assume") {
        let v = args.get(i + 1).ok_or("--assume needs NAME=true or NAME=false")?.clone();
        let (n, b) = v.split_once('=').ok_or("--assume needs NAME=true or NAME=false")?;
        let b: bool = b.parse().map_err(|_| format!("--assume {v}: the value is true or false"))?;
        assume.push((n.trim().to_string(), b));
        args.drain(i..i + 2);
    }
    let Some(cmd) = args.first().cloned() else {
        print!("{HELP}");
        return Ok(ExitCode::SUCCESS);
    };
    // Asked for before any crate is read: no crate root is needed for it.
    if matches!(cmd.as_str(), "help" | "--help" | "-h") {
        print!("{HELP}");
        return Ok(ExitCode::SUCCESS);
    }
    let rest = &args[1..];
    let flag = |name: &str| rest.iter().any(|a| a == name);
    let opt = |name: &str| rest.iter().position(|a| a == name).and_then(|i| rest.get(i + 1)).cloned();
    let positional: Vec<&String> = {
        let mut v = vec![];
        let mut skip = false;
        for a in rest {
            if skip {
                skip = false;
            } else if ["--from", "--depth", "--effect", "--repo", "--crate", "--limit", "--out", "--fail-on"].contains(&a.as_str()) {
                skip = true;
            } else if !a.starts_with('-') {
                v.push(a);
            }
        }
        v
    };

    if cmd == "replay" {
        let o = replay::Opts {
            repo: PathBuf::from(opt("--repo").ok_or("replay needs --repo DIR")?),
            subdir: opt("--crate").unwrap_or_else(|| ".".into()),
            limit: match opt("--limit") {
                Some(n) => Some(n.parse().map_err(|_| "--limit needs a number")?),
                None => None,
            },
            out: PathBuf::from(opt("--out").unwrap_or_else(|| "replay.csv".into())),
        };
        print!("{}", replay::replay(&o)?);
        return Ok(ExitCode::SUCCESS);
    }

    let spec = spec::load_spec(&root)?;
    if cmd == "scaffold" {
        for l in scaffold::scaffold(&root, &spec)? {
            println!("{l}");
        }
        return Ok(ExitCode::SUCCESS);
    }

    let t0 = std::time::Instant::now();
    let timing = std::env::var_os("FNREACH_TIMING").is_some();
    let lap = |what: &str| if timing { eprintln!("fnreach: timing: {what} at {:.2}s", t0.elapsed().as_secs_f64()) };
    *parse::ASSUME.lock().unwrap() = assume.clone();
    let k = parse::load_crate(&root);
    parse::ASSUME.lock().unwrap().clear();
    let mut k = k?;
    if !assume.is_empty() {
        let what: Vec<String> = assume.iter().map(|(n, b)| format!("{n} = {b}")).collect();
        if parse::SKIPPED.load(std::sync::atomic::Ordering::Relaxed) == 0 {
            return Err(format!("--assume {}: no `if` of this crate tests that name (a variable, field or argument-less method)", what.join(", ")));
        }
        eprintln!(
            "fnreach: assuming {} in this crate's code: {} `if`s decided, the branches they rule out are left out (dependencies are read as they are)",
            what.join(", "),
            parse::SKIPPED.load(std::sync::atomic::Ordering::Relaxed)
        );
    }
    lap("crate parsed");
    let mut index = match &scip_path {
        Some(p) => Some(scip::Index::load(p)?),
        None => None,
    };
    lap("index loaded");
    // `changes` compares against REV; its index is taken to be of REV unless said otherwise.
    let base = (cmd == "changes").then(|| positional.first().map(|s| s.to_string()).unwrap_or_else(|| "HEAD".into()));
    let index_rev = scip_rev.clone().or_else(|| base.clone());
    if let (Some(ix), Some(rev)) = (index.as_mut(), &index_rev) {
        match changes::hunks(&root, rev, None) {
            Ok(h) => ix.set_line_map(&h),
            // `changes` cannot work without git; elsewhere the index is used as it is.
            Err(e) if base.is_none() => eprintln!("fnreach: warning: --scip-rev {rev}: {e}; the index is used without it"),
            Err(e) => return Err(e),
        }
    } else if let Some(p) = &scip_path {
        let made = std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let newer = k.fns.values().map(|f| &f.file).collect::<std::collections::BTreeSet<_>>().into_iter().filter(|f| {
            let m = std::fs::metadata(f).and_then(|m| m.modified()).ok();
            matches!((m, made), (Some(m), Some(made)) if m > made)
        }).count();
        if newer > 0 {
            eprintln!("fnreach: warning: {newer} source files changed after {} was made; it may be stale", p.display());
        }
    }
    lap("index checked");
    let ext = deps::load(&root, &root, &root, &spec.effect_rules, index.as_ref(), &mut k.warnings);
    lap("dependencies loaded");
    analyze::analyze(&mut k, &spec.effect_rules, index.as_ref(), &ext);
    if std::env::var_os("FNREACH_HOLE_STATS").is_some() {
        hole_stats(&k);
    }
    lap("analysed");
    for w in k.warnings.iter().filter(|w| w.starts_with("scip:") || w.starts_with("deps:")) {
        eprintln!("fnreach: warning: {w}");
    }
    if let Some(base) = &base {
        if render::no_effects() {
            return Err("this fnreach does not compute effects (FNREACH_NO_EFFECTS), so it cannot compare them".into());
        }
        let (dir, old_root) = changes::export(&root, base)?;
        let result = (|| {
            let mut old = parse::load_crate(&old_root)?;
            if let (Some(ix), Some(rev)) = (index.as_mut(), &index_rev) {
                ix.set_line_map(&changes::hunks(&root, rev, Some(base))?);
            }
            // Path dependencies as they were at `base`; registry ones from the current
            // Cargo.lock on both sides (a version no longer in cargo's cache would look like
            // a change).
            let old_ext = deps::load(&old_root, &old_root, &root, &spec.effect_rules, index.as_ref(), &mut old.warnings);
            analyze::analyze(&mut old, &spec.effect_rules, index.as_ref(), &old_ext);
            let note = (std::env::var_os("FNREACH_NO_REGISTRY").is_none() && !ext.is_empty()).then(|| {
                "registry dependencies' effects are those of the current Cargo.lock on both sides".to_string()
            });
            let mut r = changes::compare(&old, &k, base, changes::changed_files(&root, base)?, note);
            let abs_root = std::fs::canonicalize(&root).unwrap_or_else(|_| root.clone());
            let dep_dirs: Vec<String> = deps::path_dep_dirs(&root)
                .iter()
                .filter_map(|d| std::fs::canonicalize(d).ok()?.strip_prefix(&abs_root).ok().map(|p| p.to_string_lossy().replace('\\', "/")))
                .collect();
            r.also_read(&dep_dirs);
            Ok::<_, String>((r, old))
        })();
        let _ = std::fs::remove_dir_all(&dir);
        let (r, old) = result?;
        let fail_on: Vec<String> =
            opt("--fail-on").map(|s| s.split(',').map(|e| e.trim().to_string()).filter(|e| !e.is_empty()).collect()).unwrap_or_default();
        if flag("--sarif") {
            println!("{}", changes::sarif(&r, &k, &fail_on, &sarif::repo_prefix(&root)));
        } else if flag("--json") {
            println!("{}", changes::json(&r));
        } else {
            print!("{}", changes::render(&r, &old, &k));
        }
        return Ok(if changes::fails(&r, &fail_on) { ExitCode::from(1) } else { ExitCode::SUCCESS });
    }
    let lock = lock::load_lock(&root)?;
    let issues = check::check(&k, &spec, lock.as_ref());

    match cmd.as_str() {
        "overview" => print!("{}", overview::overview(&k)),
        "type" => {
            let name = positional.first().ok_or("type needs a NAME")?;
            print!("{}", typeflow::type_flow(&k, name)?);
        }
        "tree" => {
            if flag("--json") {
                println!("{}", render::json_dump(&k, &spec, &issues));
            } else {
                let depth = match opt("--depth") {
                    Some(d) => d.parse().map_err(|_| "--depth needs a number")?,
                    None => usize::MAX,
                };
                let from = query::find_node(&k, &opt("--from").unwrap_or_else(|| "crate".into()))?;
                if k.fns.contains_key(&from) {
                    // A function has no subtree: show it instead of failing.
                    print!("{}", render::show(&k, &spec, &issues, &from, &render::ShowOpts::default())?);
                } else {
                    let o = render::TreeOpts { from, depth, all: flag("--all") };
                    print!("{}", render::tree(&k, &spec, &issues, &o)?);
                }
            }
        }
        "show" => {
            if positional.is_empty() {
                return Err("show needs a NODE".into());
            }
            // Several nodes in one run: the crate is read once, and one answer serves.
            let many = positional.len() > 1;
            let mut failed = None;
            for (i, name) in positional.iter().enumerate() {
                if i > 0 {
                    println!();
                }
                let id = match query::find_node(&k, name) {
                    Ok(id) => id,
                    Err(e) => {
                        match query::find_ext(&ext, name) {
                            Some(p) => print!("{}", render::show_ext(&ext, &p, opt("--effect").as_deref().and_then(|e| e.split(',').next()))),
                            None if many => {
                                println!("`{name}`: {e}");
                                failed = Some(e);
                            }
                            None => return Err(e),
                        }
                        continue;
                    }
                };
                // `--effect net,process`: one answer after the other, in one run.
                let effects: Vec<Option<String>> = match opt("--effect") {
                    Some(e) => e.split(',').filter(|e| !e.is_empty()).map(|e| Some(e.to_string())).collect(),
                    None => vec![None],
                };
                let mut assumed = false;
                for (j, effect) in effects.into_iter().enumerate() {
                    if j > 0 {
                        println!();
                    }
                    let o = render::ShowOpts { full: flag("--full"), effect, ext: Some(&ext), brief: many };
                    let mut text = render::show(&k, &spec, &issues, &id, &o)?;
                    // What a "no" assumes, once.
                    if assumed {
                        text = text.replace(render::NO_ASSUMES, "A proof, under the assumptions above.");
                    }
                    assumed |= text.contains(render::NO_ASSUMES);
                    print!("{text}");
                }
            }
            if failed.is_some() {
                return Ok(ExitCode::FAILURE);
            }
        }
        "in" if flag("--json") => {
            print!("{}", render::in_json(&k, positional.first().map(|s| s.as_str())));
        }
        "in" => {
            let file = positional.first().ok_or("in needs a FILE")?;
            let num = |i: usize| -> Result<Option<usize>, String> {
                positional.get(i).map(|s| s.parse().map_err(|_| format!("`{s}` is not a line number"))).transpose()
            };
            let range = match (num(1)?, num(2)?) {
                (Some(a), Some(b)) => Some((a, b)),
                (Some(a), None) => Some((a, usize::MAX)),
                _ => None,
            };
            print!("{}", render::in_file(&k, file, range)?);
        }
        "callers" => {
            let id = positional.first().ok_or("callers needs a NODE")?;
            let text = match opt("--depth") {
                Some(d) => query::callers(&k, id, d.parse().map_err(|_| "--depth needs a number")?, flag("--full"))?,
                // Every caller up to the roots when that is short; else the nearest levels.
                None => {
                    let all = query::callers(&k, id, 16, flag("--full"))?;
                    if all.lines().count() <= 40 {
                        all
                    } else {
                        query::callers(&k, id, 3, flag("--full"))?
                    }
                }
            };
            print!("{text}");
        }
        "path" => {
            let [from, to] = positional[..] else { return Err("path needs FROM and TO".into()) };
            match (query::find_node(&k, to), query::find_ext(&ext, to).or_else(|| query::find_called(&k, to))) {
                (Err(_), Some(p)) => print!("{}", query::path_ext(&k, from, &p)?),
                _ => print!("{}", query::path(&k, from, to)?),
            }
        }
        "check" if flag("--sarif") => {
            println!("{}", sarif::check(&k, &issues, &sarif::repo_prefix(&root)));
            if issues.iter().any(|i| i.severity == Severity::Error) {
                return Ok(ExitCode::from(1));
            }
        }
        "check" => {
            if lock.is_none() {
                println!("note: no {} yet, so review state is not checked (run `fnreach snapshot`)", lock::LOCK_FILE);
            }
            for i in &issues {
                let sev = match i.severity {
                    Severity::Error => "error",
                    Severity::Warning => "warning",
                    Severity::Info => "todo",
                };
                println!("{sev:<8} {} [{}]: {}", i.node, i.kind, i.msg);
                for d in &i.detail {
                    println!("           {d}");
                }
            }
            let count = |s| issues.iter().filter(|i| i.severity == s).count();
            let (e, w, t) = (count(Severity::Error), count(Severity::Warning), count(Severity::Info));
            println!("\n{e} error(s), {w} warning(s), {t} todo");
            if e > 0 {
                return Ok(ExitCode::from(1));
            }
        }
        "diff" => {
            let lock = lock.ok_or_else(|| format!("no {} yet; run `fnreach snapshot` first", lock::LOCK_FILE))?;
            print!("{}", lock::diff(&k, &lock));
        }
        "snapshot" => {
            let mut l = lock::snapshot(&k, &spec, lock);
            lock::save_lock(&root, &mut l, &spec)?;
            println!("wrote {} ({} nodes)", lock::LOCK_FILE, l.nodes.len());
        }
        "ack" => {
            if positional.is_empty() {
                return Err("ack needs at least one NODE".into());
            }
            let mut l = lock.unwrap_or_default();
            let mut ids = vec![];
            for p in &positional {
                if !k.exists(p) {
                    return Err(format!("no node `{p}`"));
                }
                if flag("-r") {
                    ids.extend(k.tree_order().into_iter().map(|(id, _)| id).filter(|id| k.is_descendant(id, p)));
                } else {
                    ids.push(p.to_string());
                }
            }
            lock::ack(&k, &spec, &mut l, &ids);
            lock::save_lock(&root, &mut l, &spec)?;
            println!("acknowledged {} node(s)", ids.len());
        }
        other => return Err(format!("unknown command `{other}`\n\n{HELP}")),
    }
    Ok(ExitCode::SUCCESS)
}

/// `FNREACH_HOLE_STATS=1`: the calls fnreach cannot follow, by kind (names left out), with how
/// many functions have an unknown effect at all. For choosing which kind to close next.
fn hole_stats(k: &model::Crate) {
    let mut by_kind: std::collections::BTreeMap<String, (usize, std::collections::BTreeSet<&str>)> = Default::default();
    for f in k.fns.values() {
        for h in &f.holes {
            // "`.get()` on a value whose type is not known" -> "`X` on a value whose type is not known"
            let mut kind = String::new();
            let mut inside = false;
            for c in h.what.chars() {
                if c == '`' {
                    if !inside {
                        kind.push_str("`X`");
                    }
                    inside = !inside;
                } else if !inside {
                    kind.push(c);
                }
            }
            let e = by_kind.entry(kind).or_default();
            e.0 += 1;
            e.1.insert(f.owner.as_deref().unwrap_or(&f.id));
        }
    }
    let mut names: std::collections::BTreeMap<&str, usize> = Default::default();
    for h in k.fns.values().flat_map(|f| &f.holes) {
        if let Some(n) = &h.name {
            *names.entry(n.as_str()).or_default() += 1;
        }
    }
    let mut nv: Vec<_> = names.into_iter().collect();
    nv.sort_by(|a, b| b.1.cmp(&a.1));
    eprintln!("hole stats: most common names: {}", nv.iter().take(40).map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", "));
    // Where unknowns come from: a hole in the crate, or a call into a dependency whose summary
    // leaves the effect unknown (by the dependency's function).
    let mut ext_src: std::collections::BTreeMap<String, usize> = Default::default();
    let mut kinds: std::collections::BTreeMap<&str, usize> = Default::default();
    for f in k.fns.values().filter(|f| f.owner.is_none()) {
        // `e@via`: only if the program calls one of `via` (`Hole::via`), and it does not.
        for (e, r) in f.unknown.iter().filter(|(e, _)| !e.contains('@')) {
            if let model::Reason::Extern { path, .. } = r {
                if std::env::var("FNREACH_HOLE_STATS").is_ok_and(|v| path.contains(v.as_str())) {
                    *ext_src.entry(format!("  effect {e}")).or_default() += 1;
                }
            }
            let kind = match r {
                model::Reason::Extern { path, .. } => {
                    *ext_src.entry(path.split("::").take(3).collect::<Vec<_>>().join("::")).or_default() += 1;
                    if std::env::var("FNREACH_HOLE_STATS").is_ok_and(|v| path.contains(v.as_str())) {
                        *ext_src.entry(format!("  {path}")).or_default() += 1;
                    }
                    "a dependency's own unknown"
                }
                model::Reason::Via { .. } => "through a crate function",
                model::Reason::Direct { .. } => "a hole in this function",
                model::Reason::Child { .. } => "child",
            };
            *kinds.entry(kind).or_default() += 1;
        }
    }
    eprintln!("hole stats: unknown (function, effect) pairs by first step: {kinds:?}");
    let mut by_fx: std::collections::BTreeMap<&str, usize> = Default::default();
    for f in k.fns.values().filter(|f| f.owner.is_none()) {
        for e in f.unknown.keys().filter(|e| !e.contains('@')) {
            *by_fx.entry(e.as_str()).or_default() += 1;
        }
    }
    eprintln!("hole stats: by effect: {by_fx:?}");
    // `FNREACH_HOLE_STATS=fx:thread`: each function with that unknown, and its first step.
    if let Some(e) = std::env::var("FNREACH_HOLE_STATS").ok().and_then(|v| v.strip_prefix("fx:").map(String::from)) {
        for f in k.fns.values().filter(|f| f.owner.is_none()) {
            if let Some(r) = f.unknown.get(&e) {
                eprintln!("hole stats: {e} {} <- {r:?}", f.id);
            }
        }
    }
    let mut ev: Vec<_> = ext_src.into_iter().collect();
    ev.sort_by(|a, b| b.1.cmp(&a.1));
    eprintln!("hole stats: dependency paths most often the first step: {}", ev.iter().take(25).map(|(n, c)| format!("{n} {c}")).collect::<Vec<_>>().join(", "));
    let unknown = k.fns.values().filter(|f| f.owner.is_none() && f.unknown.keys().any(|e| !e.contains('@'))).count();
    let all = k.fns.values().filter(|f| f.owner.is_none()).count();
    eprintln!("hole stats: {unknown} of {all} functions have an unknown effect");
    let mut v: Vec<_> = by_kind.into_iter().collect();
    v.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));
    for (kind, (n, fns)) in v.iter().take(25) {
        eprintln!("  {n:5} holes in {:4} fns: {kind}", fns.len());
    }
}
