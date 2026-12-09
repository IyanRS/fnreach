//! Text views meant to be read by an LLM (or a person): the zoomable tree and
//! a detailed view of one node. Plus a JSON dump for tools.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use crate::check::{fmt_set, witness, witness_hops, witness_steps, Issue, Severity};
use crate::model::*;
use crate::spec::{parse_iface, IfaceItem, Spec};

pub struct TreeOpts {
    pub from: String,
    pub depth: usize,
    pub all: bool,
}

type ByNode<'a> = BTreeMap<&'a str, Vec<&'a Issue>>;

fn by_node(issues: &[Issue]) -> ByNode<'_> {
    let mut m: ByNode = BTreeMap::new();
    for i in issues {
        m.entry(i.node.as_str()).or_default().push(i);
    }
    m
}

fn markers(own: Option<&Vec<&Issue>>) -> String {
    let Some(own) = own else { return String::new() };
    let mut s = String::new();
    for (sev, label) in [(Severity::Error, "ERR"), (Severity::Warning, "WARN")] {
        let mut kinds: Vec<&str> = own.iter().filter(|i| i.severity == sev).map(|i| i.kind).collect();
        kinds.dedup();
        if !kinds.is_empty() {
            s.push_str(&format!(" [{label} {}]", kinds.join(",")));
        }
    }
    if own.iter().any(|i| i.kind == "todo") {
        s.push_str(" [TODO]");
    }
    s
}

fn below(k: &Crate, issues: &[Issue], id: &str) -> String {
    let sub = issues.iter().filter(|i| i.node != id && k.is_descendant(&i.node, id));
    let (mut e, mut w, mut t) = (0, 0, 0);
    for i in sub {
        match i.severity {
            Severity::Error => e += 1,
            Severity::Warning => w += 1,
            Severity::Info => t += 1,
        }
    }
    let parts: Vec<String> = [(e, "err"), (w, "warn"), (t, "todo")]
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, l)| format!("{n} {l}"))
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!(" (below: {})", parts.join(", "))
    }
}

/// `{fs, fs.write?}`: a `?` marks an effect that is only possible (see `UNSURE_NOTE`).
fn effects_str(m: &EffectMap, unsure: &BTreeSet<String>) -> String {
    fmt_set(&m.keys().map(|e| if unsure.contains(e) { format!("{e}?") } else { e.clone() }).collect::<Vec<_>>())
}

const UNSURE_SHORT: &str = "? = possible, not certain: the path goes through a dynamic call or a drop; read the code on it to decide";

/// How much `show` prints. The default is compact: one line per effect (its first hop
/// and where it happens) and at most `LIST_CAP` callers and callees.
#[derive(Default)]
pub struct ShowOpts {
    /// every witness chain whole, every caller and callee
    pub full: bool,
    /// only this effect's witness chain, one hop per line
    pub effect: Option<String>,
}

const LIST_CAP: usize = 8;

const UNSURE_NOTE: &str = "? = possible, not certain: every witness goes through a call that can run one of several functions (trait objects, generics) and not all of them do it, or through a Drop impl of a value that may be dropped. Read the code on the witness path to decide.";

pub fn tree(k: &Crate, spec: &Spec, issues: &[Issue], o: &TreeOpts) -> Result<String, String> {
    if !k.modules.contains_key(&o.from) {
        return Err(format!("no module `{}`", o.from));
    }
    let bn = by_node(issues);
    let mut out = String::new();
    module(k, spec, issues, &bn, &o.from, 0, o, &mut out);
    if out.contains("?,") || out.contains("?}") {
        out.push_str(&format!("\n{UNSURE_NOTE}\n"));
    }
    Ok(out)
}

