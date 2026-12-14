//! Path dependencies: crates of the same workspace that this one uses (helper crates such as
//! cargo's `cargo-util`). fnreach reads and analyzes them the same way, with the same index, so a
//! call into one carries the effects of what it does instead of relying on hand-written rules.
//!
//! Registry dependencies (crates.io) are read the same way from cargo's source cache, as
//! `Cargo.lock` resolves them, dependencies first. There is no index for them, so their calls
//! are resolved by name. Binding crates (`*-sys`, `windows*`, `libc`, ...) and proc macros are
//! skipped: the effect rules name what matters in those. A registry crate's sources never change
//! for a version, so its summary is cached under a key made of its version, the effect rules and
//! its own dependencies' keys. A path dependency's summary is cached under its sources' hash,
//! its features, the index file, the rules and the keys of what it depends on.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::analyze::{self, Extern};
use crate::check::witness;
use crate::parse;
use crate::scip;

/// The summaries of every path dependency of the crate at `root`, transitively, keyed by
/// the path a caller names (`cargo_util::paths::write`). `index_root` is the directory the
/// index's paths are relative to. Registry dependencies are those of `lock_root`'s
/// `Cargo.lock` (usually `root`). Problems (a dependency fnreach cannot read) become warnings.
pub fn load(
    root: &Path,
    index_root: &Path,
    lock_root: &Path,
    rules: &BTreeMap<String, String>,
    index: Option<&scip::Index>,
    warnings: &mut Vec<String>,
) -> Extern {
    let mut done = BTreeMap::new();
    let mut ext = Extern::new();
    let t0 = std::time::Instant::now();
    let timing = std::env::var_os("FNREACH_TIMING").is_some();
    let lap = |what: &str| if timing { eprintln!("fnreach: timing:   deps: {what} after {:.2}s", t0.elapsed().as_secs_f64()) };
    let feats = features(&abs(lock_root), warnings);
    lap("features");
    // Registry crates first: path dependencies (such as `cargo-util`) call into them too.
    let registry = if std::env::var_os("FNREACH_NO_REGISTRY").is_none() {
        load_registry(&abs(lock_root), rules, &feats, &mut ext, warnings)
    } else {
        String::new()
    };
    lap("registry");
    let index_root = abs(index_root);
    let base = Base { index_root: &index_root, rules, index, feats: &feats, registry };
    for dir in path_deps(&abs(root), warnings) {
        load_dep(&dir, &base, &mut done, &mut ext, warnings);
        lap(&format!("path dependency {}", dir.display()));
    }
    ext
}

/// (name, version) -> the features cargo enables for that package.
type Features = BTreeMap<(String, String), BTreeSet<String>>;

/// The features each package of the workspace at `root` is built with, from `cargo metadata`
/// with all the workspace's own features on (so no feature of the crate can turn on code left
/// out here). Offline and `--locked`: no network, no change to `Cargo.lock`. Empty if cargo
/// cannot say (then nothing is left out).
fn features(root: &Path, warnings: &mut Vec<String>) -> Features {
    let mut out = Features::new();
    if std::env::var_os("FNREACH_NO_FEATURES").is_some() {
        return out;
    }
    // Cached by the lockfile, and checked against every workspace manifest it was made from.
    // A crate without a lockfile (one copied from the registry): by its manifest.
    let lock = root.ancestors().map(|d| d.join("Cargo.lock")).find(|p| p.exists()).or_else(|| Some(root.join("Cargo.toml")).filter(|p| p.exists()));
    let file_hash = |p: &Path| std::fs::read(p).ok().map(|b| crate::hash::hash_str(&String::from_utf8_lossy(&b)));
    let cache = cache_dir().zip(lock.as_deref().and_then(file_hash)).map(|(c, h)| {
        c.join(format!("features-{}.json", crate::hash::hash_str(&format!("{SUMMARY_VERSION}|{}|{h}", root.display()))))
    });
    if let Some(hit) = cache.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
    {
        let fresh = hit["manifests"]
            .as_object()
            .is_some_and(|m| m.iter().all(|(path, h)| file_hash(Path::new(path)).as_deref() == h.as_str()));
        if fresh {
            // Used now: `prune_cache` keeps it.
            if let Some(f) = &cache {
                let _ = std::fs::File::options().write(true).open(f).and_then(|h| h.set_modified(std::time::SystemTime::now()));
            }
            for e in hit["features"].as_array().into_iter().flatten() {
                if let (Some(n), Some(v), Some(f)) = (e[0].as_str(), e[1].as_str(), e[2].as_array()) {
                    out.insert((n.into(), v.into()), f.iter().filter_map(|x| x.as_str()).map(String::from).collect());
                }
            }
            return out;
        }
    }
    let run = std::process::Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--offline", "--locked", "--all-features", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .output();
    let meta = match run {
        Ok(o) if o.status.success() => serde_json::from_slice::<serde_json::Value>(&o.stdout).ok(),
        Ok(o) => {
            let err = String::from_utf8_lossy(&o.stderr);
            warnings.push(format!(
                "deps: `cargo metadata` failed, so code behind disabled features is summarized too (said once: until the manifest changes, later runs do the same without saying it): {}",
                err.lines().find(|l| l.starts_with("error")).unwrap_or(err.trim())
            ));
            // Kept as a summary with no features, so that later runs neither run cargo again
            // nor repeat the warning.
            if let (Some(f), Some(m)) = (&cache, root.join("Cargo.toml").to_str()) {
                let manifests = serde_json::json!({ m: file_hash(&root.join("Cargo.toml")).unwrap_or_default() });
                let _ = std::fs::create_dir_all(f.parent().unwrap());
                let _ = std::fs::write(f, serde_json::json!({"manifests": manifests, "features": [], "failed": true}).to_string());
            }
            None
        }
        Err(e) => {
            warnings.push(format!("deps: cargo not run ({e}), so code behind disabled features is summarized too"));
            None
        }
    };
    let Some(meta) = meta else { return out };
    let mut ids: BTreeMap<&str, (String, String)> = BTreeMap::new();
    let mut manifests = serde_json::Map::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        if let (Some(id), Some(n), Some(v)) = (p["id"].as_str(), p["name"].as_str(), p["version"].as_str()) {
            ids.insert(id, (n.to_string(), v.to_string()));
        }
        // The workspace's own packages (no registry source): their manifests set features.
        if p["source"].is_null() {
            if let Some(m) = p["manifest_path"].as_str() {
                manifests.insert(m.to_string(), file_hash(Path::new(m)).unwrap_or_default().into());
            }
        }
    }
    for n in meta["resolve"]["nodes"].as_array().into_iter().flatten() {
        let Some(key) = n["id"].as_str().and_then(|id| ids.get(id)) else { continue };
        let f = n["features"].as_array().into_iter().flatten().filter_map(|f| f.as_str()).map(String::from).collect();
        out.insert(key.clone(), f);
    }
    if let Some(f) = &cache {
        if let Some(m) = root.join("Cargo.toml").to_str() {
            manifests.insert(m.to_string(), file_hash(&root.join("Cargo.toml")).unwrap_or_default().into());
        }
        let features: Vec<serde_json::Value> =
            out.iter().map(|((n, v), f)| serde_json::json!([n, v, f.iter().collect::<Vec<_>>()])).collect();
        let _ = std::fs::create_dir_all(f.parent().unwrap());
        let _ = std::fs::write(f, serde_json::json!({"manifests": manifests, "features": features}).to_string());
    }
    out
}

