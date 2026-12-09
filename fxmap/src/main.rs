//! `fxmap`: what each function of a Rust crate can do through any chain of calls
//! (its effects: fs, net, process, env, ...), with the call chain as evidence.
//!
//! Bottom-up, every node's summary (interface, effects, errors) is derived
//! deterministically from code, and a change only propagates upward while the
//! summary keeps changing. Top-down, `fxmap.toml` declares what each node is for
//! and may do; code is checked against it, and when a node's spec changes its
//! children are marked stale until reviewed.

mod analyze;
mod check;
mod deps;
mod hash;
mod lock;
mod model;
mod parse;
mod query;
mod render;
mod replay;
mod scaffold;
mod scip;
mod spec;

use std::path::PathBuf;
use std::process::ExitCode;

use check::Severity;

const HELP: &str = "\
fxmap: effect maps of a Rust crate (what each function can do through any chain of calls)

usage: fxmap [--root DIR] [--scip FILE] <command> [args]

commands:
  tree [--from MOD] [--depth N] [--all] [--json]
                     zoomable summary tree (pub items only unless --all)
  show NODE [--full] [--effect NAME]
                     one node in detail: effects (first hop and where each happens),
                     callers and callees (at most 8), issues. --full: whole witness
                     chains and every caller and callee; --effect: one effect's chain
  in FILE [A B]      the functions defined in FILE (lines A to B), one line each:
                     effects, number of callers and callees
  in [FILE] --json   the same for every function (or FILE's), with spans, as JSON
  callers NODE [--depth N]
                     who calls NODE, as a tree upward (default 3 levels), then every
                     transitive caller by module: what a change to NODE can affect
  path FROM TO       a shortest call chain from FROM to TO, with each call site
  check              spec vs code, stale reviews, stale docs (exit 1 on errors)
  diff               which summaries changed since the last snapshot, and where
                     propagation stopped
  snapshot           accept current facts into fxmap.lock.json
  ack NODE.. [-r]    mark nodes reviewed against their parent's current spec
                     (-r: the whole subtree)
  scaffold           create modules/items declared in fxmap.toml as todo!() stubs
  replay --repo DIR [--crate SUBDIR] [--limit N] [--out FILE.csv]
                     re-derive the tree at every first-parent commit of a git
                     repo and measure how summaries change (no LLM involved)

NODE is a path like crate::storage or crate::model::Note::new, a unique tail
of one (Note::new), or FILE.rs:LINE for the function holding that line. For callers and path, a module stands for all its functions.
DIR is the crate root (with Cargo.toml, src/ and fxmap.toml); default: current dir.
FILE is a SCIP index of the crate (`rust-analyzer scip DIR`). With it, calls are
resolved by rust-analyzer instead of by name, so effects and callers are exact
for the code the index covers (the target it was made for).
";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("fxmap: {e}");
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
    let Some(cmd) = args.first().cloned() else {
        print!("{HELP}");
        return Ok(ExitCode::SUCCESS);
    };
    let rest = &args[1..];
    let flag = |name: &str| rest.iter().any(|a| a == name);
    let opt = |name: &str| rest.iter().position(|a| a == name).and_then(|i| rest.get(i + 1)).cloned();
    let positional: Vec<&String> = {
        let mut v = vec![];
        let mut skip = false;
        for a in rest {
            if skip {
                skip = false;
            } else if ["--from", "--depth", "--effect", "--repo", "--crate", "--limit", "--out"].contains(&a.as_str()) {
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

    let mut k = parse::load_crate(&root)?;
    let index = match &scip_path {
        Some(p) => Some(scip::Index::load(p)?),
        None => None,
    };
    if let Some(p) = &scip_path {
        let made = std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let newer = k.fns.values().map(|f| &f.file).collect::<std::collections::BTreeSet<_>>().into_iter().filter(|f| {
            let m = std::fs::metadata(f).and_then(|m| m.modified()).ok();
            matches!((m, made), (Some(m), Some(made)) if m > made)
        }).count();
        if newer > 0 {
            eprintln!("fxmap: warning: {newer} source files changed after {} was made; it may be stale", p.display());
        }
    }
    let ext = deps::load(&root, &root, &spec.effect_rules, index.as_ref(), &mut k.warnings);
    analyze::analyze(&mut k, &spec.effect_rules, index.as_ref(), &ext);
    for w in k.warnings.iter().filter(|w| w.starts_with("scip:") || w.starts_with("deps:")) {
        eprintln!("fxmap: warning: {w}");
    }
    let lock = lock::load_lock(&root)?;
    let issues = check::check(&k, &spec, lock.as_ref());

    match cmd.as_str() {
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
            let id = query::find_node(&k, positional.first().ok_or("show needs a NODE")?)?;
            let o = render::ShowOpts { full: flag("--full"), effect: opt("--effect") };
            print!("{}", render::show(&k, &spec, &issues, &id, &o)?);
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
            let depth = match opt("--depth") {
                Some(d) => d.parse().map_err(|_| "--depth needs a number")?,
                None => 3,
            };
            print!("{}", query::callers(&k, id, depth)?);
        }
        "path" => {
            let [from, to] = positional[..] else { return Err("path needs FROM and TO".into()) };
            print!("{}", query::path(&k, from, to)?);
        }
        "check" => {
            if lock.is_none() {
                println!("note: no {} yet, so review state is not checked (run `fxmap snapshot`)", lock::LOCK_FILE);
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
            let lock = lock.ok_or_else(|| format!("no {} yet; run `fxmap snapshot` first", lock::LOCK_FILE))?;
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