#[allow(clippy::too_many_arguments)]
fn module(k: &Crate, spec: &Spec, issues: &[Issue], bn: &ByNode, id: &str, d: usize, o: &TreeOpts, out: &mut String) {
    let m = &k.modules[id];
    let pad = "  ".repeat(d);
    let label = if id == "crate" { "crate".to_string() } else { format!("mod {}", last_seg(id)) };
    let errors = if m.errors.is_empty() { String::new() } else { format!(" errors={}", fmt_set(&m.errors.iter().collect::<Vec<_>>())) };
    out.push_str(&format!(
        "{pad}{label}  effects={}{errors}{}{}\n",
        effects_str(&m.effects, &m.unsure),
        markers(bn.get(id)),
        below(k, issues, id)
    ));
    let ns = spec.nodes.get(id);
    let intent = ns.and_then(|s| s.intent.clone()).unwrap_or_else(|| m.doc.clone());
    if !intent.is_empty() {
        out.push_str(&format!("{pad}  // {intent}\n"));
    }
    if let Some(allowed) = ns.and_then(|s| s.effects.as_ref()) {
        out.push_str(&format!("{pad}  // contract: effects <= {}\n", fmt_set(allowed)));
    }
    if d >= o.depth {
        let n = m.fns.len() + m.types.len() + m.children.len();
        if n > 0 {
            out.push_str(&format!("{pad}  ... {n} items (zoom in with --from {id})\n"));
        }
        return;
    }
    let pad2 = "  ".repeat(d + 1);
    for t in m.types.iter().filter(|t| t.is_pub || o.all) {
        let vis = if t.is_pub { "pub " } else { "" };
        out.push_str(&format!("{pad2}{vis}{} {}\n", t.kind, t.name));
    }
    let mut hidden = 0;
    for f in m.fns.iter().map(|f| &k.fns[f]) {
        if !(f.is_pub || o.all) {
            hidden += 1;
            continue;
        }
        out.push_str(&format!("{pad2}{}  effects={}{}\n", f.display, effects_str(&f.effects, &f.unsure), markers(bn.get(f.id.as_str()))));
    }
    if hidden > 0 {
        out.push_str(&format!("{pad2}... {hidden} private fn(s) (show with --all)\n"));
    }
    // Planned: declared in the spec, not in the code yet.
    if let Some(ns) = ns {
        for item in ns.interface.iter().filter_map(|s| parse_iface(s).ok()) {
            let present = match &item {
                IfaceItem::Type { name, .. } => m.types.iter().any(|t| &t.name == name),
                IfaceItem::Fn { name, .. } => k.fns.contains_key(&format!("{id}::{name}")),
            };
            if !present {
                out.push_str(&format!("{pad2}(planned) {}\n", item.src()));
            }
        }
    }
    for c in &m.children {
        module(k, spec, issues, bn, c, d + 1, o, out);
    }
    for (p, ns) in spec.nodes.iter().filter(|(p, _)| parent_path(p) == Some(id) && !k.modules.contains_key(*p)) {
        let intent = ns.intent.as_deref().unwrap_or("");
        out.push_str(&format!("{pad2}(planned) mod {}  // {intent}\n", last_seg(p)));
    }
}