/// The features of the path dependency in `dir`: by its name and version, or by name alone
/// when its version comes from the workspace (`version.workspace = true`) and the name is
/// unique.
fn dep_features<'a>(dir: &Path, feats: &'a Features) -> Option<&'a BTreeSet<String>> {
    let t = read_toml(&dir.join("Cargo.toml"))?;
    let p = t.get("package")?;
    let name = p.get("name")?.as_str()?;
    if let Some(v) = p.get("version").and_then(|v| v.as_str()) {
        return feats.get(&(name.to_string(), v.to_string()));
    }
    let mut same = feats.iter().filter(|((n, _), _)| n == name);
    match (same.next(), same.next()) {
        (Some((_, f)), None) => Some(f),
        _ => None,
    }
}

/// What every path dependency is analyzed with.
struct Base<'a> {
    index_root: &'a Path,
    rules: &'a BTreeMap<String, String>,
    index: Option<&'a scip::Index>,
    feats: &'a Features,
    /// A key for the registry summaries loaded (empty if none were).
    registry: String,
}

/// Summarize the path dependency in `dir` (its own path dependencies first) into `ext`, and
/// return its cache key. `done` holds the key of each one summarized so far. A summary is
/// cached under a key made of its sources, its features, the rules, the index and the keys of
/// what it depends on, so it is made again only when one of those changes.
fn load_dep(dir: &Path, base: &Base, done: &mut BTreeMap<PathBuf, String>, ext: &mut Extern, warnings: &mut Vec<String>) -> String {
    if let Some(key) = done.get(dir) {
        return key.clone();
    }
    // Against cycles: a dependency met again while its own are loaded has no key yet.
    done.insert(dir.to_path_buf(), String::new());
    // Its own dependencies first, so calls from it into them are summarized too.
    let mut dep_keys = vec![];
    for d in path_deps(dir, warnings) {
        dep_keys.push(load_dep(&d, base, done, ext, warnings));
    }
    let Some(name) = lib_name(dir) else { return String::new() };
    let enabled = dep_features(dir, base.feats);
    let fkey = enabled.map(|f| f.iter().cloned().collect::<Vec<_>>().join(",")).unwrap_or_else(|| "*".into());
    let file = base.index.map_or(Some("none".to_string()), |ix| ix.ident.clone()).zip(cache_dir()).map(|(ix, c)| {
        let key = crate::hash::hash_str(&format!(
            "{}|{}|{}|{fkey}|{ix}|{}|{}|{}",
            rules_key(base.rules),
            dir.display(),
            base.index_root.display(),
            base.registry,
            dep_keys.join(","),
            source_hash(dir)
        ));
        (c.join(format!("{name}-path-{key}.json")), key)
    });
    let key = file.as_ref().map(|(_, k)| k.clone()).unwrap_or_default();
    done.insert(dir.to_path_buf(), key.clone());
    if let Some(fx) = file.as_ref().and_then(|(f, _)| std::fs::read_to_string(f).ok()).and_then(|t| unpack(&t)) {
        // Used now: `prune_cache` keeps it.
        if let Some((f, _)) = &file {
            let _ = std::fs::File::options().write(true).open(f).and_then(|h| h.set_modified(std::time::SystemTime::now()));
        }
        ext.extend(fx);
        return key;
    }
    let mut k = match parse::load_crate_with(dir, enabled) {
        Ok(k) => k,
        Err(e) => {
            warnings.push(format!("deps: {name} not read: {e}"));
            return key;
        }
    };
    // Show and match its files relative to where the index was made.
    k.root = base.index_root.to_path_buf();
    analyze::analyze(&mut k, base.rules, base.index, ext);
    let prefix = format!("{name}::");
    let mut fx = Extern::new();
    let mut at = places(&k);
    for (id, f) in k.fns.iter().filter(|(_, f)| f.owner.is_none()) {
        let Some(rest) = id.strip_prefix("crate::") else { continue };
        io_entry(f, &format!("{prefix}{rest}"), &mut fx);
        fx.insert(format!("{prefix}{rest}"), summary(&k, id, f, &prefix));
        // A crate of the workspace: where each function is, and where it errors or warns, for
        // `show` (`at P`: file, line; `exits P`: line, then what, condition, message).
        fx.insert(format!("at {prefix}{rest}"), vec![(k.rel(&f.file), f.line.to_string(), false)]);
        // Its calls of the crate's other functions, closures' included (`callees P`: path, lines).
        let mut callees: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
        for g in k.fns.values().filter(|g| g.id == *id || g.owner.as_deref() == Some(id.as_str())) {
            for (c, l, _) in &g.calls {
                if let (Some(rest), Some(None)) = (c.strip_prefix("crate::"), k.fns.get(c).map(|h| h.owner.as_ref())) {
                    callees.entry(format!("{prefix}{rest}")).or_default().insert(*l);
                }
            }
        }
        if !callees.is_empty() {
            let v = callees.into_iter().map(|(c, ls)| (c, ls.iter().map(usize::to_string).collect::<Vec<_>>().join(","), false)).collect();
            fx.insert(format!("callees {prefix}{rest}"), v);
        }
        let ex = analyze::exits_of(&k, f);
        if !ex.is_empty() {
            fx.insert(
                format!("exits {prefix}{rest}"),
                ex.into_iter().map(|(l, w, c, m)| (l.to_string(), format!("{w}\u{1f}{c}\u{1f}{m}"), false)).collect(),
            );
        }
        if let Some(v) = at.remove(id) {
            fx.insert(format!("places {prefix}{rest}"), v);
        }
    }
    fx.extend(analyze::alias_entries(&k, &prefix));
    fx.insert(format!("crate {name}"), vec![]);
    fx.extend(k.activated.iter().map(|p| (format!("calls {p}"), vec![])));
    export_aliases(&k, &prefix, &mut fx, ext);
    if let Some((f, _)) = &file {
        let _ = std::fs::create_dir_all(f.parent().unwrap());
        let _ = std::fs::write(f, pack(&fx));
    }
    ext.extend(fx);
    key
}

