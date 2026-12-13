//! `fnreach overview`: the design of a crate on one screen, for a reader (or an agent) that
//! has not seen it: its parts and how they depend on each other, where it starts and where it
//! dispatches, the types everything passes around, and the helpers everything calls.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::model::*;

/// `crate::ops::registry` -> `crate::ops`: the part of the crate a module belongs to.
pub(crate) fn part(module: &str) -> String {
    module.split("::").take(2).collect::<Vec<_>>().join("::")
}

fn short(id: &str) -> &str {
    id.strip_prefix("crate::").unwrap_or(id)
}

/// The first sentence of a doc comment, at most `max` characters.
fn first_sentence(doc: &str, max: usize) -> String {
    // A heading stands alone; a first line that ends a sentence stands alone.
    let mut lines = doc.lines().map(str::trim).skip_while(|l| l.is_empty());
    let first = lines.next().unwrap_or("");
    let d = if let Some(h) = first.strip_prefix('#') {
        h.trim_start_matches('#').trim().to_string()
    } else {
        let mut d = first.to_string();
        for l in lines {
            if l.is_empty() || d.ends_with('.') || !l.starts_with(|c: char| c.is_lowercase() || c == '`') {
                break;
            }
            d = format!("{d} {l}");
        }
        d
    };
    let d = d.trim();
    let end = d.find(". ").map(|i| i + 1).unwrap_or(d.len());
    let s = &d[..end];
    if s.chars().count() > max {
        format!("{}...", s.chars().take(max).collect::<String>().trim_end())
    } else {
        s.to_string()
    }
}

fn lines_text(n: usize) -> String {
    if n >= 10_000 {
        format!("{}k", n / 1000)
    } else if n >= 1000 {
        format!("{:.1}k", n as f64 / 1000.0)
    } else {
        n.to_string()
    }
}

/// The effects of a set of functions, certain ones first: `fs.write net process?`.
fn effects_text<'a>(fns: impl Iterator<Item = &'a Func>) -> String {
    let mut sure: BTreeSet<&str> = BTreeSet::new();
    let mut maybe: BTreeSet<&str> = BTreeSet::new();
    for f in fns {
        for e in f.effects.keys() {
            match e.strip_suffix('?') {
                Some(b) => maybe.insert(b),
                None => sure.insert(e.as_str()),
            };
        }
    }
    let mut out: Vec<String> = sure.iter().map(|e| e.to_string()).collect();
    out.extend(maybe.iter().filter(|e| !sure.contains(*e)).map(|e| format!("{e}?")));
    if out.is_empty() { "none".into() } else { out.join(" ") }
}

/// The I/O a function does in its own code or by a call into another crate (not through the
/// crate's own functions it calls). Panics and `unsafe` are not I/O.
fn io_of(f: &Func) -> BTreeSet<&str> {
    let mut s: BTreeSet<&str> = f.direct.iter().map(|(e, _, _)| e.as_str()).collect();
    s.extend(f.ext_sites.iter().filter(|x| !x.3).map(|x| x.0.as_str()));
    s.into_iter().map(|e| e.trim_end_matches('?')).filter(|e| !["panic", "unsafe"].contains(e)).collect()
}

/// The I/O a set of functions does itself, by number of functions: `fs.read 3, stdout 1`.
fn direct_text<'a>(fns: impl Iterator<Item = &'a Func>) -> String {
    let mut n: BTreeMap<&str, usize> = BTreeMap::new();
    for f in fns {
        for e in io_of(f) {
            *n.entry(e).or_default() += 1;
        }
    }
    if n.is_empty() { "-".into() } else { n.into_iter().map(|(e, c)| format!("{e} {c}")).collect::<Vec<_>>().join(", ") }
}

/// The type a method belongs to, by its name alone: `Workspace` for `Workspace<'gctx>`.
fn type_name(t: &str) -> &str {
    let t = t.trim_start_matches('&').trim_start_matches("mut ").trim();
    let t = t.split('<').next().unwrap_or(t);
    t.rsplit("::").next().unwrap_or(t).trim()
}