pub fn show(k: &Crate, spec: &Spec, issues: &[Issue], id: &str, o: &ShowOpts) -> Result<String, String> {
    let mut out = String::new();
    if let Some(e) = &o.effect {
        return show_effect(k, id, e);
    }
    let own: Vec<&Issue> = issues.iter().filter(|i| i.node == id).collect();
    if let Some(m) = k.modules.get(id) {
        let where_ = if m.inline { format!("inline in {}", k.rel(&m.file)) } else { k.rel(&m.file) };
        out.push_str(&format!("module {id}  ({where_})\n"));
        let ns = spec.nodes.get(id);
        if let Some(i) = ns.and_then(|s| s.intent.as_ref()) {
            out.push_str(&format!("intent:   {i}\n"));
        }
        if !m.doc.is_empty() {
            out.push_str(&format!("doc:      {}\n", m.doc));
        }
        if let Some(e) = ns.and_then(|s| s.effects.as_ref()) {
            out.push_str(&format!("contract: effects <= {}\n", fmt_set(e)));
        }
        effect_lines(k, id, &m.effects, &m.unsure, o.full, &mut out);
        if !m.errors.is_empty() {
            out.push_str(&format!("errors:   {}\n", fmt_set(&m.errors.iter().collect::<Vec<_>>())));
        }
        out.push_str("interface:\n");
        for l in k.facts(id).unwrap().interface {
            out.push_str(&format!("  {l}\n"));
        }
        let private: Vec<&str> = m.fns.iter().map(|f| &k.fns[f]).filter(|f| !f.is_pub).map(|f| f.name.as_str()).collect();
        if !private.is_empty() {
            out.push_str(&format!("private fns: {}\n", private.join(", ")));
        }
        out.push_str(&format!("todo below: {}\n", m.todo));
    } else if let Some(f) = k.fns.get(id) {
        out.push_str(&format!("fn {id}  ({}:{})\n", k.rel(&f.file), f.line));
        out.push_str(&format!("signature: {}\n", f.display));
        if !f.doc.is_empty() {
            out.push_str(&format!("doc:       {}\n", f.doc));
        }
        out.push_str(&format!("body:      {}\n", if f.todo { "todo!()" } else { "implemented" }));
        effect_lines(k, id, &f.effects, &f.unsure, o.full, &mut out);
        if !f.errors.is_empty() {
            out.push_str(&format!("errors:    {}\n", fmt_set(&f.errors.iter().collect::<Vec<_>>())));
        }
        let callees: Vec<&str> = f.callees.keys().map(String::as_str).collect();
        out.push_str(&format!("calls:     {}\n", capped(&callees, o.full)));
        let mut cache = BTreeMap::new();
        let sites = call_sites(k, id, &mut cache);
        if sites.is_empty() {
            out.push_str("called by: - (no caller in this crate)\n");
        } else {
            out.push_str(&format!("called by {} function{}, at (how callers use it):\n", sites.len(), if sites.len() == 1 { "" } else { "s" }));
            let n = if o.full { sites.len() } else { sites.len().min(LIST_CAP) };
            for (g, line, code) in &sites[..n] {
                out.push_str(&format!("  {}:{line}  {}  `{code}`\n", k.rel(&g.file), g.id.trim_start_matches("crate::")));
            }
            if n < sites.len() {
                out.push_str(&format!("  ... {} more\n", sites.len() - n));
            }
        }
        let sibs = siblings(k, f);
        if !sibs.is_empty() {
            let what = if f.self_ty.is_some() { "same type" } else { "same module" };
            out.push_str(&format!("{what}, {} other fn{} (a change often touches these too):\n", sibs.len(), if sibs.len() == 1 { "" } else { "s" }));
            let n = if o.full { sibs.len() } else { sibs.len().min(SIBLING_CAP) };
            // The `n` nearest to `f` (same file first, then by distance in lines), in file order.
            let mut near: Vec<&Func> = sibs.clone();
            near.sort_by_key(|g| (g.file != f.file, g.line.abs_diff(f.line)));
            near.truncate(n);
            near.sort_by(|a, b| (k.rel(&a.file), a.line).cmp(&(k.rel(&b.file), b.line)));
            for g in &near {
                out.push_str(&format!("  {}:{}  {}\n", k.rel(&g.file), g.line, clip(&g.display, 110)));
            }
            if n < sibs.len() {
                out.push_str(&format!("  ... {} more\n", sibs.len() - n));
            }
        }
        if !o.full && (callees.len() > LIST_CAP || sites.len() > LIST_CAP || sibs.len() > SIBLING_CAP) {
            out.push_str("(--full lists them all; `lod callers` shows callers as a tree)\n");
        }
    } else {
        return Err(format!("no node `{id}`"));
    }
    if !own.is_empty() {
        out.push_str("issues:\n");
        for i in own {
            out.push_str(&format!("  {:?} {}: {}\n", i.severity, i.kind, i.msg));
            for d in &i.detail {
                out.push_str(&format!("      {d}\n"));
            }
        }
    }
    Ok(out)
}

