//! Deterministic bottom-up derivation: name resolution, call graph, effect
//! propagation to a fixpoint, and roll-up of facts into modules.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::model::*;
use crate::scip;

/// Path prefix -> effect. Longest matching prefix wins; matching is per path
/// segment. Projects extend this with an `[effects]` table in `lod.toml`.
const RULES: &[(&str, &str)] = &[
    ("std::fs::read", "fs.read"),
    ("std::fs::read_to_string", "fs.read"),
    ("std::fs::read_dir", "fs.read"),
    ("std::fs::metadata", "fs.read"),
    ("std::fs::canonicalize", "fs.read"),
    ("std::fs::File::open", "fs.read"),
    ("std::fs::write", "fs.write"),
    ("std::fs::File::create", "fs.write"),
    ("std::fs::OpenOptions", "fs.write"),
    ("std::fs::create_dir", "fs.write"),
    ("std::fs::create_dir_all", "fs.write"),
    ("std::fs::remove_file", "fs.write"),
    ("std::fs::remove_dir", "fs.write"),
    ("std::fs::remove_dir_all", "fs.write"),
    ("std::fs::rename", "fs.write"),
    ("std::fs::copy", "fs.write"),
    ("std::fs", "fs"),
    ("std::net", "net"),
    ("tokio::net", "net"),
    ("reqwest", "net"),
    ("ureq", "net"),
    ("hyper", "net"),
    ("std::process", "process"),
    ("std::env", "env"),
    ("std::time::SystemTime::now", "time"),
    ("std::time::Instant::now", "time"),
    ("chrono::Utc::now", "time"),
    ("chrono::Local::now", "time"),
    ("rand", "random"),
    ("std::thread::spawn", "thread"),
    ("tokio::spawn", "thread"),
    ("std::io::stdin", "stdin"),
    ("std::io::stdout", "stdout"),
    ("std::io::stderr", "stderr"),
];

/// Rules for functions a SCIP index covers, applied before the project's own.
/// There, method calls on std types resolve, so `process` can mean what it
/// says (a child process is started) instead of "uses `std::process`". An
/// empty effect means "no effect".
const EXACT_RULES: &[(&str, &str)] = &[
    ("std::process", ""),
    ("std::process::Command::spawn", "process"),
    ("std::process::Command::output", "process"),
    ("std::process::Command::status", "process"),
    ("std::os::unix::process::CommandExt::exec", "process"),
];

const PANIC_METHODS: &[&str] = &["unwrap", "expect", "unwrap_err", "expect_err"];

/// Methods of std types. For `x.get()` with an unknown receiver type, a std
/// method is far more likely than a crate method that shares the name, so
/// such calls are not linked by name (they still are when the receiver is `self`).
const COMMON_STD_METHODS: &[&str] = &[
    "new", "default", "len", "is_empty", "push", "push_str", "pop", "insert", "remove", "get", "get_mut",
    "contains", "contains_key", "iter", "iter_mut", "into_iter", "map", "map_err", "and_then", "or_else",
    "ok", "err", "ok_or", "ok_or_else", "unwrap_or", "unwrap_or_else", "unwrap_or_default", "is_some",
    "is_none", "is_ok", "is_err", "as_deref", "as_ref", "as_mut", "as_str", "as_slice", "as_bytes",
    "clone", "cloned", "copied", "to_string", "to_owned", "into", "from", "try_into", "try_from", "fmt",
    "eq", "ne", "cmp", "partial_cmp", "hash", "next", "peek", "collect", "join", "split", "splitn",
    "trim", "trim_start", "trim_end", "starts_with", "ends_with", "strip_prefix", "strip_suffix", "find",
    "filter", "filter_map", "flat_map", "chars", "bytes", "lines", "write", "write_all", "write_fmt",
    "read", "read_to_string", "flush", "extend", "first", "last", "sort", "sort_by", "sort_by_key",
    "dedup", "keys", "values", "entry", "or_insert", "or_insert_with", "or_default", "parse", "display",
    "take", "skip", "drain", "retain", "any", "all", "count", "sum", "max", "min", "max_by_key",
    "min_by_key", "zip", "rev", "enumerate", "replace", "to_lowercase", "to_uppercase", "chain", "fold",
    "for_each", "position", "borrow", "borrow_mut", "lock", "send", "recv", "split_at", "chunks",
    "windows", "is_dir", "is_file", "exists", "file_name", "extension", "parent", "to_path_buf",
    "with_capacity", "capacity", "truncate", "clear", "append", "deref", "deref_mut", "drop", "index",
];