/// What a function of a dependency can do, for its callers: (effect, witness, possible only);
/// an effect it may have that a call fnreach cannot follow leaves open is `?effect`, with the
/// chain to that call.
/// `io PATH`: the parameters a function reads or writes through std `Read`/`Write`, whose
/// effect is the caller's (`Func::io_params`): "write" or "read", the position, a method.
fn io_entry(f: &crate::model::Func, path: &str, fx: &mut Extern) {
    if !f.io_params.is_empty() {
        let v = f.io_params.iter().map(|(i, w)| ((if *w { "write" } else { "read" }).to_string(), i.to_string(), f.is_method)).collect();
        fx.insert(format!("io {path}"), v);
    }
}

fn summary(k: &crate::model::Crate, id: &str, f: &crate::model::Func, prefix: &str) -> Vec<(String, String, bool)> {
    let mut v: Vec<(String, String, bool)> =
        f.effects.keys().map(|e| (e.clone(), witness(k, id, e).replace("crate::", prefix), f.unsure.contains(e))).collect();
    v.extend(f.unknown.keys().map(|e| (format!("?{}", e.replace("crate::", prefix)), crate::check::unknown_witness(k, id, e).replace("crate::", prefix), true)));
    v
}

/// Most distinct places kept per function and effect in a summary.
const PLACES: usize = 8;

