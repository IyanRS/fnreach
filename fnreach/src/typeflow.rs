//! `fnreach type NAME`: where values of one of the crate's types come from and where they go.
//! Which functions make one, which take one (to read it, to change it, or to keep it), which
//! structs hold one, and which of its methods the rest of the crate calls, by part.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::*;
use crate::overview::part;

/// How a parameter takes a value of the type.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Take {
    Mut,
    Ref,
    Value,
}

/// The words of a piece of a signature: `& mut Workspace < 'a >` -> `Workspace`, `a`.
fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty())
}

/// Splits a token-string signature into its parameters and its return type:
/// `fn f < 'a > (x : & A , y : B) -> C where ..` -> (["x : & A", "y : B"], "C").
fn split_sig(sig: &str) -> (Vec<String>, String) {
    let Some(fn_at) = sig.find("fn ") else { return (Vec::new(), String::new()) };
    let b = sig.as_bytes();
    let mut i = fn_at;
    // The parameter list: the first `(` outside generics.
    let mut angle = 0i32;
    while i < b.len() {
        match b[i] {
            b'<' => angle += 1,
            b'>' if i > 0 && b[i - 1] != b'-' => angle -= 1,
            b'(' if angle <= 0 => break,
            _ => {}
        }
        i += 1;
    }
    let mut params = Vec::new();
    let mut depth = 0i32;
    let mut start = i + 1;
    let mut end = b.len();
    for j in i..b.len() {
        match b[j] {
            b'(' | b'[' | b'{' => depth += 1,
            b'<' => depth += 1,
            b'>' if j > 0 && b[j - 1] != b'-' => depth -= 1,
            b')' | b']' | b'}' => {
                depth -= 1;
                if depth == 0 {
                    end = j;
                    break;
                }
            }
            b',' if depth == 1 => {
                params.push(sig[start..j].trim().to_string());
                start = j + 1;
            }
            _ => {}
        }
    }
    if end > start && start <= sig.len() {
        let last = sig[start..end].trim();
        if !last.is_empty() {
            params.push(last.to_string());
        }
    }
    let rest = if end < sig.len() { &sig[end + 1..] } else { "" };
    let ret = rest.trim_start().strip_prefix("->").map(|r| r.split(" where ").next().unwrap_or("").trim().to_string()).unwrap_or_default();
    (params, ret)
}

/// How a parameter's type takes the named type: `& mut T` changes it, `& T` reads it, anything
/// else (`T`, `Vec < T >`, `Option < & T >`) is a value that holds or refers to one.
fn take_of(ty: &str) -> Take {
    let t = ty.trim_start();
    if let Some(r) = t.strip_prefix('&') {
        let r = r.trim_start();
        let r = if r.starts_with('\'') { r.split_once(' ').map(|x| x.1).unwrap_or("") } else { r };
        if r.trim_start().starts_with("mut ") { Take::Mut } else { Take::Ref }
    } else {
        Take::Value
    }
}