pub fn analyze(k: &mut Crate, extra_rules: &BTreeMap<String, String>, scip: Option<&scip::Index>) {
    let own = |base: &[&[(&str, &str)]]| -> Vec<(String, String)> {
        let mut r: Vec<(String, String)> =
            base.iter().flat_map(|t| t.iter()).map(|(a, b)| (a.to_string(), b.to_string())).collect();
        r.extend(extra_rules.iter().map(|(a, b)| (a.clone(), b.clone())));
        r
    };
    let name_rules = own(&[RULES]);
    let exact_rules = own(&[RULES, EXACT_RULES]);

    // Without a SCIP index there is no type inference: `x.foo()` links to
    // crate methods named `foo` (an over-approximation, the safe direction
    // for "never does X" contracts), except that `self.foo()` links to the
    // method of the enclosing type, and common std method names are not
    // linked by name. Functions the index covers use its resolution instead.
    let mut by_name: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut by_type: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for f in k.fns.values() {
        if let Some(ty) = &f.self_ty {
            let m = last_seg(&f.name).to_string();
            by_type.entry((ty.clone(), m.clone())).or_default().push(f.id.clone());
            if f.is_method {
                by_name.entry(m).or_default().push(f.id.clone());
            }
        }
    }
    let exact = scip.map(|ix| Exact::new(k, ix));
    if let Some(x) = &exact {
        let missed = k.fns.len() - x.covered.len();
        if missed > 0 {
            k.warnings.push(format!(
                "scip: {missed} of {} functions are not in the index (cfg'd out for the indexed target, or the index is stale); their calls are resolved by name",
                k.fns.len()
            ));
        }
    }

    let ids: Vec<String> = k.fns.keys().cloned().collect();
    // Method calls in indexed functions that rust-analyzer could not resolve: they are not
    // linked, so an effect behind one would be missed. `LOD_DEBUG_UNRESOLVED=1` lists them.
    let unresolved: RefCell<Vec<String>> = RefCell::new(vec![]);
    let links: Vec<(BTreeMap<String, usize>, EffectMap)> = {
        let r = Resolver::new(k);
        ids.iter()
            .map(|id| {
                let f = &k.fns[id];
                let mut callees = BTreeMap::new();
                let mut effects = EffectMap::new();
                for (e, src, line) in &f.direct {
                    effects.entry(e.clone()).or_insert(Reason::Direct { source: src.clone(), line: *line });
                }
                let site = exact.as_ref().and_then(|x| x.covered.get(id).map(|&file| (x, file)));
                let rules = if site.is_some() { &exact_rules } else { &name_rules };
                for (segs, line, col) in &f.refs {
                    let name = segs.last().map(String::as_str).unwrap_or("");
                    if let Some(sym) = site.and_then(|(x, file)| x.ix.at(file, *line, *col, name)) {
                        let (x, _) = site.unwrap();
                        if x.ix.is_local(sym) {
                            continue;
                        }
                        let targets = x.targets(k, sym);
                        if !targets.is_empty() {
                            for t in targets.into_iter().filter(|t| t != id) {
                                callees.entry(t).or_insert(*line);
                            }
                            continue;
                        }
                        // External: the defining path, and the path as written
                        // (re-exports such as `std::io::stdout` are only in the latter).
                        if let Some(e) = x.ix.path(sym).and_then(|p| match_rule(rules, &p).map(|e| (e, p))) {
                            effects.entry(e.0).or_insert(Reason::Direct { source: e.1, line: *line });
                            continue;
                        }
                        let p = r.resolve(&f.module, f.self_ty.as_deref(), segs);
                        if !p.starts_with("crate::") {
                            if let Some(e) = match_rule(rules, &p) {
                                effects.entry(e).or_insert(Reason::Direct { source: p.clone(), line: *line });
                            }
                        }
                        continue;
                    }
                    let p = r.resolve(&f.module, f.self_ty.as_deref(), segs);
                    let targets = fn_targets(k, &p, &by_type);
                    if !targets.is_empty() {
                        for t in targets.into_iter().filter(|t| t != id) {
                            callees.entry(t).or_insert(*line);
                        }
                    } else if let Some(e) = match_rule(rules, &p) {
                        effects.entry(e).or_insert(Reason::Direct { source: p.clone(), line: *line });
                    }
                }
                for (m, line, col, on_self) in &f.method_calls {
                    if PANIC_METHODS.contains(&m.as_str()) {
                        effects
                            .entry("panic".into())
                            .or_insert(Reason::Direct { source: format!(".{m}()"), line: *line });
                    }
                    if let Some((x, file)) = site {
                        // Covered by the index: a method call it could not
                        // resolve is not linked by name.
                        let Some(sym) = x.ix.at(file, *line, *col, m) else {
                            unresolved.borrow_mut().push(format!("{id}:{line} .{m}()"));
                            continue;
                        };
                        let targets = x.targets(k, sym);
                        if targets.is_empty() {
                            if let Some(e) = x.ix.path(sym).and_then(|p| match_rule(rules, &p).map(|e| (e, p))) {
                                effects.entry(e.0).or_insert(Reason::Direct { source: e.1, line: *line });
                            }
                        }
                        for t in targets.into_iter().filter(|t| t != id) {
                            callees.entry(t).or_insert(*line);
                        }
                        continue;
                    }
                    let own = match (on_self, &f.self_ty) {
                        (true, Some(ty)) => by_type.get(&(ty.clone(), m.clone())).cloned().unwrap_or_default(),
                        _ => vec![],
                    };
                    let targets = if !own.is_empty() {
                        own
                    } else if COMMON_STD_METHODS.contains(&m.as_str()) {
                        vec![]
                    } else {
                        by_name.get(m).cloned().unwrap_or_default()
                    };
                    for t in targets.into_iter().filter(|t| t != id) {
                        callees.entry(t).or_insert(*line);
                    }
                }
                (callees, effects)
            })
            .collect()
    };
    let unresolved = unresolved.into_inner();
    if !unresolved.is_empty() {
        k.warnings.push(format!(
            "scip: {} method calls in indexed functions were not resolved by rust-analyzer and are not linked",
            unresolved.len()
        ));
        if std::env::var_os("LOD_DEBUG_UNRESOLVED").is_some() {
            for u in &unresolved {
                eprintln!("unresolved: {u}");
            }
        }
    }
    for (id, (callees, effects)) in ids.iter().zip(links) {
        let f = k.fns.get_mut(id).unwrap();
        f.callees = callees;
        f.effects = effects;
    }

    // Propagate effects along the call graph until nothing changes.
    loop {
        let mut changed = false;
        for id in &ids {
            let callees: Vec<(String, usize)> = k.fns[id].callees.iter().map(|(a, b)| (a.clone(), *b)).collect();
            for (c, line) in callees {
                let ce: Vec<String> = k.fns[&c].effects.keys().cloned().collect();
                let f = k.fns.get_mut(id).unwrap();
                for e in ce {
                    if !f.effects.contains_key(&e) {
                        f.effects.insert(e, Reason::Via { callee: c.clone(), line });
                        changed = true;
                    }
                }
            }
        }
        if !changed {
            break;
        }
    }

    if k.modules.contains_key("crate") {
        rollup(k, "crate");
    }
}

