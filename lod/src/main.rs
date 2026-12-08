//! `lod`: level-of-detail views of a Rust crate.
//!
//! Bottom-up, every node's summary (interface, effects, errors) is derived
//! deterministically from code, and a change only propagates upward while the
//! summary keeps changing. Top-down, `lod.toml` declares what each node is for
//! and may do; code is checked against it, and when a node's spec changes its
//! children are marked stale until reviewed.

mod analyze;
mod check;
mod hash;
mod lock;
mod model;
mod parse;
mod render;
mod replay;
mod scaffold;
mod spec;

use std::path::PathBuf;
use std::process::ExitCode;

use check::Severity;

const HELP: &str = "\
lod: level-of-detail views of a Rust crate

usage: lod [--root DIR] <command> [args]

commands:
  tree [--from MOD] [--depth N] [--all] [--json]
                     zoomable summary tree (pub items only unless --all)
  show NODE          one node in detail: effects with witness chains, callers, issues
  check              spec vs code, stale reviews, stale docs (exit 1 on errors)
  diff               which summaries changed since the last snapshot, and where
                     propagation stopped
  snapshot           accept current facts into lod.lock.json
  ack NODE.. [-r]    mark nodes reviewed against their parent's current spec
                     (-r: the whole subtree)
  scaffold           create modules/items declared in lod.toml as todo!() stubs
  replay --repo DIR [--crate SUBDIR] [--limit N] [--out FILE.csv]
                     re-derive the tree at every first-parent commit of a git
                     repo and measure how summaries change (no LLM involved)

NODE is a path like crate::storage or crate::model::Note::new.
DIR is the crate root (with Cargo.toml, src/ and lod.toml); default: current dir.
";

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("lod: {e}");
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
            } else if ["--from", "--depth", "--repo", "--crate", "--limit", "--out"].contains(&a.as_str()) {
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
    analyze::analyze(&mut k, &spec.effect_rules);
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
                let o = render::TreeOpts { from: opt("--from").unwrap_or_else(|| "crate".into()), depth, all: flag("--all") };
                print!("{}", render::tree(&k, &spec, &issues, &o)?);
            }
        }
        "show" => {
            let id = positional.first().ok_or("show needs a NODE")?;
            print!("{}", render::show(&k, &spec, &issues, id)?);
        }
        "check" => {
            if lock.is_none() {
                println!("note: no {} yet, so review state is not checked (run `lod snapshot`)", lock::LOCK_FILE);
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
            let lock = lock.ok_or_else(|| format!("no {} yet; run `lod snapshot` first", lock::LOCK_FILE))?;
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