pub fn type_flow(k: &Crate, query: &str) -> Result<String, String> {
    // The type: by name, or by `module::Name` when several modules declare one.
    let (want_mod, name) = match query.rsplit_once("::") {
        Some((m, n)) => (Some(m.strip_prefix("crate::").unwrap_or(m)), n),
        None => (None, query),
    };
    let mut found: Vec<(&str, &TypeItem)> = Vec::new();
    for (mp, m) in &k.modules {
        for t in &m.types {
            let short = mp.strip_prefix("crate::").unwrap_or(mp);
            if t.name == name && want_mod.is_none_or(|w| short == w || short.ends_with(&format!("::{w}")) || (w == "crate" && mp == "crate")) {
                found.push((mp.as_str(), t));
            }
        }
    }
    let (module, item) = match found.len() {
        0 => return Err(format!("no struct, enum or trait named `{query}` in this crate")),
        1 => found[0],
        _ => {
            let list: Vec<String> = found.iter().map(|(m, t)| format!("  {} {}::{}", t.kind, m.strip_prefix("crate::").unwrap_or(m), t.name)).collect();
            return Err(format!("`{query}` names several types; give the module too:\n{}", list.join("\n")));
        }
    };
    let ambiguous_name = k.modules.values().flat_map(|m| m.types.iter()).filter(|t| t.name == name).count() > 1;
    let short = |id: &str| id.strip_prefix("crate::").unwrap_or(id).to_string();
    let at = |f: &Func| format!("{}:{}", k.rel(&f.file), f.line);
    let own = |f: &Func| f.self_ty.as_deref().map(|t| t.split('<').next().unwrap_or("").trim()) == Some(name) && f.module == module;

    // Who makes one, who takes one.
    let mut makes: BTreeMap<String, Vec<&Func>> = BTreeMap::new();
    let mut lends: BTreeMap<String, Vec<&Func>> = BTreeMap::new();
    let mut takes: BTreeMap<String, BTreeMap<Take, Vec<&Func>>> = BTreeMap::new();
    for f in k.fns.values().filter(|f| f.owner.is_none()) {
        let (params, ret) = split_sig(&f.sig_norm);
        let is_own = own(f);
        let mentions = |s: &str| words(s).any(|w| w == name || (is_own && w == "Self"));
        if !ret.is_empty() && mentions(&ret) {
            let into = if ret.trim_start().starts_with('&') { &mut lends } else { &mut makes };
            into.entry(part(&f.module)).or_default().push(f);
        }
        if is_own {
            continue;
        }
        let mut how: Option<Take> = None;
        for p in &params {
            let Some((_, ty)) = p.split_once(" : ") else { continue };
            if words(ty).any(|w| w == name) {
                let t = take_of(ty);
                how = Some(how.map_or(t, |h| h.min(t)));
            }
        }
        if let Some(t) = how {
            takes.entry(part(&f.module)).or_default().entry(t).or_default().push(f);
        }
    }

    // Structs that hold one.
    let mut held: Vec<String> = Vec::new();
    for (mp, m) in &k.modules {
        for ((s, field), ty) in &m.fields {
            let mut names = Vec::new();
            dty_names(ty, &mut names);
            if names.iter().any(|n| n == name) && s != name {
                held.push(format!("{}::{s}.{field}", short(mp)));
            }
        }
    }

    // Its methods, by how many functions elsewhere call them.
    let methods: Vec<&Func> = k.fns.values().filter(|f| own(f)).collect();
    let ids: BTreeSet<&str> = methods.iter().map(|f| f.id.as_str()).collect();
    let mut used: BTreeMap<&str, (BTreeSet<&str>, BTreeSet<String>)> = BTreeMap::new();
    for f in k.fns.values() {
        if f.module == module && own(f) {
            continue;
        }
        for (t, _, h) in &f.calls {
            if matches!(h, Hop::Drop) || !ids.contains(t.as_str()) {
                continue;
            }
            let caller = f.owner.as_deref().unwrap_or(&f.id);
            let e = used.entry(t.as_str()).or_default();
            e.0.insert(caller);
            e.1.insert(part(&k.fns.get(caller).map(|c| c.module.as_str()).unwrap_or(&f.module)));
        }
    }

    let mut out = String::new();
    let file = methods.first().map(|f| format!(", methods in {}", k.rel(&f.file))).unwrap_or_default();
    out.push_str(&format!("{} {}  ({}{}), {} methods\n", item.kind, name, short(module), file, methods.len()));
    if ambiguous_name {
        out.push_str("  (other modules declare a type of this name too: signatures are matched by name, so some lines below may be theirs)\n");
    }
    let list = |fs: &[&Func], max: usize| -> String {
        let mut v: Vec<String> = fs.iter().take(max).map(|f| format!("{} ({})", tail(&f.id), at(f))).collect();
        if fs.len() > max {
            v.push(format!("+{} more", fs.len() - max));
        }
        v.join(", ")
    };

    out.push_str(&format!("\nMADE BY (functions that return one, or a value holding one): {}\n", makes.values().map(Vec::len).sum::<usize>()));
    for (p, fs) in by_part(&makes) {
        out.push_str(&format!("  {p} {}: {}\n", fs.len(), list(&fs, 4)));
    }
    if !lends.is_empty() {
        out.push_str(&format!("\nLENT BY (functions that return a reference to one): {}\n", lends.values().map(Vec::len).sum::<usize>()));
        for (p, fs) in by_part(&lends) {
            out.push_str(&format!("  {p} {}: {}\n", fs.len(), list(&fs, 4)));
        }
    }

    let total: usize = takes.values().flat_map(|m| m.values()).map(Vec::len).sum();
    out.push_str(&format!("\nTAKEN BY (functions with a parameter of the type, its own methods left out): {total}\n"));
    out.push_str("  part  functions: `&mut` (may change it), `&` (reads it), by value or inside another type\n");
    let mut parts: Vec<(&String, usize)> = takes.iter().map(|(p, m)| (p, m.values().map(Vec::len).sum())).collect();
    parts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    for (p, n) in &parts {
        let m = &takes[*p];
        let c = |t: Take| m.get(&t).map_or(0, Vec::len);
        out.push_str(&format!("  {} {n}: &mut {}, & {}, value {}\n", short(p), c(Take::Mut), c(Take::Ref), c(Take::Value)));
        if let Some(fs) = m.get(&Take::Mut) {
            out.push_str(&format!("      &mut: {}\n", list(fs, 3)));
        }
    }

    if !held.is_empty() {
        let n = held.len();
        let more = n.saturating_sub(12);
        held.truncate(12);
        out.push_str(&format!("\nHELD IN (struct fields of the type, or of a type holding it): {n}\n  {}{}\n", held.join(", "), if more > 0 { format!(", +{more} more") } else { String::new() }));
    }

    let mut ranked: Vec<(&str, usize, usize)> = used.iter().map(|(t, (c, p))| (*t, c.len(), p.len())).collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let unused = methods.len() - ranked.len();
    out.push_str(&format!("\nMETHODS CALLED FROM ELSEWHERE (callers, parts; effects; {} called only inside {} or not at all)\n", unused, short(module)));
    for (t, c, p) in ranked.iter().take(25) {
        let f = &k.fns[*t];
        let mut parts: Vec<&String> = used[t].1.iter().collect();
        parts.sort();
        let fx: Vec<String> = f.effects.keys().filter(|e| !["panic", "unsafe"].contains(&e.as_str())).map(|e| if f.unsure.contains(e) { format!("{e}?") } else { e.clone() }).collect();
        out.push_str(&format!(
            "  {} ({})  {c} caller{} in {p} part{}: {}; {}\n",
            f.name,
            at(f),
            if *c == 1 { "" } else { "s" },
            if *p == 1 { "" } else { "s" },
            parts.iter().map(|p| short(p)).collect::<Vec<_>>().join(" "),
            if fx.is_empty() { "-".into() } else { fx.join(" ") }
        ));
    }
    if ranked.len() > 25 {
        out.push_str(&format!("  +{} more methods\n", ranked.len() - 25));
    }
    out.push_str("\n(`callers TYPE::method` for the call sites of one method, `show FN` for a function)\n");
    Ok(out)
}