/// For each function of `k` that does an effect in more than one place: the distinct places
/// (the std or library call, with its site), certain ones and those under fewer conditions
/// first, as (effect, place, possible only). Its callers in other crates list them.
fn places(k: &crate::model::Crate) -> BTreeMap<String, Vec<(String, String, bool)>> {
    use crate::model::Hop;
    type Set = Vec<(bool, usize, String)>;
    fn key(s: &str) -> &str {
        s.split(" (").next().unwrap_or(s)
    }
    let add = |set: &mut Set, item: (bool, usize, String)| -> bool {
        let kk = key(&item.2);
        if let Some(i) = set.iter().position(|x| key(&x.2) == kk) {
            if (item.0, item.1) < (set[i].0, set[i].1) {
                set[i] = item;
                return true;
            }
            return false;
        }
        let kk = kk.to_string();
        set.push(item);
        set.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
        set.truncate(PLACES);
        set.iter().any(|x| key(&x.2) == kk)
    };
    // Functions by their place in `k.fns`, so the keys are cheap.
    let ids: Vec<&String> = k.fns.keys().collect();
    let pos: HashMap<&str, usize> = ids.iter().enumerate().map(|(i, id)| (id.as_str(), i)).collect();
    let mut at: HashMap<(usize, &str), Set> = HashMap::new();
    for (n, f) in k.fns.values().enumerate() {
        let file = k.rel(&f.file);
        let mut own: Vec<(&str, (bool, usize, String))> = vec![];
        for (e, p, line, unsure, chain) in &f.ext_sites {
            let place = match chain.rsplit(" -> ").find(|h| h.contains(" at ")) {
                Some(end) if !chain.is_empty() => end.to_string(),
                // For `env`, the variable's name: `std::env::var(name: "HTTP_PROXY", ..)`.
                _ if e == "env" => format!("{p}{} at {file}:{line}", crate::render::arg_note(k, f, *line, p)),
                _ => format!("{p} at {file}:{line}"),
            };
            own.push((e.as_str(), (*unsure, place.matches("(under ").count(), place)));
        }
        // Of a function's `.unwrap()`s, the summary keeps the one that is its witness: a
        // large dependency has thousands.
        for (e, source, line) in f.direct.iter().filter(|(_, s, _)| !s.starts_with('.')) {
            own.push((e.as_str(), (false, 0, format!("{source} at {file}:{line}"))));
        }
        for (e, item) in own {
            if let Some((e, _)) = f.effects.get_key_value(e) {
                add(at.entry((n, e.as_str())).or_default(), item);
            }
        }
    }
    // Each set's version, and the version of a callee's set a caller last took through a call
    // of that kind (plain, or one of several targets): taking the same set again changes nothing (a set only gets better, so what it dropped stays out).
    let mut ver: HashMap<(usize, &str), u32> = at.keys().map(|k| (*k, 1)).collect();
    let mut seen: HashMap<(usize, usize, &str, bool), u32> = HashMap::new();
    for _ in 0..20 {
        let mut changed = false;
        for (n, f) in k.fns.values().enumerate() {
            for (t, _, hop) in &f.calls {
                let (Some(g), Some(&tn)) = (k.fns.get(t), pos.get(t.as_str())) else { continue };
                for e in g.effects.keys().filter(|e| f.effects.contains_key(*e)) {
                    let e = e.as_str();
                    let Some(&v) = ver.get(&(tn, e)) else { continue };
                    let unsure = *hop != Hop::Call;
                    if seen.insert((n, tn, e, unsure), v) == Some(v) {
                        continue;
                    }
                    let theirs = at[&(tn, e)].clone();
                    let mine = at.entry((n, e)).or_default();
                    let mut grew = false;
                    for (u, c, p) in theirs {
                        grew |= add(mine, (u || unsure, c, p));
                    }
                    if grew {
                        *ver.entry((n, e)).or_default() += 1;
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }
    let mut out: BTreeMap<String, Vec<(String, String, bool)>> = BTreeMap::new();
    let mut sets: Vec<_> = at.into_iter().collect();
    sets.sort_by(|a, b| a.0.cmp(&b.0));
    for ((n, e), set) in sets {
        if set.len() > 1 {
            out.entry(ids[n].clone()).or_default().extend(set.into_iter().map(|(u, _, p)| (e.to_string(), p, u)));
        }
    }
    out
}

/// A hash of the Rust sources and manifest of the package in `dir` (not of nested packages
/// or build output).
fn source_hash(dir: &Path) -> String {
    let mut files: Vec<PathBuf> = vec![dir.join("Cargo.toml")];
    let mut todo = vec![dir.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            if p.is_dir() {
                if name != "target" && !name.starts_with('.') && !p.join("Cargo.toml").exists() {
                    todo.push(p);
                }
            } else if name.ends_with(".rs") {
                files.push(p);
            }
        }
    }
    files.sort();
    let mut all = String::new();
    for f in &files {
        let text = std::fs::read(f).map(|b| crate::hash::hash_str(&String::from_utf8_lossy(&b))).unwrap_or_default();
        all.push_str(&format!("{}={text};", f.strip_prefix(dir).unwrap_or(f).display()));
    }
    crate::hash::hash_str(&all)
}

/// What every summary depends on besides its crate: fnreach's version, the code that reads
/// and analyzes a crate (a change to it between versions would otherwise reuse old summaries),
/// and the effect rules.
fn rules_key(rules: &BTreeMap<String, String>) -> String {
    static CODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let code = CODE.get_or_init(|| {
        crate::hash::hash_str(&[include_str!("analyze.rs"), include_str!("parse.rs"), include_str!("deps.rs"), include_str!("model.rs")].concat())
    });
    format!(
        "{SUMMARY_VERSION}|{}|{code}|{}|{}",
        env!("CARGO_PKG_VERSION"),
        // The built-in rules too: a new one (an FFI boundary) changes every summary above it.
        crate::analyze::RULES.iter().map(|(a, b)| format!("{a}={b}")).collect::<Vec<_>>().join(";"),
        rules.iter().map(|(a, b)| format!("{a}={b}")).collect::<Vec<_>>().join(";")
    )
}

/// The directories of every path dependency of the crate at `root`, transitively.
pub fn path_dep_dirs(root: &Path) -> Vec<PathBuf> {
    let mut seen = BTreeSet::new();
    let mut todo = path_deps(&abs(root), &mut vec![]);
    while let Some(d) = todo.pop() {
        if seen.insert(d.clone()) {
            todo.extend(path_deps(&d, &mut vec![]));
        }
    }
    seen.into_iter().collect()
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

/// Bumped when what a summary holds or how it is made changes, so old cache files are not used.
const SUMMARY_VERSION: &str = "49";

/// The `Extern` key, while a dependency is analyzed, of the crates it depends on (directly or
/// not): the code its calls can reach.
pub(crate) const SCOPE: &str = "scope of the crate analyzed";

struct LockPkg {
    name: String,
    version: String,
    registry: bool,
    deps: Vec<String>,
}

/// Binding and platform crates: huge, generated, and their effects are FFI calls that rules
/// name better than an analysis of declarations can.
pub(crate) fn skipped(name: &str) -> bool {
    name.ends_with("-sys")
        || name.ends_with("_sys")
        || ["windows", "winapi", "objc2", "wasm-bindgen", "web-sys", "js-sys", "libc", "linux-raw-sys", "core-foundation"]
            .iter()
            .any(|p| name == *p || name.starts_with(&format!("{p}-")) || name.starts_with(&format!("{p}_")))
        || name.starts_with("windows")
}

/// Summaries of the registry crates the crate at `root` depends on, transitively, into `ext`.
/// A dependency to summarize: where it is, the features it is built with, and the summaries
/// of the crates below it (their places in `frags`).
struct Job<'a> {
    slot: usize,
    name: String,
    version: String,
    dir: PathBuf,
    enabled: Option<&'a BTreeSet<String>>,
    file: Option<PathBuf>,
    deps: Vec<usize>,
    missing: Extern,
    scope: Vec<(String, String, bool)>,
}

/// Read, analyze and summarize one dependency, and write its summary to the cache.
fn summarize(job: &Job, below: &[Arc<Extern>], rules: &BTreeMap<String, String>) -> Result<Extern, String> {
    let Job { name, version, dir, enabled, file, .. } = job;
    let mut k = parse::load_crate_with(dir, *enabled).map_err(|e| format!("deps: {name} {version} not read: {e}"))?;
    // Sites inside it show as `git2-0.20.1/src/build.rs:288`: the crate, and the path under the
    // registry's source directory.
    if let Some(parent) = dir.parent() {
        k.root = parent.to_path_buf();
    }
    // The summaries of the crates below it, in the order they were made.
    let mut sub = job.missing.clone();
    for fx in below {
        sub.extend(fx.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    sub.insert(SCOPE.into(), job.scope.clone());
    analyze::analyze(&mut k, rules, None, &sub);
    sub.remove(SCOPE);
    let prefix = format!("{name}::");
    let mut fx = Extern::new();
    let mut at = places(&k);
    for (id, f) in k.fns.iter().filter(|(_, f)| f.owner.is_none()) {
        let Some(rest) = id.strip_prefix("crate::") else { continue };
        io_entry(f, &format!("{prefix}{rest}"), &mut fx);
        if f.effects.is_empty() && f.unknown.is_empty() {
            continue;
        }
        fx.insert(format!("{prefix}{rest}"), summary(&k, id, f, &prefix));
        if let Some(v) = at.remove(id) {
            fx.insert(format!("places {prefix}{rest}"), v);
        }
    }
    fx.extend(analyze::alias_entries(&k, &prefix));
    into_iter_next(&k, &prefix, &mut fx);
    fx.insert(format!("crate {name}"), vec![]);
    fx.extend(k.activated.iter().map(|p| (format!("calls {p}"), vec![])));
    export_aliases(&k, &prefix, &mut fx, &sub);
    if let Some(f) = file {
        let _ = std::fs::create_dir_all(f.parent().unwrap());
        let _ = std::fs::write(f, pack(&fx));
    }
    Ok(fx)
}

fn load_registry(root: &Path, rules: &BTreeMap<String, String>, feats: &Features, ext: &mut Extern, warnings: &mut Vec<String>) -> String {
    let Some(lock_path) = root.ancestors().map(|d| d.join("Cargo.lock")).find(|p| p.exists()) else { return String::new() };
    let Some(lock) = read_toml(&lock_path) else { return String::new() };
    let Some(pkgs) = lock.get("package").and_then(|p| p.as_array()) else { return String::new() };
    let pkgs: Vec<LockPkg> = pkgs
        .iter()
        .filter_map(|p| {
            Some(LockPkg {
                name: p.get("name")?.as_str()?.to_string(),
                version: p.get("version")?.as_str()?.to_string(),
                registry: p.get("source").and_then(|s| s.as_str()).is_some_and(|s| s.starts_with("registry+")),
                deps: p
                    .get("dependencies")
                    .and_then(|d| d.as_array())
                    .map(|d| d.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                    .unwrap_or_default(),
            })
        })
        .collect();
    let mut by_name: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, p) in pkgs.iter().enumerate() {
        by_name.entry(p.name.as_str()).or_default().push(i);
    }
    // A dependency entry is "name" (unique in the lock) or "name version [(source)]".
    let resolve = |d: &str| -> Option<usize> {
        let mut it = d.split(' ');
        let name = it.next()?;
        let cands = by_name.get(name)?;
        match it.next() {
            None => cands.first().copied(),
            Some(v) => cands.iter().copied().find(|&i| pkgs[i].version == v),
        }
    };
    let Some(root_name) = read_toml(&root.join("Cargo.toml"))
        .and_then(|t| Some(t.get("package")?.get("name")?.as_str()?.to_string()))
    else {
        return String::new();
    };
    let Some(start) = by_name.get(root_name.as_str()).and_then(|c| c.iter().copied().find(|&i| !pkgs[i].registry)) else { return String::new() };
    let srcs = registry_src_dirs();
    if srcs.is_empty() {
        return String::new();
    }
    let cache = cache_dir();
    let rules_key = rules_key(rules);
    let t0 = std::time::Instant::now();
    let mut keys: BTreeMap<usize, String> = BTreeMap::new();
    let (mut made, mut cached) = (0, 0);
    let mut substituted: Vec<String> = vec![];
    let mut missing = Extern::new();
    let mut visiting = BTreeSet::new();
    // Post-order: a crate after the crates it depends on.
    fn visit(
        i: usize,
        pkgs: &[LockPkg],
        resolve: &dyn Fn(&str) -> Option<usize>,
        order: &mut Vec<usize>,
        visiting: &mut BTreeSet<usize>,
        only: Option<&BTreeSet<String>>,
    ) {
        if !visiting.insert(i) {
            return;
        }
        for d in &pkgs[i].deps {
            if let Some(j) = resolve(d) {
                if only.is_some_and(|o| !o.contains(&pkgs[j].name)) {
                    continue;
                }
                if !(pkgs[j].registry && skipped(&pkgs[j].name)) {
                    visit(j, pkgs, resolve, order, visiting, None);
                }
            }
        }
        order.push(i);
    }
    // The lockfile lists the crate's dev- and build-dependencies with the others; its library
    // uses none of them, and a method call fnreach cannot type is guessed among the methods of
    // the crates read (`.len()` would be tokio's, for a crate that only tests with it).
    let normal = normal_deps(&root.join("Cargo.toml")).filter(|n| pkgs[start].deps.iter().filter_map(|d| resolve(d)).any(|j| n.contains(&pkgs[j].name)));
    let mut order = vec![];
    visit(start, &pkgs, &resolve, &mut order, &mut visiting, normal.as_ref());
    // Each crate's library name, and the ones of every crate it depends on, directly or not.
    let mut names: BTreeMap<usize, String> = BTreeMap::new();
    let mut below: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
    // Each crate's summary, by its place in `order`, and the places of the crates below each
    // crate: its analysis sees theirs only. One map of every summary made so far would make
    // each crate cost as much as all the others (120 000 entries at the end, on cargo).
    let mut frags: Vec<Extern> = vec![];
    let mut below_at: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    let mut said = 0u64;
    let mut jobs: Vec<Job> = vec![];
    for i in order {
        let p = &pkgs[i];
        let mut b: BTreeSet<String> = BTreeSet::new();
        let mut b_at: BTreeSet<usize> = BTreeSet::new();
        for j in p.deps.iter().filter_map(|d| resolve(d)) {
            b.extend(names.get(&j).cloned());
            b.extend(below.get(&j).into_iter().flatten().cloned());
            if let Some(at) = below_at.get(&j) {
                b_at.extend(at.iter().copied());
            }
        }
        below.insert(i, b);
        below_at.insert(i, b_at);
        // This crate's place: empty unless it has a summary.
        frags.push(Extern::new());
        let slot = frags.len() - 1;
        if !p.registry {
            names.insert(i, p.name.replace('-', "_"));
            continue;
        }
        let exact = srcs.iter().map(|s| s.join(format!("{}-{}", p.name, p.version))).find(|d| d.join("Cargo.toml").exists());
        // A lockfile shipped with a published crate may pin a version not downloaded here: the
        // newest compatible one that is (same major, or same minor below 1.0) reads the same
        // calls nearly always.
        let near = || {
            let (dir, v) = compatible(&srcs, &p.name, &p.version)?;
            substituted.push(format!("{} {} for {}", p.name, v, p.version));
            Some(dir)
        };
        let Some(dir) = exact.or_else(near) else {
            // Not downloaded (a dependency for another platform, such as `xattr` on Windows):
            // a call into it is an unknown, not nothing.
            ext.insert(format!("missing {}", p.name.replace('-', "_")), vec![]);
            missing.insert(format!("missing {}", p.name.replace('-', "_")), vec![]);
            continue;
        };
        names.insert(i, lib_name(&dir).unwrap_or_else(|| p.name.replace('-', "_")));
        if read_toml(&dir.join("Cargo.toml"))
            .is_some_and(|t| t.get("lib").and_then(|l| l.get("proc-macro")).and_then(|b| b.as_bool()) == Some(true))
        {
            continue;
        }
        let dep_keys: Vec<&str> = p.deps.iter().filter_map(|d| resolve(d)).filter_map(|j| keys.get(&j)).map(String::as_str).collect();
        let enabled = feats.get(&(p.name.clone(), p.version.clone()));
        // The features it is built with: another project may enable others.
        let fkey = enabled.map(|f| f.iter().cloned().collect::<Vec<_>>().join(",")).unwrap_or_else(|| "*".into());
        let key = crate::hash::hash_str(&format!("{}-{}|{rules_key}|{fkey}|{}", p.name, p.version, dep_keys.join(",")));
        keys.insert(i, key.clone());
        let file = cache.as_ref().map(|c| c.join(format!("{}-{}-{key}.json", p.name, p.version)));
        if let Some(fx) = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| unpack(&t)) {
            // Used now: `prune_cache` keeps it.
            if let Some(f) = &file {
                let _ = std::fs::File::options().write(true).open(f).and_then(|h| h.set_modified(std::time::SystemTime::now()));
            }
            below_at.get_mut(&i).unwrap().insert(slot);
            frags[slot] = fx;
            cached += 1;
            continue;
        }
        let Some(name) = lib_name(&dir) else { continue };
        below_at.get_mut(&i).unwrap().insert(slot);
        let deps: Vec<usize> = below_at[&i].iter().copied().filter(|&j| j != slot).collect();
        // What a call fnreach cannot follow may run: only code of the crates it can reach.
        let scope = below[&i].iter().map(|n| (n.clone(), String::new(), false)).collect();
        jobs.push(Job { slot, name, version: p.version.clone(), dir, enabled, file, deps, missing: missing.clone(), scope });
    }
    // The crates not in the cache, each once the crates below it are done: on as many threads
    // as there are cores. Each sees the same summaries in any order, so the result is the same.
    let mut frags: Vec<Arc<Extern>> = frags.into_iter().map(Arc::new).collect();
    let mut finished: Vec<bool> = vec![true; frags.len()];
    for j in &jobs {
        finished[j.slot] = false;
    }
    let n_jobs = jobs.len();
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get()).min(n_jobs.max(1));
    let (job_tx, job_rx) = std::sync::mpsc::channel::<(&Job, Vec<Arc<Extern>>)>();
    let job_rx = std::sync::Mutex::new(job_rx);
    std::thread::scope(|sc| {
        let (out_tx, out_rx) = std::sync::mpsc::channel::<(usize, Result<Extern, String>)>();
        for _ in 0..threads {
            let (job_rx, out_tx) = (&job_rx, out_tx.clone());
            sc.spawn(move || loop {
                let Ok((job, below)) = job_rx.lock().unwrap().recv() else { break };
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| summarize(job, &below, rules)));
                let r = r.unwrap_or_else(|_| Err(format!("deps: {} {} not read: fnreach panicked on it", job.name, job.version)));
                if out_tx.send((job.slot, r)).is_err() {
                    break;
                }
            });
        }
        drop(out_tx);
        let mut pending: Vec<&Job> = jobs.iter().collect();
        let (mut running, mut done_n) = (0usize, 0usize);
        loop {
            let ready: Vec<&Job> = pending.iter().copied().filter(|j| j.deps.iter().all(|&d| finished[d])).collect();
            pending.retain(|j| !j.deps.iter().all(|&d| finished[d]));
            for j in ready {
                let below = j.deps.iter().map(|&d| frags[d].clone()).collect();
                let _ = job_tx.send((j, below));
                running += 1;
            }
            if running == 0 {
                break;
            }
            let Ok((slot, r)) = out_rx.recv() else { break };
            running -= 1;
            done_n += 1;
            finished[slot] = true;
            match r {
                Ok(fx) => {
                    frags[slot] = Arc::new(fx);
                    made += 1;
                }
                Err(w) => warnings.push(w),
            }
            // The first run on a large dependency tree takes a minute: say so, and how far it is.
            if t0.elapsed().as_secs() >= said + 5 {
                said = t0.elapsed().as_secs();
                eprintln!("fnreach: summarizing dependencies (once per crate version, then cached): {done_n} of {n_jobs} done");
            }
        }
        drop(job_tx);
    });
    let frags: Vec<Extern> = frags.into_iter().map(|f| Arc::try_unwrap(f).unwrap_or_else(|f| (*f).clone())).collect();
    // Every summary, for the crates of the workspace: later ones win, as they were made.
    for fx in frags {
        ext.extend(fx);
    }
    if let Some(c) = &cache {
        prune_cache(c);
    }
    // Nothing to say when every summary came from the cache.
    if made > cached {
        warnings.push(format!(
            "deps: summarized {made} registry crates in {:.1}s ({cached} from the cache{})",
            t0.elapsed().as_secs_f64(),
            cache.as_ref().map(|c| format!(", {}", c.display())).unwrap_or_default()
        ));
        if !substituted.is_empty() {
            warnings.push(format!(
                "deps: the version the lockfile names is not downloaded, so a compatible one was read: {}",
                substituted.join(", ")
            ));
        }
    }
    crate::hash::hash_str(&keys.values().cloned().collect::<Vec<_>>().join(","))
}

/// The packages a manifest's `[dependencies]` name, for every target: not the dev- and
/// build-dependencies. `None` when the manifest names none.
fn normal_deps(manifest: &Path) -> Option<BTreeSet<String>> {
    let t = read_toml(manifest)?;
    let mut out = BTreeSet::new();
    let mut add = |deps: Option<&toml::Value>| {
        for (name, v) in deps.and_then(|d| d.as_table()).into_iter().flatten() {
            out.insert(v.get("package").and_then(|p| p.as_str()).unwrap_or(name).to_string());
        }
    };
    add(t.get("dependencies"));
    for (_, target) in t.get("target").and_then(|x| x.as_table()).into_iter().flatten() {
        add(target.get("dependencies"));
    }
    (!out.is_empty()).then_some(out)
}

/// Summaries no run has used for this long are deleted.
const CACHE_KEEP: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 3600);