fn rollup(k: &mut Crate, path: &str) {
    let children = k.modules[path].children.clone();
    for c in &children {
        rollup(k, c);
    }
    let mut eff = EffectMap::new();
    let mut errors = BTreeSet::new();
    let mut todo = 0;
    for fid in &k.modules[path].fns {
        let f = &k.fns[fid];
        for e in f.effects.keys() {
            eff.entry(e.clone()).or_insert(Reason::Child { node: fid.clone() });
        }
        if f.is_pub && f.trait_impl.is_none() {
            errors.extend(f.errors.iter().cloned());
        }
        todo += f.todo as usize;
    }
    for c in &children {
        let cm = &k.modules[c];
        for e in cm.effects.keys() {
            eff.entry(e.clone()).or_insert(Reason::Child { node: c.clone() });
        }
        if cm.is_pub {
            errors.extend(cm.errors.iter().cloned());
        }
        todo += cm.todo;
    }
    let m = k.modules.get_mut(path).unwrap();
    m.effects = eff;
    m.errors = errors;
    m.todo = todo;
}

/// Call resolution from a SCIP index.
struct Exact<'a> {
    ix: &'a scip::Index,
    /// Functions whose definition is in the index -> their document.
    covered: HashMap<String, usize>,
    /// Symbol -> the functions it defines (usually one).
    by_sym: HashMap<scip::Sym, Vec<String>>,
}