/// `crate::compiler::build_runner::BuildRunner::new` -> `BuildRunner::new`, `crate::ops::compile` -> `ops::compile`.
fn tail(id: &str) -> String {
    let segs: Vec<&str> = id.split("::").filter(|s| *s != "crate").collect();
    segs[segs.len().saturating_sub(2)..].join("::")
}

fn by_part<'a>(m: &BTreeMap<String, Vec<&'a Func>>) -> Vec<(String, Vec<&'a Func>)> {
    let mut v: Vec<(String, Vec<&Func>)> = m.iter().map(|(p, fs)| (p.strip_prefix("crate::").unwrap_or(p).to_string(), fs.clone())).collect();
    v.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    v
}

fn dty_names(d: &DTy, out: &mut Vec<String>) {
    match d {
        DTy::Path { segs, args } => {
            if let Some(l) = segs.last() {
                out.push(l.clone());
            }
            for a in args.iter().flatten() {
                dty_names(a, out);
            }
        }
        DTy::Dyn { segs, item } => {
            if let Some(l) = segs.last() {
                out.push(l.clone());
            }
            if let Some(i) = item {
                dty_names(i, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    #[test]
    fn type_flow_names_makers_takers_holders_and_method_users() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-typeflow-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub mod conf {
    pub struct Conf { pub path: String }
    impl Conf {
        pub fn load() -> Self { Conf { path: std::fs::read_to_string("c").unwrap_or_default() } }
        pub fn path(&self) -> &str { &self.path }
        pub fn set(&mut self, p: String) { self.path = p; }
    }
}
pub mod app {
    use crate::conf::Conf;
    pub struct App { pub conf: Conf, pub all: Vec<Conf> }
    pub fn read(c: &Conf) -> usize { c.path().len() }
    pub fn change(c: &mut Conf) { c.set(String::new()); }
    pub fn keep(c: Conf) -> App { App { conf: c, all: Vec::new() } }
    pub fn first(a: &App) -> &Conf { &a.conf }
}
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        crate::analyze::analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let o = super::type_flow(&k, "Conf").unwrap();
        assert!(o.contains("MADE BY") && o.contains("Conf::load (src/lib.rs:5)"), "{o}");
        assert!(o.contains("LENT BY") && o.contains("app::first"), "{o}");
        assert!(o.contains("app 3: &mut 1, & 1, value 1"), "{o}");
        assert!(o.contains("&mut: app::change"), "{o}");
        assert!(o.contains("app::App.all") && o.contains("app::App.conf"), "{o}");
        assert!(o.contains("Conf::path (src/lib.rs:6)  1 caller in 1 part: app"), "{o}");
        assert!(super::type_flow(&k, "Nope").is_err());
    }
}