/// Delete summaries unused for `CACHE_KEEP` (a read refreshes a file's time), at most once a
/// day. Old versions of a crate, and summaries made by older versions of fnreach, go this way.
/// The newest version of `name` in the registry sources that is semver-compatible with
/// `version`, and its directory.
fn compatible(srcs: &[PathBuf], name: &str, version: &str) -> Option<(PathBuf, String)> {
    let parse = |v: &str| -> Option<(u64, u64, u64)> {
        let mut it = v.split(['.', '-', '+']);
        Some((it.next()?.parse().ok()?, it.next()?.parse().ok()?, it.next()?.parse().ok()?))
    };
    let want = parse(version)?;
    let same = |v: (u64, u64, u64)| if want.0 == 0 { v.0 == 0 && v.1 == want.1 } else { v.0 == want.0 };
    let pre = format!("{name}-");
    let mut best: Option<((u64, u64, u64), PathBuf, String)> = None;
    for s in srcs {
        let Ok(rd) = std::fs::read_dir(s) else { continue };
        for e in rd.flatten() {
            let f = e.file_name().to_string_lossy().to_string();
            let Some(v) = f.strip_prefix(&pre) else { continue };
            // `clap_lex-1.1.0`, not `clap_lex_x-1.0` (a name continues with a letter).
            if !v.starts_with(|c: char| c.is_ascii_digit()) || v.contains('-') {
                continue;
            }
            let Some(t) = parse(v) else { continue };
            if same(t) && best.as_ref().is_none_or(|b| t > b.0) && e.path().join("Cargo.toml").exists() {
                best = Some((t, e.path(), v.to_string()));
            }
        }
    }
    best.map(|(_, d, v)| (d, v))
}