fn effect_lines(k: &Crate, id: &str, effects: &EffectMap, unsure: &BTreeSet<String>, full: bool, out: &mut String) {
    if full {
        out.push_str("effects (derived, with witness):\n");
    } else {
        out.push_str("effects (over every call path lod sees; first call .. where it happens; --effect NAME for the whole chain):\n");
    }
    for e in effects.keys() {
        let label = if unsure.contains(e) { format!("{e}?") } else { e.clone() };
        let w = if full { witness(k, id, e) } else { short_witness(&witness_hops(k, id, e)) };
        out.push_str(&format!("  {label:<10} {w}\n"));
    }
    if !unsure.is_empty() {
        out.push_str(&format!("  ({})\n", if full { UNSURE_NOTE } else { UNSURE_SHORT }));
    }
}

/// The first hop (the next node to look at) and the hops from the last located one on
/// (where the effect happens), with a count of what is left out between them.
fn short_witness(hops: &[String]) -> String {
    let Some(last) = hops.iter().rposition(|h| h.contains(" at ")) else { return hops.join(" -> ") };
    if last <= 1 {
        return hops.join(" -> ");
    }
    let skipped = last - 1;
    let mut parts = vec![hops[0].clone(), format!("({skipped} hop{})", if skipped == 1 { "" } else { "s" })];
    parts.extend(hops[last..].iter().cloned());
    parts.join(" -> ")
}

const SIBLING_CAP: usize = 12;
/// Call sites shown per function in `lod in`.
const SITES_IN: usize = 3;

/// Up to `SITES_IN` call sites of `f` that are not in the lines being read (`range` of `file`).
fn outside_sites<'a>(
    k: &'a Crate,
    f: &Func,
    file: &str,
    range: Option<(usize, usize)>,
    cache: &mut BTreeMap<std::path::PathBuf, Vec<String>>,
) -> Vec<(&'a Func, usize, String)> {
    let inside = |g: &Func, l: usize| k.rel(&g.file) == file && range.is_none_or(|(a, b)| a <= l && l <= b);
    let mut v = call_sites(k, &f.id, cache);
    v.retain(|(g, l, _)| !inside(g, *l));
    v.truncate(SITES_IN);
    v
}

/// At most `n` characters of `s`, whitespace collapsed; `...` marks a cut.
fn clip(s: &str, n: usize) -> String {
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > n {
        format!("{}...", t.chars().take(n - 3).collect::<String>())
    } else {
        t
    }
}

/// Line `line` (1-based) of `file`, clipped; files are read once per call of the caller.
fn line_text(cache: &mut BTreeMap<std::path::PathBuf, Vec<String>>, file: &std::path::Path, line: usize) -> String {
    let lines = cache
        .entry(file.to_path_buf())
        .or_insert_with(|| std::fs::read_to_string(file).map(|t| t.lines().map(String::from).collect()).unwrap_or_default());
    lines.get(line.wrapping_sub(1)).map(|l| clip(l, 100)).unwrap_or_default()
}

/// The functions of the crate that call `id`, each with its first call site and that line's
/// code, by file and line.
fn call_sites<'a>(
    k: &'a Crate,
    id: &str,
    cache: &mut BTreeMap<std::path::PathBuf, Vec<String>>,
) -> Vec<(&'a Func, usize, String)> {
    let mut v: Vec<(&Func, usize)> = k.fns.values().filter_map(|g| g.callees.get(id).map(|&l| (g, l))).collect();
    v.sort_by(|a, b| (k.rel(&a.0.file), a.1).cmp(&(k.rel(&b.0.file), b.1)));
    v.into_iter().map(|(g, l)| (g, l, line_text(cache, &g.file, l))).collect()
}

