//! Path dependencies: crates of the same workspace that this one uses (helper crates such as
//! cargo's `cargo-util`). lod reads and analyzes them the same way, with the same index, so a
//! call into one carries the effects of what it does instead of relying on hand-written rules.
//! Registry dependencies are not read; the effect rules name what matters in those.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::analyze::{self, Extern};
use crate::check::witness;
use crate::parse;
use crate::scip;

/// The summaries of every path dependency of the crate at `root`, transitively, keyed by
/// the path a caller names (`cargo_util::paths::write`). `index_root` is the directory the
/// index's paths are relative to. Problems (a dependency lod cannot read) become warnings.
pub fn load(
    root: &Path,
    index_root: &Path,
    rules: &BTreeMap<String, String>,
    index: Option<&scip::Index>,
    warnings: &mut Vec<String>,
) -> Extern {
    let mut done = BTreeSet::new();
    let mut ext = Extern::new();
    let index_root = abs(index_root);
    for dir in path_deps(&abs(root), warnings) {
        load_dep(&dir, &index_root, rules, index, &mut done, &mut ext, warnings);
    }
    ext
}

fn load_dep(
    dir: &Path,
    index_root: &Path,
    rules: &BTreeMap<String, String>,
    index: Option<&scip::Index>,
    done: &mut BTreeSet<PathBuf>,
    ext: &mut Extern,
    warnings: &mut Vec<String>,
) {
    if !done.insert(dir.to_path_buf()) {
        return;
    }
    // Its own dependencies first, so calls from it into them are summarized too.
    for d in path_deps(dir, warnings) {
        load_dep(&d, index_root, rules, index, done, ext, warnings);
    }
    let Some(name) = lib_name(dir) else { return };
    let mut k = match parse::load_crate(dir) {
        Ok(k) => k,
        Err(e) => {
            warnings.push(format!("deps: {name} not read: {e}"));
            return;
        }
    };
    // Show and match its files relative to where the index was made.
    k.root = index_root.to_path_buf();
    analyze::analyze(&mut k, rules, index, ext);
    let prefix = format!("{name}::");
    for (id, f) in &k.fns {
        let Some(rest) = id.strip_prefix("crate::") else { continue };
        let fx = f
            .effects
            .keys()
            .map(|e| (e.clone(), witness(&k, id, e).replace("crate::", &prefix), f.unsure.contains(e)))
            .collect();
        ext.insert(format!("{prefix}{rest}"), fx);
    }
}

/// The directories of the path dependencies in `dir/Cargo.toml` (normal and target-specific
/// ones; not dev- or build-dependencies), including `workspace = true` ones with a path.
fn path_deps(dir: &Path, warnings: &mut Vec<String>) -> Vec<PathBuf> {
    let Some(manifest) = read_toml(&dir.join("Cargo.toml")) else { return vec![] };
    let ws = workspace_root(dir);
    let ws_deps = ws.as_ref().and_then(|w| {
        let t = read_toml(&w.join("Cargo.toml"))?;
        Some((w.clone(), t.get("workspace")?.get("dependencies")?.as_table()?.clone()))
    });
    let mut tables = vec![];
    if let Some(t) = manifest.get("dependencies").and_then(|d| d.as_table()) {
        tables.push(t.clone());
    }
    if let Some(targets) = manifest.get("target").and_then(|t| t.as_table()) {
        for t in targets.values() {
            if let Some(d) = t.get("dependencies").and_then(|d| d.as_table()) {
                tables.push(d.clone());
            }
        }
    }
    let mut out = vec![];
    for t in tables {
        for (name, spec) in &t {
            if let Some(p) = spec.get("path").and_then(|p| p.as_str()) {
                out.push(abs(&dir.join(p)));
            } else if spec.get("workspace").and_then(|w| w.as_bool()) == Some(true) {
                if let Some((w, deps)) = &ws_deps {
                    if let Some(p) = deps.get(name).and_then(|d| d.get("path")).and_then(|p| p.as_str()) {
                        out.push(abs(&w.join(p)));
                    }
                }
            }
        }
    }
    out.retain(|d| {
        let ok = d.join("Cargo.toml").exists();
        if !ok {
            warnings.push(format!("deps: no Cargo.toml in {}", d.display()));
        }
        ok
    });
    out
}

/// The nearest directory at or above `dir` whose Cargo.toml has a `[workspace]` table.
fn workspace_root(dir: &Path) -> Option<PathBuf> {
    dir.ancestors().find(|d| read_toml(&d.join("Cargo.toml")).is_some_and(|t| t.get("workspace").is_some())).map(Path::to_path_buf)
}

/// The library's crate name: `[lib] name`, or the package name with `-` as `_`.
fn lib_name(dir: &Path) -> Option<String> {
    let t = read_toml(&dir.join("Cargo.toml"))?;
    if let Some(n) = t.get("lib").and_then(|l| l.get("name")).and_then(|n| n.as_str()) {
        return Some(n.to_string());
    }
    Some(t.get("package")?.get("name")?.as_str()?.replace('-', "_"))
}

/// An absolute path with `.` and `..` resolved, without the `\\?\` prefix (which
/// `canonicalize` adds and which would stop paths from matching the index's).
fn abs(p: &Path) -> PathBuf {
    let p = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            c => out.push(c),
        }
    }
    out
}

fn read_toml(p: &Path) -> Option<toml::Value> {
    toml::from_str(&std::fs::read_to_string(p).ok()?).ok()
}