impl<'a> Exact<'a> {
    fn new(k: &Crate, ix: &'a scip::Index) -> Self {
        let mut covered = HashMap::new();
        let mut by_sym = HashMap::new();
        let mut docs: HashMap<&std::path::Path, Option<usize>> = HashMap::new();
        for f in k.fns.values() {
            let Some(file) = *docs.entry(f.file.as_path()).or_insert_with(|| ix.file_index(&k.rel(&f.file))) else { continue };
            let Some(sym) = ix.at(file, f.line, f.col, last_seg(&f.name)) else { continue };
            if !ix.defs(sym).contains(&(file, f.line)) {
                continue;
            }
            covered.insert(f.id.clone(), file);
            by_sym.entry(sym).or_insert_with(Vec::new).push(f.id.clone());
        }
        Exact { ix, covered, by_sym }
    }

    /// The crate functions a symbol can run: the function itself, or for a
    /// trait method, every implementation of it in the crate.
    fn targets(&self, k: &Crate, sym: scip::Sym) -> Vec<String> {
        let direct = self.by_sym.get(&sym).cloned().unwrap_or_default();
        // A trait's provided method can be overridden: a call through the trait may run the
        // default or any override, so it also gets the implementations.
        if !direct.is_empty() && !direct.iter().any(|id| k.fns.get(id).is_some_and(|f| f.trait_default)) {
            return direct;
        }
        let mut out: Vec<String> =
            self.ix.implementations(sym).iter().filter_map(|s| self.by_sym.get(s)).flatten().cloned().collect();
        if out.is_empty() && !self.ix.defs(sym).is_empty() {
            // A trait method defined in this crate without relationship data:
            // match implementations by trait and method name.
            if let Some(owner) = self.ix.owner(sym) {
                let name = self.ix.name(sym);
                out = k
                    .fns
                    .values()
                    .filter(|f| {
                        f.trait_impl.as_deref().is_some_and(|t| last_seg(t.split('<').next().unwrap_or(t)) == owner)
                            && last_seg(&f.name) == name
                    })
                    .map(|f| f.id.clone())
                    .collect();
            }
        }
        out.extend(direct);
        out.sort();
        out.dedup();
        out
    }
}

/// A resolved path names crate functions if it is a function id, or ends in
/// `Type::method` for a crate type (impl blocks may live in another module).
fn fn_targets(k: &Crate, p: &str, by_type: &BTreeMap<(String, String), Vec<String>>) -> Vec<String> {
    if k.fns.contains_key(p) {
        return vec![p.to_string()];
    }
    let segs: Vec<&str> = p.split("::").collect();
    if segs.len() >= 2 && (segs[0] == "crate" || segs.len() == 2) {
        let key = (segs[segs.len() - 2].to_string(), segs[segs.len() - 1].to_string());
        if let Some(v) = by_type.get(&key) {
            return v.clone();
        }
    }
    vec![]
}

/// Name resolution without a compiler: follows `use`, `pub use` re-exports,
/// glob imports (`use super::*`), `self`/`super`/`Self` and child modules.
struct Resolver<'a> {
    k: &'a Crate,
    cache: RefCell<HashMap<(String, String), Option<Segs>>>,
}

const MAX_DEPTH: usize = 12;

impl<'a> Resolver<'a> {
    fn new(k: &'a Crate) -> Self {
        Resolver { k, cache: RefCell::new(HashMap::new()) }
    }

    /// The absolute path a path expression in `module` refers to; external
    /// paths come back as written (with `core::`/`alloc::` mapped to `std::`).
    fn resolve(&self, module: &str, self_ty: Option<&str>, segs: &[String]) -> String {
        if segs.is_empty() {
            return String::new();
        }
        let msegs = split(module);
        let rest = &segs[1..];
        let abs = match segs[0].as_str() {
            "crate" => Some(segs.to_vec()),
            "self" => Some(cat(msegs, rest)),
            "super" => {
                let n = segs.iter().take_while(|s| *s == "super").count();
                Some(cat(up(msegs, n), &segs[n..]))
            }
            "Self" => self_ty.map(|t| {
                let base = self.name(module, t, 0).unwrap_or_else(|| cat(msegs.clone(), &[t.to_string()]));
                cat(base, rest)
            }),
            first => self.name(module, first, 0).map(|p| cat(p, rest)),
        };
        match abs {
            Some(a) => norm_std(self.canon(a, 0).join("::")),
            None => norm_std(segs.join("::")),
        }
    }

    /// Absolute path of the item `name` as seen from `module`.
    fn name(&self, module: &str, name: &str, depth: usize) -> Option<Segs> {
        if depth > MAX_DEPTH {
            return None;
        }
        let key = (module.to_string(), name.to_string());
        if let Some(hit) = self.cache.borrow().get(&key) {
            return hit.clone();
        }
        let r = self.name_uncached(module, name, depth);
        self.cache.borrow_mut().insert(key, r.clone());
        r
    }