/// The other functions of `f`'s type (methods) or module (free functions): the ones a change to
/// `f` most often has to touch too. By file and line.
fn siblings<'a>(k: &'a Crate, f: &Func) -> Vec<&'a Func> {
    let prefix = |id: &str| id.rsplit_once("::").map(|(p, _)| p.to_string()).unwrap_or_default();
    let mine = prefix(&f.id);
    let mut v: Vec<&Func> = k.fns.values().filter(|g| g.id != f.id && prefix(&g.id) == mine).collect();
    v.sort_by(|a, b| (k.rel(&a.file), a.line).cmp(&(k.rel(&b.file), b.line)));
    v
}

fn capped(items: &[&str], full: bool) -> String {
    if items.is_empty() {
        return "-".into();
    }
    if full || items.len() <= LIST_CAP {
        return items.join(", ");
    }
    format!("{} total: {}, ...", items.len(), items[..LIST_CAP].join(", "))
}

/// The functions defined in `path` (relative to the crate root) whose lines overlap
/// `range`, one line each: effects and how many callers and callees. Meant to go with a read
/// of those lines.
/// `in_file` for every function, or those of one file, as JSON (for tools built on lod).
pub fn in_json(k: &Crate, path: Option<&str>) -> String {
    let want = path.map(|p| p.trim_start_matches("./").replace('\\', "/"));
    let mut callers: BTreeMap<&str, usize> = BTreeMap::new();
    for g in k.fns.values() {
        for c in g.callees.keys() {
            *callers.entry(c.as_str()).or_default() += 1;
        }
    }
    let mut cache = BTreeMap::new();
    let rows: Vec<_> = k
        .fns
        .values()
        .filter(|f| want.as_ref().is_none_or(|w| &k.rel(&f.file) == w))
        .map(|f| {
            // The first few call sites; a tool drops those inside the lines it shows.
            let sites: Vec<_> = call_sites(k, &f.id, &mut cache)
                .into_iter()
                .take(SITES_IN + 3)
                .map(|(g, l, code)| json!({"caller": g.id, "file": k.rel(&g.file), "line": l, "code": code}))
                .collect();
            json!({
                "sites": sites,
                "id": f.id, "file": k.rel(&f.file), "line": f.line, "end_line": f.end_line,
                "sig": f.display, "effects": f.effects.keys().map(|e| if f.unsure.contains(e) { format!("{e}?") } else { e.clone() }).collect::<Vec<_>>(),
                "callers": callers.get(f.id.as_str()).copied().unwrap_or(0), "callees": f.callees.len(),
            })
        })
        .collect();
    serde_json::to_string(&rows).unwrap()
}

pub fn in_file(k: &Crate, path: &str, range: Option<(usize, usize)>) -> Result<String, String> {
    let want = path.trim_start_matches("./").replace('\\', "/");
    let mut fns: Vec<&Func> = k
        .fns
        .values()
        .filter(|f| k.rel(&f.file) == want)
        .filter(|f| range.is_none_or(|(a, b)| f.line <= b && f.end_line >= a))
        .collect();
    if fns.is_empty() {
        let known = k.fns.values().any(|f| k.rel(&f.file) == want);
        return Ok(if known { String::new() } else { format!("(no functions of the crate in {want})\n") });
    }
    fns.sort_by_key(|f| (f.line, f.id.clone()));
    let mut callers: BTreeMap<&str, usize> = BTreeMap::new();
    for g in k.fns.values() {
        for c in g.callees.keys() {
            *callers.entry(c.as_str()).or_default() += 1;
        }
    }
    let mut out = String::new();
    let mut unsure = false;
    let mut cache = BTreeMap::new();
    for f in fns {
        unsure |= !f.unsure.is_empty();
        let n = callers.get(f.id.as_str()).copied().unwrap_or(0);
        out.push_str(&format!(
            "  l.{:<5} {}  effects={}  callers={n} callees={}\n",
            f.line,
            f.id,
            effects_str(&f.effects, &f.unsure),
            f.callees.len()
        ));
        for (g, line, code) in outside_sites(k, f, &want, range, &mut cache) {
            out.push_str(&format!("          called at {}:{line}  `{code}`\n", k.rel(&g.file)));
        }
    }
    if unsure {
        out.push_str("  (? = possible, not certain)\n");
    }
    Ok(out)
}