pub fn overview(k: &Crate) -> String {
    let mut out = String::new();
    let span = |f: &Func| f.end_line.saturating_sub(f.line) + 1;
    let own: Vec<&Func> = k.fns.values().filter(|f| f.owner.is_none()).collect();
    let total: usize = own.iter().map(|f| span(f)).sum();

    // ---- the parts of the crate, and the calls between them
    let mut parts: BTreeMap<String, Vec<&Func>> = BTreeMap::new();
    for f in &own {
        parts.entry(part(&f.module)).or_default().push(f);
    }
    let mut calls_between: HashMap<(String, String), usize> = HashMap::new();
    for f in k.fns.values() {
        let from = part(&f.module);
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        for (t, _, _) in &f.calls {
            let Some(g) = k.fns.get(t) else { continue };
            if seen.insert(t) {
                let to = part(&g.module);
                if to != from {
                    *calls_between.entry((from.clone(), to)).or_default() += 1;
                }
            }
        }
    }
    out.push_str(&format!(
        "{} modules, {} functions, {} lines in functions (test code left out)\n",
        k.modules.len(),
        own.len(),
        lines_text(total)
    ));

    // ---- where it starts
    let mains: Vec<&&Func> = own.iter().filter(|f| f.name == "main" && !f.is_method).collect();
    if !mains.is_empty() {
        let m: Vec<String> = mains.iter().map(|f| format!("{} ({}:{})", short(&f.id), k.rel(&f.file), f.line)).collect();
        out.push_str(&format!("entry points: {}\n", m.join(", ")));
    }

    out.push_str("\nPARTS (largest first: lines and functions; doc; the parts it calls into and is called from, by number of functions; I/O it does itself or through another crate, by number of functions)\n");
    let mut order: Vec<(&String, &Vec<&Func>)> = parts.iter().collect();
    order.sort_by_key(|(_, fs)| std::cmp::Reverse(fs.iter().map(|f| span(f)).sum::<usize>()));
    let shown = order.len().min(18);
    for (p, fs) in &order[..shown] {
        let lines: usize = fs.iter().map(|f| span(f)).sum();
        let doc = k.modules.get(*p).map(|m| first_sentence(&m.doc, 110)).unwrap_or_default();
        out.push_str(&format!("{}  ({} lines, {} fns){}\n", short(p), lines_text(lines), fs.len(), if doc.is_empty() { String::new() } else { format!("  {doc}") }));
        let mine = direct_text(fs.iter().copied());
        let dir = |out_dir: bool| -> String {
            let mut v: Vec<(&str, usize)> = calls_between
                .iter()
                .filter(|((a, b), _)| if out_dir { a == *p } else { b == *p })
                .map(|((a, b), n)| (short(if out_dir { b } else { a }), *n))
                .collect();
            v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            let more = v.len().saturating_sub(5);
            let mut s: Vec<String> = v.iter().take(5).map(|(m, n)| format!("{m} {n}")).collect();
            if more > 0 {
                s.push(format!("+{more}"));
            }
            if s.is_empty() { "-".into() } else { s.join(", ") }
        };
        out.push_str(&format!("    into: {} | from: {} | does: {mine}\n", dir(true), dir(false)));
        // Its largest modules, when it has several.
        let mut subs: BTreeMap<&str, usize> = BTreeMap::new();
        for f in fs.iter() {
            if f.module != **p {
                let rest = f.module[p.len() + 2..].split("::").next().unwrap_or("");
                *subs.entry(rest).or_default() += span(f);
            }
        }
        if subs.len() > 1 {
            let mut v: Vec<(&str, usize)> = subs.into_iter().collect();
            v.sort_by(|a, b| b.1.cmp(&a.1));
            let more = v.len().saturating_sub(6);
            let mut s: Vec<String> = v.iter().take(6).map(|(m, n)| format!("{m} {}", lines_text(*n))).collect();
            if more > 0 {
                s.push(format!("+{more}"));
            }
            out.push_str(&format!("    modules: {}\n", s.join(", ")));
        }
    }
    if order.len() > shown {
        let rest: Vec<&str> = order[shown..].iter().map(|(p, _)| short(p)).collect();
        out.push_str(&format!("and {} small parts: {}\n", rest.len(), rest.join(", ")));
    }

    // ---- where I/O happens
    let mut places: BTreeMap<&str, (usize, BTreeMap<String, usize>)> = BTreeMap::new();
    for f in &own {
        for e in io_of(f) {
            let p = places.entry(e).or_default();
            p.0 += 1;
            *p.1.entry(short(&f.module).to_string()).or_default() += 1;
        }
    }
    if !places.is_empty() {
        out.push_str("\nWHERE I/O HAPPENS (functions that do it in their own code or by a call into another crate, by module; `show NODE --effect E` for chains)\n");
        for (e, (n, by)) in &places {
            let mut v: Vec<(&String, &usize)> = by.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            let more = v.len().saturating_sub(5);
            let mut s: Vec<String> = v.iter().take(5).map(|(m, c)| format!("{m} {c}")).collect();
            if more > 0 {
                s.push(format!("+{more} modules"));
            }
            out.push_str(&format!("  {e:<9} {n:>3}: {}\n", s.join(", ")));
        }
    }

    // ---- where it dispatches: a `match` whose arms call many different functions
    let mut disp: Vec<(usize, String)> = vec![];
    for f in k.fns.values() {
        let mut arms: BTreeMap<String, BTreeMap<String, BTreeSet<&str>>> = BTreeMap::new();
        for (t, line, _) in &f.calls {
            for (_, c) in f.conds.range((*line, 0)..(*line + 1, 0)) {
                let last = c.rsplit("` and `").next().unwrap_or(c);
                if let Some((m, arm)) = last.split_once(": ") {
                    if m.starts_with("match ") {
                        arms.entry(m.to_string()).or_default().entry(arm.to_string()).or_default().insert(t);
                    }
                }
            }
        }
        for (m, by_arm) in arms {
            let targets: BTreeSet<&str> = by_arm.values().flatten().copied().collect();
            if by_arm.len() >= 6 && targets.len() >= 5 {
                let ex: Vec<&str> = targets.iter().take(3).map(|t| short(t)).collect();
                disp.push((
                    by_arm.len(),
                    format!(
                        "{} ({}:{}): `{m}`, {} arms calling {} functions, e.g. {}",
                        short(&f.id),
                        k.rel(&f.file),
                        f.line,
                        by_arm.len(),
                        targets.len(),
                        ex.join(", ")
                    ),
                ));
            }
        }
    }
    if !disp.is_empty() {
        disp.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        out.push_str("\nDISPATCH (the `match`es that choose among the most functions)\n");
        for (_, d) in disp.iter().take(6) {
            out.push_str(&format!("  {d}\n"));
        }
    }

    // ---- the types everything passes around
    let mut types: BTreeMap<&str, (&str, &str, bool)> = BTreeMap::new();
    let mut declared: HashMap<&str, usize> = HashMap::new();
    for (mp, m) in &k.modules {
        for t in &m.types {
            if ["struct", "enum", "trait"].contains(&t.kind.as_str()) {
                types.entry(t.name.as_str()).or_insert((t.kind.as_str(), mp.as_str(), t.is_pub));
                *declared.entry(t.name.as_str()).or_default() += 1;
            }
        }
    }
    // A name some module imports from another crate (`anyhow::Error`) is not told apart in a
    // signature from the crate's own type of that name: left out.
    let foreign: BTreeSet<&str> = k
        .modules
        .values()
        .flat_map(|m| m.uses.iter())
        .filter(|(_, segs)| segs.first().is_some_and(|h| !["crate", "self", "super"].contains(&h.as_str())))
        .map(|(n, _)| n.as_str())
        .filter(|n| types.contains_key(n))
        .collect();
    let mut methods: HashMap<&str, usize> = HashMap::new();
    for f in &own {
        if let Some(t) = &f.self_ty {
            *methods.entry(type_name(t)).or_default() += 1;
        }
    }
    let mut mention: HashMap<&str, (usize, BTreeSet<String>)> = HashMap::new();
    for f in &own {
        let words: BTreeSet<&str> = f.sig_norm.split(|c: char| !(c.is_alphanumeric() || c == '_')).filter(|w| !w.is_empty()).collect();
        for w in words {
            if types.contains_key(w) && declared[w] == 1 && !foreign.contains(w) {
                let e = mention.entry(w).or_default();
                e.0 += 1;
                e.1.insert(part(&f.module));
            }
        }
    }
    let mut ranked: Vec<(&str, usize, usize, usize)> = mention
        .iter()
        .map(|(t, (n, ps))| (*t, *n, ps.len(), methods.get(t).copied().unwrap_or(0)))
        .filter(|(_, n, ps, _)| *n >= 3 && *ps >= 2)
        .collect();
    ranked.sort_by(|a, b| (b.2 * b.1).cmp(&(a.2 * a.1)).then(a.0.cmp(b.0)));
    if !ranked.is_empty() {
        out.push_str("\nCENTRAL TYPES (in the most signatures across parts: signatures, parts, own methods)\n");
        for (t, n, ps, ms) in ranked.iter().take(12) {
            let (kind, m, _) = types[t];
            out.push_str(&format!("  {kind} {t}  ({})  in {n} signatures in {ps} parts, {ms} methods\n", short(m)));
        }
    }

    // ---- the helpers everything calls
    let mut callers: HashMap<&str, (BTreeSet<&str>, BTreeSet<String>)> = HashMap::new();
    for f in k.fns.values() {
        for (t, _, h) in &f.calls {
            if matches!(h, Hop::Call) && k.fns.contains_key(t) {
                let e = callers.entry(t.as_str()).or_default();
                e.0.insert(f.id.as_str());
                e.1.insert(part(&f.module));
            }
        }
    }
    // Accessors (a few lines) say little about the design: left out.
    let mut hubs: Vec<(&str, usize, usize)> = callers
        .iter()
        .map(|(t, (c, p))| (*t, c.len(), p.len()))
        .filter(|(t, c, p)| *p >= 3 && *c >= 6 && span(&k.fns[*t]) >= 6)
        .collect();
    hubs.sort_by(|a, b| (b.2, b.1).cmp(&(a.2, a.1)).then(a.0.cmp(b.0)));
    if !hubs.is_empty() {
        out.push_str("\nSHARED FUNCTIONS (called from the most parts, accessors left out: callers, parts; effects)\n");
        for (t, c, p) in hubs.iter().take(12) {
            let f = &k.fns[*t];
            let doc = first_sentence(&f.doc, 70);
            out.push_str(&format!(
                "  {} ({}:{})  {c} callers in {p} parts; {}{}\n",
                short(t),
                k.rel(&f.file),
                f.line,
                effects_text(std::iter::once(f)),
                if doc.is_empty() { String::new() } else { format!("  {doc}") }
            ));
        }
    }
    out.push_str("\n(`show NODE` for a function, `tree --from MOD` for a module, `callers`/`path` for how parts connect)\n");
    out
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    #[test]
    fn overview_names_parts_dispatch_types_and_io() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-overview-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src/store")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/main.rs"),
            r#"
