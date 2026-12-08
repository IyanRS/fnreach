//! Top-down construction: turn spec nodes that don't exist yet into code
//! stubs (`todo!()` bodies) so the "what" compiles before the "how" exists.

use std::path::{Path, PathBuf};

use crate::model::*;
use crate::parse::load_crate;
use crate::spec::{parse_iface, IfaceItem, NodeSpec, Spec};

pub fn scaffold(root: &Path, spec: &Spec) -> Result<Vec<String>, String> {
    let mut log = vec![];
    let mut skipped: Vec<String> = vec![];
    // One change at a time, reloading in between: a new module must exist
    // before its children can be placed under it.
    for _ in 0..500 {
        let k = load_crate(root)?;
        match next_action(&k, spec, &mut skipped)? {
            Some(msg) => log.push(msg),
            None => break,
        }
    }
    for s in skipped {
        log.push(format!("skipped: {s}"));
    }
    Ok(log)
}

fn next_action(k: &Crate, spec: &Spec, skipped: &mut Vec<String>) -> Result<Option<String>, String> {
    for (path, ns) in &spec.nodes {
        if skipped.iter().any(|s| s.starts_with(path.as_str())) {
            continue;
        }
        let items: Vec<IfaceItem> = ns.interface.iter().filter_map(|s| parse_iface(s).ok()).collect();
        match k.modules.get(path) {
            None => {
                let parent = parent_path(path).unwrap_or("crate");
                let Some(pm) = k.modules.get(parent) else { continue };
                if pm.inline {
                    skipped.push(format!("{path}: parent {parent} is an inline module"));
                    continue;
                }
                let name = last_seg(path);
                let file = child_file(&pm.file, name);
                if file.exists() {
                    skipped.push(format!("{path}: {} exists but is not declared", k.rel(&file)));
                    continue;
                }
                if let Some(dir) = file.parent() {
                    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                }
                let mut text = String::new();
                if let Some(intent) = &ns.intent {
                    text.push_str(&format!("//! {intent}\n\n"));
                }
                for u in &ns.uses {
                    text.push_str(&format!("use {u};\n"));
                }
                if !ns.uses.is_empty() {
                    text.push('\n');
                }
                text.push_str(&render_items(&items));
                write(&file, &text)?;
                let ptext = std::fs::read_to_string(&pm.file).map_err(|e| e.to_string())?;
                write(&pm.file, &insert_line(&ptext, &format!("pub mod {name};"), &["mod ", "pub mod ", "pub(crate) mod "]))?;
                return Ok(Some(format!("created {} ({} items) and declared it in {}", k.rel(&file), items.len(), k.rel(&pm.file))));
            }
            Some(m) => {
                let missing: Vec<IfaceItem> = items
                    .into_iter()
                    .filter(|i| match i {
                        IfaceItem::Type { name, .. } => !m.types.iter().any(|t| &t.name == name),
                        IfaceItem::Fn { name, .. } => !k.fns.contains_key(&format!("{path}::{name}")),
                    })
                    .collect();
                let missing_uses = missing_uses(m, ns);
                if missing.is_empty() && missing_uses.is_empty() {
                    continue;
                }
                if m.inline {
                    skipped.push(format!("{path}: inline module, add items by hand"));
                    continue;
                }
                let mut text = std::fs::read_to_string(&m.file).map_err(|e| e.to_string())?;
                for u in &missing_uses {
                    text = insert_line(&text, &format!("use {u};"), &["use "]);
                }
                if !missing.is_empty() {
                    if !text.ends_with("\n\n") {
                        text.push('\n');
                    }
                    text.push_str(&render_items(&missing));
                }
                write(&m.file, &text)?;
                let names: Vec<&str> = missing.iter().map(|i| i.name()).collect();
                return Ok(Some(format!("added to {}: {}", k.rel(&m.file), if names.is_empty() { "use lines".into() } else { names.join(", ") })));
            }
        }
    }
    Ok(None)
}

/// Spec `uses` whose name isn't already imported (in any form, e.g. inside a
/// `use a::{self, B}` group).
fn missing_uses(m: &Module, ns: &NodeSpec) -> Vec<String> {
    ns.uses
        .iter()
        .filter(|u| {
            let segs: Vec<String> = u.split("::").map(|s| s.trim().to_string()).collect();
            let name = segs.last().cloned().unwrap_or_default();
            !(m.uses.contains_key(&name) || m.globs.iter().any(|g| g[..] == segs[..segs.len() - 1]))
        })
        .cloned()
        .collect()
}

/// Stubs: types first, then free functions, then methods grouped per type.
fn render_items(items: &[IfaceItem]) -> String {
    let mut s = String::new();
    for i in items {
        if let IfaceItem::Type { kind, name, .. } = i {
            s.push_str(&match kind.as_str() {
                "struct" => format!("pub struct {name} {{\n    // TODO: fields\n}}\n\n"),
                "enum" => format!("pub enum {name} {{\n    // TODO: variants\n}}\n\n"),
                "trait" => format!("pub trait {name} {{}}\n\n"),
                _ => format!("pub type {name} = (); // TODO\n\n"),
            });
        }
    }
    let mut impls: Vec<(String, Vec<&str>)> = vec![];
    for i in items {
        if let IfaceItem::Fn { name, decl, .. } = i {
            match name.rsplit_once("::") {
                None => s.push_str(&format!("pub {decl} {{\n    todo!()\n}}\n\n")),
                Some((ty, _)) => match impls.iter_mut().find(|(t, _)| t == ty) {
                    Some((_, v)) => v.push(decl),
                    None => impls.push((ty.to_string(), vec![decl])),
                },
            }
        }
    }
    for (ty, decls) in impls {
        s.push_str(&format!("impl {ty} {{\n"));
        let bodies: Vec<String> = decls.iter().map(|d| format!("    pub {d} {{\n        todo!()\n    }}\n")).collect();
        s.push_str(&bodies.join("\n"));
        s.push_str("}\n\n");
    }
    s
}

/// Where `mod name;` declared in `parent_file` lives.
fn child_file(parent_file: &Path, name: &str) -> PathBuf {
    let dir = parent_file.parent().unwrap_or(Path::new("."));
    let stem = parent_file.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    if matches!(stem, "lib" | "main" | "mod") {
        dir.join(format!("{name}.rs"))
    } else {
        dir.join(stem).join(format!("{name}.rs"))
    }
}

/// Insert `line` after the last top-level line starting with one of
/// `prefixes`, or else after the file's leading inner docs/attributes.
fn insert_line(text: &str, line: &str, prefixes: &[&str]) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let last = lines
        .iter()
        .rposition(|l| prefixes.iter().any(|p| l.starts_with(p)) && l.trim_end().ends_with(';'));
    let idx = match last {
        Some(i) => i + 1,
        None => {
            let lead = lines.iter().take_while(|l| l.starts_with("//!") || l.starts_with("#![") || l.trim().is_empty()).count();
            // Keep a blank line between the header and what we insert.
            lead
        }
    };
    let mut out: Vec<String> = lines.iter().map(|s| s.to_string()).collect();
    if last.is_none() && idx < out.len() {
        out.insert(idx, String::new());
    }
    out.insert(idx, line.to_string());
    let mut s = out.join("\n");
    s.push('\n');
    s
}

fn write(p: &Path, text: &str) -> Result<(), String> {
    std::fs::write(p, text).map_err(|e| format!("{}: {e}", p.display()))
}