fn show_effect(k: &Crate, id: &str, e: &str) -> Result<String, String> {
    let (effects, unsure) = if let Some(m) = k.modules.get(id) {
        (&m.effects, &m.unsure)
    } else if let Some(f) = k.fns.get(id) {
        (&f.effects, &f.unsure)
    } else {
        return Err(format!("no node `{id}`"));
    };
    let have: Vec<&str> = effects.keys().map(String::as_str).collect();
    if !effects.contains_key(e) {
        return Ok(no_effect(k, id, e, &have));
    }
    let mark = if unsure.contains(e) { "?" } else { "" };
    let mut out = format!("{id}: yes, {e}{mark}. One call chain that does it (each call with its site):\n");
    for (i, (h, site)) in witness_steps(k, id, e).iter().enumerate() {
        match site {
            Some(s) => out.push_str(&format!("  {:>2}. {h}   (called at {s})\n", i + 1)),
            None => out.push_str(&format!("  {:>2}. {h}\n", i + 1)),
        }
    }
    out.push_str("To check it, read just the call sites above.\n");
    if !mark.is_empty() {
        out.push_str(&format!("({UNSURE_NOTE})\n"));
    }
    Ok(out)
}

/// The answer when `id` lacks effect `e`: what was searched, so that "no" can be trusted.
fn no_effect(k: &Crate, id: &str, e: &str, have: &[&str]) -> String {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut todo: Vec<&str> = if k.fns.contains_key(id) {
        vec![id]
    } else {
        k.fns.values().filter(|f| k.is_descendant(&f.module, id)).map(|f| f.id.as_str()).collect()
    };
    let mut dynamic = 0usize;
    while let Some(f) = todo.pop() {
        if !seen.insert(f) {
            continue;
        }
        let Some(func) = k.fns.get(f) else { continue };
        dynamic += func.calls.iter().filter(|(_, _, h)| matches!(h, Hop::OneOf(_))).count();
        todo.extend(func.callees.keys().map(String::as_str));
    }
    format!(
        "{id}: no `{e}`. lod followed every call from it: {} functions of this crate are reachable, \
         and none of them does `{e}`, directly or through a call into another crate that the effect \
         rules cover.{} Its effects are {} (what it can cause through what it calls; what its \
         callers do is not part of it).\n\
         lod does not see calls through function pointers or closures stored and called later, \
         or code that macros generate.\n",
        seen.len(),
        if dynamic > 0 {
            format!(" {dynamic} of the calls on the way can run one of several functions (trait objects, generics); every possible target was followed.")
        } else {
            String::new()
        },
        fmt_set(have)
    )
}

pub fn json_dump(k: &Crate, spec: &Spec, issues: &[Issue]) -> String {
    let nodes: Vec<_> = k
        .tree_order()
        .into_iter()
        .map(|(id, depth)| {
            let facts = k.facts(&id).unwrap();
            let ns = spec.nodes.get(&id);
            json!({
                "id": id,
                "depth": depth,
                "parent": k.parent_of(&id),
                "facts": facts,
                "calls": k.fns.get(&id).map(|f| f.callees.keys().collect::<Vec<_>>()),
                "spec": ns,
                "issues": issues.iter().filter(|i| i.node == id).map(|i| json!({
                    "severity": format!("{:?}", i.severity), "kind": i.kind, "msg": i.msg, "detail": i.detail
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    serde_json::to_string_pretty(&json!({ "nodes": nodes })).unwrap()
}