    fn name_uncached(&self, module: &str, name: &str, depth: usize) -> Option<Segs> {
        let k = self.k;
        let m = k.modules.get(module)?;
        let local = format!("{module}::{name}");
        if k.fns.contains_key(&local) || k.modules.contains_key(&local) || m.types.iter().any(|t| t.name == name) {
            return Some(split(&local));
        }
        if let Some(u) = m.uses.get(name) {
            return Some(self.canon(self.absolutize(module, u), depth + 1));
        }
        for g in &m.globs {
            let gm = self.canon(self.absolutize(module, g), depth + 1).join("::");
            if gm != module && k.modules.contains_key(&gm) {
                if let Some(r) = self.name(&gm, name, depth + 1) {
                    return Some(r);
                }
            }
        }
        None
    }

    /// Rewrite a `crate::` path so each segment is where the item really is
    /// (through re-exports): `crate::Foo::new` -> `crate::foo::Foo::new`.
    fn canon(&self, segs: Segs, depth: usize) -> Segs {
        if segs.first().map(String::as_str) != Some("crate") || depth > MAX_DEPTH {
            return segs;
        }
        let mut cur = "crate".to_string();
        for (i, s) in segs.iter().enumerate().skip(1) {
            let child = format!("{cur}::{s}");
            if self.k.modules.contains_key(&child) {
                cur = child;
                continue;
            }
            return match self.name(&cur, s, depth + 1) {
                Some(r) if self.k.modules.contains_key(&r.join("::")) => {
                    let mut out = r;
                    out.extend_from_slice(&segs[i + 1..]);
                    self.canon(out, depth + 1)
                }
                Some(r) => cat(r, &segs[i + 1..]),
                None => cat(split(&cur), &segs[i..]),
            };
        }
        split(&cur)
    }

    /// Make a `use` path absolute: `self::`/`super::` and 2018-style paths
    /// that start with a child module become `crate::...`.
    fn absolutize(&self, module: &str, u: &[String]) -> Segs {
        let msegs = split(module);
        match u.first().map(String::as_str) {
            Some("crate") => u.to_vec(),
            Some("self") => cat(msegs, &u[1..]),
            Some("super") => {
                let n = u.iter().take_while(|s| *s == "super").count();
                cat(up(msegs, n), &u[n..])
            }
            Some(f) if self.k.modules.contains_key(&format!("{module}::{f}")) => cat(msegs, u),
            _ => u.to_vec(),
        }
    }
}

fn split(p: &str) -> Segs {
    p.split("::").map(String::from).collect()
}

fn cat(mut a: Segs, b: &[String]) -> Segs {
    a.extend_from_slice(b);
    a
}

fn up(mut a: Segs, n: usize) -> Segs {
    for _ in 0..n {
        if a.len() > 1 {
            a.pop();
        }
    }
    a
}

fn norm_std(p: String) -> String {
    match p.strip_prefix("core::").or_else(|| p.strip_prefix("alloc::")) {
        Some(r) => format!("std::{r}"),
        None => p,
    }
}

fn match_rule(rules: &[(String, String)], path: &str) -> Option<String> {
    rules
        .iter()
        .filter(|(prefix, _)| path == prefix || path.starts_with(&format!("{prefix}::")))
        .max_by_key(|(prefix, _)| prefix.len())
        .filter(|(_, e)| !e.is_empty())
        .map(|(_, e)| e.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_rule_wins_per_segment() {
        let rules: Vec<(String, String)> = RULES.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        assert_eq!(match_rule(&rules, "std::fs::read_to_string").as_deref(), Some("fs.read"));
        assert_eq!(match_rule(&rules, "std::fs::OpenOptions::new").as_deref(), Some("fs.write"));
        assert_eq!(match_rule(&rules, "std::fs::set_permissions").as_deref(), Some("fs"));
        assert_eq!(match_rule(&rules, "std::fsx::read"), None);
        assert_eq!(match_rule(&rules, "std::env::args").as_deref(), Some("env"));
        assert_eq!(match_rule(&rules, "std::process::Command::new").as_deref(), Some("process"));
        let mut exact = rules.clone();
        exact.extend(EXACT_RULES.iter().map(|(a, b)| (a.to_string(), b.to_string())));
        assert_eq!(match_rule(&exact, "std::process::Command::new"), None);
        assert_eq!(match_rule(&exact, "std::process::ExitStatus::code"), None);
        assert_eq!(match_rule(&exact, "std::process::Command::status").as_deref(), Some("process"));
    }
}