fn prune_cache(dir: &Path) {
    use std::time::{Duration, SystemTime};
    let now = SystemTime::now();
    let stamp = dir.join(".pruned");
    let age = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| now.duration_since(t).ok());
    // The stamp holds the newest summary format that pruned here. Summaries of an older
    // format are never read again: the first run of a newer fnreach removes every file this
    // run did not read or write (an older fnreach run later removes nothing of the newer's).
    let seen: u32 = std::fs::read_to_string(&stamp).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
    let current: u32 = SUMMARY_VERSION.parse().unwrap_or(0);
    let outdated = STARTED.get().filter(|_| seen < current);
    if outdated.is_none() && age(&stamp).is_some_and(|a| a < Duration::from_secs(24 * 3600)) {
        return;
    }
    let _ = std::fs::write(&stamp, seen.max(current).to_string());
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let stale = outdated.is_some_and(|t| std::fs::metadata(&p).and_then(|m| m.modified()).is_ok_and(|m| m < *t));
        if stale || age(&p).is_some_and(|a| a > CACHE_KEEP) {
            let _ = std::fs::remove_file(&p);
        }
    }
}

/// When this run first asked for the cache directory: before it read or wrote a summary.
static STARTED: std::sync::OnceLock<std::time::SystemTime> = std::sync::OnceLock::new();