mod cmd;
mod store;
/// The settings every command gets.
pub struct Config { pub path: String }
fn main() {
    let c = Config { path: String::new() };
    let name = std::env::args().nth(1).unwrap_or_default();
    cmd::run(&c, &name);
}
"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("src/cmd.rs"),
            r#"
//! The commands.
use crate::Config;
pub fn run(c: &Config, name: &str) {
    match name {
        "a" => a(c),
        "b" => b(c),
        "c" => d(c),
        "e" => e(c),
        "f" => f(c),
        _ => crate::store::save(c),
    }
}
fn a(c: &Config) { crate::store::load(c); }
fn b(c: &Config) { crate::store::load(c); }
fn d(c: &Config) { println!("{}", c.path); }
fn e(_: &Config) {}
fn f(_: &Config) {}
"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("src/store/mod.rs"),
            r#"
//! Where things are kept.
use crate::Config;
pub fn load(c: &Config) -> String { std::fs::read_to_string(&c.path).unwrap_or_default() }
pub fn save(c: &Config) { std::fs::write(&c.path, "").ok(); }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        crate::analyze::analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let o = super::overview(&k);
        assert!(o.contains("entry points: main (src/main.rs:6)"), "{o}");
        // The parts, with their docs and the calls between them.
        assert!(o.contains("cmd  (") && o.contains("The commands."), "{o}");
        assert!(o.contains("into: store 3"), "{o}");
        // Where I/O happens, by module.
        assert!(o.contains("fs.read     1: store 1"), "{o}");
        assert!(o.contains("stdout      1: cmd 1"), "{o}");
        // The `match` that dispatches.
        assert!(o.contains("cmd::run (src/cmd.rs:4): `match name`, 6 arms calling 6 functions"), "{o}");
        // A type in signatures of two parts.
        assert!(o.contains("struct Config"), "{o}");
    }
}