/// A summary on disk: each distinct witness once. A crate's functions repeat a few long
/// chains thousands of times (jiff: 71 000 entries, 1 500 distinct witnesses; 49 MB written
/// out in full, which is what made a run with every summary cached take seconds).
#[derive(serde::Serialize, serde::Deserialize)]
struct Packed {
    w: Vec<String>,
    f: std::collections::BTreeMap<String, Vec<(String, u32, bool)>>,
}

fn pack(fx: &Extern) -> String {
    let mut index: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    let mut w: Vec<String> = vec![];
    let mut f = std::collections::BTreeMap::new();
    for (k, v) in fx {
        let v = v
            .iter()
            .map(|(effect, witness, possible)| {
                let n = *index.entry(witness.as_str()).or_insert_with(|| {
                    w.push(witness.clone());
                    w.len() as u32 - 1
                });
                (effect.clone(), n, *possible)
            })
            .collect();
        f.insert(k.clone(), v);
    }
    serde_json::to_string(&Packed { w, f }).unwrap_or_default()
}

fn unpack(text: &str) -> Option<Extern> {
    let Packed { w, f } = serde_json::from_str(text).ok()?;
    f.into_iter()
        .map(|(k, v)| {
            let v: Option<Vec<_>> = v.into_iter().map(|(effect, n, possible)| Some((effect, w.get(n as usize)?.clone(), possible))).collect();
            Some((k, v?))
        })
        .collect()
}

/// cargo's unpacked registry sources: `$CARGO_HOME/registry/src/*`.
fn registry_src_dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("CARGO_HOME").map(PathBuf::from).or_else(|| {
        std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME")).map(|h| PathBuf::from(h).join(".cargo"))
    });
    let Some(home) = home else { return vec![] };
    std::fs::read_dir(home.join("registry").join("src"))
        .map(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect())
        .unwrap_or_default()
}

/// Where dependency summaries are cached: `FNREACH_CACHE_DIR`, else the user's cache directory.
fn cache_dir() -> Option<PathBuf> {
    STARTED.get_or_init(std::time::SystemTime::now);
    if let Some(d) = std::env::var_os("FNREACH_CACHE_DIR") {
        return Some(PathBuf::from(d).join("deps"));
    }
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))?;
    Some(base.join("fnreach").join("deps"))
}

/// Other crates name a function by the path they import it from, which is often a re-export
/// (`pub use connect::function::connect`). So the summary also holds every `use` alias of the
/// crate whose target has a summary, chased through chains of re-exports.
fn export_aliases(k: &crate::model::Crate, prefix: &str, fx: &mut Extern, ext: &Extern) {
    let key = |abs: &[String]| -> Option<String> {
        (abs.first().map(String::as_str) == Some("crate")).then(|| format!("{prefix}{}", abs[1..].join("::")))
    };
    let split = |m: &str| -> Vec<String> { m.split("::").map(str::to_string).collect() };
    for _ in 0..6 {
        let mut add: Vec<(String, Vec<(String, String, bool)>)> = vec![];
        for (mpath, m) in &k.modules {
            let here = split(mpath);
            for (alias, segs) in &m.uses {
                let Some(first) = segs.first() else { continue };
                // The target as an absolute path in this crate, if it is one.
                let abs: Vec<String> = match first.as_str() {
                    "crate" => segs.clone(),
                    "self" => here.iter().chain(&segs[1..]).cloned().collect(),
                    "super" => {
                        let mut base = here.clone();
                        let mut rest = &segs[..];
                        while rest.first().map(String::as_str) == Some("super") {
                            base.pop();
                            rest = &rest[1..];
                        }
                        base.into_iter().chain(rest.iter().cloned()).collect()
                    }
                    // `use function::connect`: relative to this module when it names a child.
                    _ if k.modules.contains_key(&format!("{mpath}::{first}")) => here.iter().chain(segs).cloned().collect(),
                    // Another crate's type alias (`pub use rustc_hash::FxHashMap as HashMap`).
                    _ => {
                        let a = key(&here.iter().cloned().chain([alias.clone()]).collect::<Vec<_>>());
                        if let (Some(v), Some(a)) = (ext.get(&format!("type {}", segs.join("::"))), a) {
                            if !fx.contains_key(&format!("type {a}")) {
                                add.push((format!("type {a}"), v.clone()));
                            }
                        }
                        continue;
                    }
                };
                let (Some(t), Some(a)) = (key(&abs), key(&here.iter().cloned().chain([alias.clone()]).collect::<Vec<_>>())) else {
                    continue;
                };
                // A module and the function it re-exports often share a name (`mod connect;
                // pub use connect::connect`): the alias then also stands for `t::name`.
                let found = fx.get(&t).or_else(|| fx.get(&format!("{t}::{}", abs.last().unwrap())));
                for pre in ["io ", "at ", "exits ", "callees "] {
                    let v = fx.get(&format!("{pre}{t}")).or_else(|| fx.get(&format!("{pre}{t}::{}", abs.last().unwrap())));
                    if let Some(v) = v {
                        if !fx.contains_key(&format!("{pre}{a}")) {
                            add.push((format!("{pre}{a}"), v.clone()));
                        }
                    }
                }
                if let Some(v) = found {
                    if !fx.contains_key(&a) {
                        add.push((a.clone(), v.clone()));
                    }
                }
                // A re-exported type (`pub use auto::AutoStream`): its methods under the new
                // name too (`anstream::AutoStream::new`).
                let under = format!("{t}::");
                for (kk, v) in fx.iter() {
                    let (io, kk) = match ["io ", "at ", "exits ", "callees "].iter().find_map(|p| kk.strip_prefix(p).map(|x| (*p, x))) {
                        Some(x) => x,
                        None => ("", kk.as_str()),
                    };
                    let Some(rest) = kk.strip_prefix(&under) else { continue };
                    if !rest.contains("::") {
                        let n = format!("{io}{a}::{rest}");
                        if !fx.contains_key(&n) {
                            add.push((n, v.clone()));
                        }
                    }
                }
                // A re-exported type alias (`pub use manifest::TomlLints`).
                if let Some(v) = fx.get(&format!("type {t}")) {
                    if !fx.contains_key(&format!("type {a}")) {
                        add.push((format!("type {a}"), v.clone()));
                    }
                }
            }
        }
        if add.is_empty() {
            break;
        }
        fx.extend(add);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unused_summaries_are_pruned_once_a_day() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-prune-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (old, new) = (dir.join("a-1.0.0-x.json"), dir.join("a-1.1.0-y.json"));
        for f in [&old, &new] {
            std::fs::write(f, "{}").unwrap();
        }
        let long_ago = std::time::SystemTime::now() - CACHE_KEEP - std::time::Duration::from_secs(3600);
        std::fs::File::options().write(true).open(&old).unwrap().set_modified(long_ago).unwrap();
        prune_cache(&dir);
        assert!(!old.exists() && new.exists());
        // Not again within a day.
        std::fs::File::options().write(true).open(&new).unwrap().set_modified(long_ago).unwrap();
        prune_cache(&dir);
        assert!(new.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// A `for` loop over a type that is not an iterator itself (`WalkDir`) runs the `next` of the
/// iterator its `IntoIterator` impl returns: `X::next` gets the summary of that type's `next`,
/// so the loop does not stand for every `next` of the crate.
/// The return type in a function's display (`fn WalkDir::into_iter(self) -> IntoIter`).
fn ret_of(display: &str) -> Option<String> {
    let (_, r) = display.split_once(") ->")?;
    let r = r.split("  (").next()?.split(" where").next()?.trim().trim_end_matches('{').trim();
    (!r.is_empty()).then(|| r.to_string())
}

fn into_iter_next(k: &crate::model::Crate, prefix: &str, fx: &mut Extern) {
    let short = |t: &str| t.split('<').next().unwrap_or(t).rsplit("::").next().unwrap_or(t).trim().to_string();
    for f in k.fns.values() {
        let (Some(st), Some(tr)) = (&f.self_ty, &f.trait_impl) else { continue };
        if short(&f.name) != "into_iter" || short(tr) != "IntoIterator" {
            continue;
        }
        let Some(ret) = ret_of(&f.display).map(|r| short(&r)) else { continue };
        if ret.is_empty() || ret == "Self" || ret == short(st) {
            continue;
        }
        let nexts: Vec<&String> = k
            .fns
            .iter()
            .filter(|(_, g)| short(&g.name) == "next" && g.self_ty.as_deref().map(short).as_deref() == Some(ret.as_str()))
            .map(|(id, _)| id)
            .collect();
        let [next] = nexts[..] else { continue };
        let Some(rest) = next.strip_prefix("crate::") else { continue };
        let Some(v) = fx.get(&format!("{prefix}{rest}")).cloned() else { continue };
        let Some((path, _)) = f.id.strip_prefix("crate::").and_then(|r| r.rsplit_once("::")) else { continue };
        fx.entry(format!("{prefix}{path}::next")).or_insert(v);
    }
    // Methods that return their own type (`WalkDir::new(p).contents_first(true)`, a builder):
    // the value keeps its type through them.
    for (id, f) in &k.fns {
        let (Some(st), Some(rest)) = (&f.self_ty, id.strip_prefix("crate::")) else { continue };
        let Some(ret) = ret_of(&f.display) else { continue };
        if ret == "Self" || ret == short(st) && !st.contains('<') {
            fx.insert(format!("self {prefix}{rest}"), vec![]);
        }
    }
}
