//! Text views meant to be read by an LLM (or a person): the zoomable tree and
//! a detailed view of one node. Plus a JSON dump for tools.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use crate::check::{call_note, fmt_set, unknown_steps, witness, witness_hops, witness_steps, Issue, Severity};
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
/// `FNREACH_NO_EFFECTS=1`: fnreach as a navigation tool only (callers, call sites, siblings, paths),
/// with no effects anywhere in its output: the benchmark's baseline for "a call graph without
/// effect summaries", like the LSP tools agents get elsewhere.
pub fn no_effects() -> bool {
    static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *V.get_or_init(|| std::env::var_os("FNREACH_NO_EFFECTS").is_some_and(|v| v != "0"))
}

/// `  effects={..}` for a line, or nothing without effects.
fn eff_field(m: &EffectMap, unsure: &BTreeSet<String>) -> String {
    if no_effects() { String::new() } else { format!("  effects={}", effects_str(m, unsure)) }
}

/// The `#[cfg(..)]`s a function is under, its own and its modules': ` [cfg(windows)]`, or "".
pub(crate) fn cfg_note(k: &Crate, f: &Func) -> String {
    let mut cs: Vec<&str> = vec![];
    let mut m = k.modules.get(&f.module);
    while let Some(md) = m {
        if !md.cfg.is_empty() {
            cs.insert(0, md.cfg.as_str());
        }
        m = md.parent.as_ref().and_then(|p| k.modules.get(p));
    }
    if !f.cfg.is_empty() {
        cs.push(f.cfg.as_str());
    }
    if cs.is_empty() { String::new() } else { format!(" [{}]", cs.join(", ")) }
}

/// Like `eff_field`, for a list: an empty set with effects not ruled out is no clean bill.
fn eff_field_unk(m: &EffectMap, unsure: &BTreeSet<String>, unknown: &EffectMap) -> String {
    let n = unknown.keys().filter(|e| !e.contains('@')).count();
    if no_effects() || !m.is_empty() || n == 0 {
        return eff_field(m, unsure);
    }
    format!("  effects={{}} (+{n} not ruled out)")
}

fn effects_str(m: &EffectMap, unsure: &BTreeSet<String>) -> String {
    fmt_set(&m.keys().map(|e| if unsure.contains(e) { format!("{e}?") } else { e.clone() }).collect::<Vec<_>>())
}

const UNSURE_SHORT: &str = "? = unproven, not a yes and not a no: its only paths go through a call that can run one of several functions, or a drop. --effect NAME names that call";

/// How much `show` prints. The default is compact: one line per effect (its first hop
/// and where it happens) and at most `LIST_CAP` callers and callees.
#[derive(Default)]
pub struct ShowOpts<'a> {
    /// every witness chain whole, every caller and callee
    pub full: bool,
    /// only this effect's witness chain, one hop per line
    pub effect: Option<String>,
    /// the dependencies' summaries: calls into the workspace's other crates are listed
    pub ext: Option<&'a crate::analyze::Extern>,
    /// one of several functions shown in one run: each effect on one line, without its places,
    /// and `unknown` on one line, so that the next function is not far below
    pub brief: bool,
}

const LIST_CAP: usize = 8;
/// Place lines `show` prints under its effects, over all of them.
const PLACES_SHOWN: usize = 72;

const UNSURE_NOTE: &str = "? = unproven, not a yes and not a no: its only paths go through a call that can run one of several functions (trait objects, generics), or a Drop that may run. `fnreach show FN --effect NAME` names that call; the type it is made on decides.";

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
    let mut label = if id == "crate" { "crate".to_string() } else { format!("mod {}", last_seg(id)) };
    if !m.cfg.is_empty() {
        label.push_str(&format!(" [{}]", m.cfg));
    }
    let not: Vec<&str> = k.unread.iter().filter(|(m, _)| m == id).map(|(_, f)| f.as_str()).collect();
    if !not.is_empty() {
        label.push_str(&format!(" [one platform's file read; not read: {}]", not.join(", ")));
    }
    let errors = if m.errors.is_empty() { String::new() } else { format!(" errors={}", fmt_set(&m.errors.iter().collect::<Vec<_>>())) };
    out.push_str(&format!(
        "{pad}{label}{}{errors}{}{}\n",
        eff_field(&m.effects, &m.unsure),
        markers(bn.get(id)),
        below(k, issues, id)
    ));
    let ns = spec.nodes.get(id);
    // A module's doc can be pages (a crate's front page): its start says what the module is.
    let intent = ns.and_then(|s| s.intent.clone()).unwrap_or_else(|| clip(&m.doc, 200));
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
        out.push_str(&format!("{pad2}{}{}{}\n", f.display, eff_field_unk(&f.effects, &f.unsure, &f.unknown), markers(bn.get(f.id.as_str()))));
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
        if no_effects() {
            return Err(format!("this fnreach does not compute effects, so it cannot answer --effect {e}"));
        }
        return show_effect(k, id, e, o.full);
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
        effect_lines(k, id, &m.effects, &m.unsure, o.full, None, false, &mut out);
        unknown_line(k, id, &m.unknown, &mut out);
        given_line(k, id, &mut out);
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
        if f.todo {
            out.push_str("body:      todo!()\n");
        }
        let c = cfg_note(k, f);
        if !c.is_empty() {
            out.push_str(&format!("cfg:       only in builds with{c}\n"));
        }
        // A function of a module that has another file per platform: say which one this is.
        if let Some((m, _)) = k.unread.iter().find(|(m, _)| f.module == *m || f.module.starts_with(&format!("{m}::"))) {
            out.push_str(&format!("platform:  one platform's code (`{m}` has a file per `#[cfg]`); not read: {}\n", k.unread.iter().filter(|(x, _)| x == m).map(|(_, f)| f.as_str()).collect::<Vec<_>>().join(", ")));
        }
        // Those linked only by method name or as one of several implementations apart.
        let weak = |t: &str| f.calls.iter().filter(|(c, _, _)| c == t).all(|(_, _, h)| matches!(h, Hop::Name(_) | Hop::Impl(_)));
        let (maybe, callees): (Vec<&str>, Vec<&str>) = f.callees.keys().map(String::as_str).partition(|t| weak(t));
        // The calls and the exits first: what the function does, in source order, before the
        // effects of everything below it, which can be long.
        let table = calls_lines(k, f, &callees, o.full);
        match &table {
            Some(lines) => out.push_str(lines),
            None => out.push_str(&format!("calls:     {}\n", capped(&callees, o.full))),
        }
        if !maybe.is_empty() {
            out.push_str(&format!(
                "may call:  {}  (linked by method name only, or one of several implementations of a trait from elsewhere: the receiver's type is not known)\n",
                capped(&maybe, o.full)
            ));
        }
        out.push_str(&exits_text(&crate::analyze::exits_of(k, f), "", o.full));
        out.push_str(&callee_exits(k, f, o.full));
        if let Some(ext) = o.ext {
            out.push_str(&workspace_calls(k, f, ext, o.full));
        }
        effect_lines(k, id, &f.effects, &f.unsure, o.full, table.as_deref(), o.brief, &mut out);
        if o.brief && !o.full {
            let keys: Vec<&String> = f.unknown.keys().filter(|e| !e.contains('@')).collect();
            if !no_effects() && !keys.is_empty() {
                out.push_str(&format!("unknown:   {}  (not ruled out; `fnreach show` on this function alone names the calls)\n", fmt_set(&keys)));
            }
        } else {
            unknown_line(k, id, &f.unknown, &mut out);
        }
        given_line(k, id, &mut out);
        if !f.errors.is_empty() {
            out.push_str(&format!("errors:    {}\n", fmt_set(&f.errors.iter().collect::<Vec<_>>())));
        }
        let mut cache = BTreeMap::new();
        let sites = call_sites(k, id, &mut cache);
        if sites.is_empty() {
            out.push_str("called by: - (no caller in this crate; its binaries, tests and the other crates of the workspace are not read)\n");
        } else {
            let n_fns = sites.iter().map(|(g, _, _)| &g.id).collect::<BTreeSet<_>>().len();
            let at = if n_fns == sites.len() { String::new() } else { format!(" in {} places", sites.len()) };
            out.push_str(&format!("called by {n_fns} function{}{at}, at (how callers use it):\n", if n_fns == 1 { "" } else { "s" }));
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
            out.push_str("(--full lists them all; `fnreach callers` shows callers as a tree)\n");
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

const EXITS_SHOWN: usize = 20;

/// The functions of this crate that `f` (or a closure in it) calls and that return an error,
/// panic or warn themselves: where to look next for the errors `f` passes on with `?`.
fn callee_exits(k: &Crate, f: &crate::model::Func, full: bool) -> String {
    let mut by: BTreeMap<&str, (BTreeSet<usize>, usize)> = BTreeMap::new();
    for g in k.fns.values().filter(|g| g.id == f.id || g.owner.as_deref() == Some(f.id.as_str())) {
        for (c, l, _) in &g.calls {
            let Some(h) = k.fns.get(c) else { continue };
            if h.owner.is_some() || h.id == f.id {
                continue;
            }
            let n = crate::analyze::exits_of(k, h).len();
            if n > 0 {
                by.entry(c.as_str()).or_insert_with(|| (BTreeSet::new(), n)).0.insert(*l);
            }
        }
    }
    if by.is_empty() {
        return String::new();
    }
    let mut v: Vec<(&str, &(BTreeSet<usize>, usize))> = by.iter().map(|(c, x)| (*c, x)).collect();
    v.sort_by_key(|(_, (ls, _))| ls.iter().next().copied().unwrap_or(0));
    let mut out = format!(
        "calls in this crate that error, panic or warn themselves ({}, by line; `fnreach show NAME` lists them):\n",
        v.len()
    );
    let n = if full { v.len() } else { v.len().min(CALLS_SHOWN) };
    for (c, (ls, x)) in &v[..n] {
        let lines: Vec<String> = ls.iter().map(usize::to_string).collect();
        out.push_str(&format!("  {}  at {}  ({x})\n", c.trim_start_matches("crate::"), lines.join(",")));
    }
    if n < v.len() {
        out.push_str(&format!("  ... {} more (--full)\n", v.len() - n));
    }
    out
}

/// The calls `f` (and its closures) make into functions of the workspace's other crates, those
/// whose summary says where they are: the line, where it is defined, how many exits it has.
fn workspace_calls(k: &Crate, f: &crate::model::Func, ext: &crate::analyze::Extern, full: bool) -> String {
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let own = k.fns.values().filter(|g| g.id == f.id || g.owner.as_deref() == Some(f.id.as_str()));
    // One function under several paths (`use` aliases of it): once, under its shortest path.
    let mut canon: BTreeMap<(&str, &str), &str> = BTreeMap::new();
    for (p, _) in own.clone().flat_map(|g| g.ext_calls.iter()) {
        let Some((file, line, _)) = ext.get(&format!("at {p}")).and_then(|v| v.first()) else { continue };
        let p = p.as_str();
        let c = canon.entry((file.as_str(), line.as_str())).or_insert(p);
        if (p.len(), p) < (c.len(), *c) {
            *c = p;
        }
    }
    for (p, l) in own.flat_map(|g| g.ext_calls.iter()) {
        if let Some((file, line, _)) = ext.get(&format!("at {p}")).and_then(|v| v.first()) {
            by.entry(canon[&(file.as_str(), line.as_str())]).or_default().push(*l);
        }
    }
    if by.is_empty() {
        return String::new();
    }
    let mut out = format!(
        "calls into the workspace's other crates ({}; `fnreach show PATH` gives each one's errors and warnings):\n",
        by.len()
    );
    let n = if full { by.len() } else { by.len().min(CALLS_SHOWN) };
    for (p, ls) in by.iter_mut().take(n) {
        ls.sort();
        ls.dedup();
        let (file, line) = ext[&format!("at {p}")].first().map(|(f, l, _)| (f.as_str(), l.as_str())).unwrap_or(("?", "?"));
        let all = ext_exits_deep(ext, p);
        let lines: Vec<String> = ls.iter().map(usize::to_string).collect();
        out.push_str(&format!(
            "  {p}  at {}  (defined at {file}:{line}; errors and warnings in it and the calls it makes in its crate: {})\n",
            lines.join(","),
            all.len()
        ));
        let m = if full { all.len() } else { all.len().min(EXITS_DEEP_SHOWN) };
        for e in &all[..m] {
            out.push_str(&format!("    {e}\n"));
        }
        if m < all.len() {
            out.push_str(&format!("    ... {} more (--full, or `fnreach show {p}`)\n", all.len() - m));
        }
    }
    if n < by.len() {
        out.push_str(&format!("  ... {} more (--full)\n", by.len() - n));
    }
    out
}

/// The errors and warnings a function of another crate of the workspace can give: its own and
/// those of the functions it calls in its crate, down the calls, one line each (file:line, what,
/// condition, message, and the function when it is a callee).
const EXITS_DEEP_SHOWN: usize = 8;
fn ext_exits_deep(ext: &crate::analyze::Extern, id: &str) -> Vec<String> {
    let mut out = vec![];
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut todo = vec![id.to_string()];
    while let Some(p) = todo.pop() {
        if !seen.insert(p.clone()) || seen.len() > 50 {
            continue;
        }
        let file = ext.get(&format!("at {p}")).and_then(|v| v.first()).map_or("?".to_string(), |(f, _, _)| f.clone());
        let tail = if p == id { String::new() } else { format!("  (in {})", p.rsplit("::").take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join("::")) };
        for (l, t, _) in ext.get(&format!("exits {p}")).into_iter().flatten() {
            let mut it = t.split('\u{1f}');
            let (w, c, m) = (it.next().unwrap_or(""), it.next().unwrap_or(""), it.next().unwrap_or(""));
            let under = if c.is_empty() { String::new() } else { format!("  under `{c}`") };
            out.push(format!("{file}:{l}  {w}{under}  {m}{tail}"));
        }
        let mut next: Vec<&(String, String, bool)> = ext.get(&format!("callees {p}")).into_iter().flatten().collect();
        next.sort_by_key(|(_, ls, _)| std::cmp::Reverse(ls.split(',').next().and_then(|l| l.parse::<usize>().ok()).unwrap_or(0)));
        todo.extend(next.into_iter().map(|(c, _, _)| c.clone()));
    }
    out
}

/// A function's exits (`analyze::exits_of`), in source order; `file`: the file they are in,
/// for a function of another crate.
fn exits_text(all: &[(usize, String, String, String)], file: &str, full: bool) -> String {
    if all.is_empty() {
        return String::new();
    }
    let in_file = if file.is_empty() { String::new() } else { format!(" in {file}") };
    let mut out = format!(
        "errors and warnings ({}{in_file}, in source order: the line, what, the condition it is under, the message; `?` not listed):\n",
        all.len()
    );
    let n = if full { all.len() } else { all.len().min(EXITS_SHOWN) };
    for (l, what, cond, msg) in &all[..n] {
        let under = if cond.is_empty() { String::new() } else { format!("  under `{cond}`") };
        let msg = if msg.is_empty() { String::new() } else { format!("  {msg}") };
        out.push_str(&format!("  {l}  {what}{under}{msg}\n"));
    }
    if n < all.len() {
        out.push_str(&format!("  ... {} more (--full)\n", all.len() - n));
    }
    out
}

/// `table`: the `calls` table printed below, for a function. It gives each call's condition,
/// so the first call of a chain is named here without it.
fn effect_lines(k: &Crate, id: &str, effects: &EffectMap, unsure: &BTreeSet<String>, full: bool, table: Option<&str>, brief: bool, out: &mut String) {
    if no_effects() {
        return;
    }
    if effects.is_empty() {
        // A header with nothing under it reads as output cut short.
        out.push_str("effects:   none found (see `unknown` below, if any)\n");
    } else if full {
        out.push_str("effects (derived, with witness):\n");
    } else if brief {
        out.push_str("effects (one way each happens; `fnreach show` on this function alone lists the other places):\n");
    } else {
        out.push_str("effects (one way it happens, then its other places; --effect NAME for the chains):\n");
    }
    let in_table = |hop: &str| -> bool {
        let name = hop.split(" (").next().unwrap_or(hop);
        let name = name.strip_prefix(&format!("{id}::")).unwrap_or(name.trim_start_matches("crate::"));
        table.is_some_and(|t| t.contains(&format!("  {name}  at ")))
    };
    // What a reader asks of `fs`, `env`, `net` and the like is the list of places; `panic` and
    // `unsafe` have too many to be one.
    let listed = |e: &str| !full && !brief && e != "panic" && e != "unsafe";
    let n_listed = effects.keys().filter(|e| listed(e)).count().max(1);
    let cap = (PLACES_SHOWN / n_listed).clamp(5, 30);
    for e in effects.keys() {
        let label = if unsure.contains(e) { format!("{e}?") } else { e.clone() };
        let w = if full {
            witness(k, id, e)
        } else {
            let mut hops = witness_hops(k, id, e);
            if hops.len() > 1 && !hops[0].contains(" at ") && hops[0].ends_with("`)") && in_table(&hops[0]) {
                if let Some(i) = hops[0].find(" (under `") {
                    hops[0].truncate(i);
                }
            }
            short_witness(&hops)
        };
        let n = entries(k, id, e, false).len();
        // Where it happens, deeper down: `unpack` calls `_unpack` once, which writes in 14 places.
        let ranked = sinks_ranked(k, id, e);
        let ps: Vec<&str> = ranked.iter().map(|r| r.3.as_str()).collect();
        let places = ps.len();
        // The witness may be a rare branch, or end deep in a dependency (a temporary file
        // removed on drop), while there is a certain place under fewer conditions: that one
        // says more, with the way to it (`function:line` of each call).
        let end = place_key(w.rsplit(" -> ").next().unwrap_or(&w));
        let w = match best_place(&ranked) {
            Some(p) if listed(e) && place_key(p.split("  (via ").next().unwrap_or(p)) != end => short_via(p),
            _ => w,
        };
        let mut notes = vec![];
        if n > 1 {
            notes.push(format!("+{} other call{} lead to it", n - 1, if n == 2 { "" } else { "s" }));
        }
        if places > 1 {
            notes.push(format!("{places} places in all"));
        }
        let more = if notes.is_empty() { String::new() } else { format!("   ({})", notes.join("; ")) };
        out.push_str(&format!("  {label:<10} {w}{more}\n"));
        if listed(e) && places > 1 {
            // The first line's place is one of them; the way to each is in `--effect`.
            let first = place_key(w.split("  (via ").next().unwrap_or(&w).rsplit(" -> ").next().unwrap_or(&w));
            let rest: Vec<&str> = ps.iter().map(|p| p.split("  (via ").next().unwrap_or(p)).filter(|p| place_key(p) != first).collect();
            for p in rest.iter().take(cap) {
                out.push_str(&format!("               {p}\n"));
            }
            if rest.len() > cap {
                out.push_str(&format!("               {} more, by file (what is called and the line; --effect {e} for the way to each):\n", rest.len() - cap));
                out.push_str(&places_by_file(&rest[cap..], "                 ", e));
            }
        }
    }
    if !unsure.is_empty() {
        out.push_str(&format!("  ({})\n", if full { UNSURE_NOTE } else { UNSURE_SHORT }));
    }
}

/// What is called and where, of a place as written (`maybe reached: std::fs::write(p) at a.rs:3 (under ..)`).
fn place_key(p: &str) -> String {
    let p = p.trim_start_matches("maybe reached: ");
    let (head, tail) = p.split_once(" at ").unwrap_or((p, ""));
    format!("{} at {}", head.split('(').next().unwrap_or(head).trim_end(), tail.split([' ', ',']).next().unwrap_or(tail))
}

/// Files `show` names for the places it does not list one by one.
const FILES_SHOWN: usize = 16;

/// Places by file, for those not listed one by one: `src/a.rs: write 188,779; rename 750`
/// (`?`: a "maybe"). What is called and the line are enough to pick the ones to look at.
fn places_by_file(places: &[&str], indent: &str, e: &str) -> String {
    let mut files: Vec<(&str, BTreeMap<&str, Vec<String>>)> = vec![];
    for p in places {
        let maybe = p.starts_with("maybe reached: ");
        let Some((head, tail)) = p.trim_start_matches("maybe reached: ").split_once(" at ") else { continue };
        let name = last_seg(head.split('(').next().unwrap_or(head)).trim();
        let Some((file, line)) = tail.split([' ', ',']).next().unwrap_or(tail).rsplit_once(':') else { continue };
        let line = format!("{line}{}", if maybe { "?" } else { "" });
        match files.iter_mut().find(|(f, _)| *f == file) {
            Some((_, m)) => {
                let lines = m.entry(name).or_default();
                if !lines.contains(&line) {
                    lines.push(line);
                }
            }
            None => files.push((file, BTreeMap::from([(name, vec![line])]))),
        }
    }
    let mut out = String::new();
    for (f, m) in files.iter().take(FILES_SHOWN) {
        let calls: Vec<String> = m.iter().map(|(n, ls)| format!("{n} {}", ls.join(","))).collect();
        out.push_str(&format!("{indent}{f}: {}\n", calls.join("; ")));
    }
    if files.len() > FILES_SHOWN {
        out.push_str(&format!("{indent}({} more files: --effect {e} --full)\n", files.len() - FILES_SHOWN));
    }
    out
}

/// One place in a function where a call leads to an effect.
struct Entry {
    text: String,
    sure: bool,
    under: bool,
    hops: usize,
    line: usize,
}

/// The calls earlier in `id` whose error returns from it (`?`), nearest first: the checks a
/// call at `line` runs after, if it is in the same branch (`validate_inside_dst(..)?`).
fn passed(k: &Crate, id: &str, line: usize) -> String {
    let Some(f) = k.fns.get(id) else { return String::new() };
    let mut before: Vec<&(String, usize)> = f.tried.iter().filter(|(_, l)| *l < line && *l >= f.line).collect();
    if before.is_empty() {
        return String::new();
    }
    before.sort_by_key(|(_, l)| std::cmp::Reverse(*l));
    let n = before.len();
    let shown: Vec<String> = before.iter().take(3).map(|(c, l)| format!("`{c}(..)?` at {l}")).collect();
    let more = if n > 3 { format!(" and {} more", n - 3) } else { String::new() };
    format!("   [after {}{more}, if on its path]", shown.join(", "))
}

/// Every call in function `id` that leads to effect `e`, with the chain from each: certain
/// ones first, then ones under no condition, then shorter ones. `chains`: work out each
/// chain (else `text` is empty).
fn entries(k: &Crate, id: &str, e: &str, chains: bool) -> Vec<Entry> {
    let Some(f) = k.fns.get(id) else { return vec![] };
    let file = k.rel(&f.file);
    let mut out: Vec<Entry> = vec![];
    let mut seen: BTreeSet<(String, usize)> = BTreeSet::new();
    for (t, line, hop) in &f.calls {
        let Some(g) = k.fns.get(t) else { continue };
        if (*hop == Hop::Value && !crate::analyze::for_c(g)) || !g.effects.contains_key(e) || !seen.insert((t.clone(), *line)) {
            continue;
        }
        let note = call_note(k, id, *line, t);
        let how = match hop {
            Hop::Call => "",
            Hop::OneOf(_) => " (one of several possible targets)",
            Hop::Name(_) => " (linked by name only)",
            Hop::Impl(_) => " (an implementation of a trait from elsewhere)",
            Hop::Drop => " (if the value is dropped)",
            Hop::Value => " (a callback handed to C code, which may call it later)",
            Hop::Ptr(_) => " (a call of a function value: one of the functions of this crate kept as values with its type)",
        };
        let sure = *hop == Hop::Call && !g.unsure.contains(e) && !note.contains("(a closure");
        let hops = if chains { witness_hops(k, t, e) } else { vec![] };
        let text = if chains { format!("{file}:{line}: {t}{how}{note} -> {}", short_witness(&hops)) } else { String::new() };
        out.push(Entry { text, sure, under: note.contains("(under "), hops: hops.len() + 1, line: *line });
    }
    for (fx, path, line, unsure, chain) in &f.ext_sites {
        if fx != e || !seen.insert((path.clone(), *line)) {
            continue;
        }
        let note = call_note(k, id, *line, "");
        out.push(Entry {
            text: format!(
                "{file}:{line}: {path}{}{note}{}",
                if *unsure { " (possible only)" } else { "" },
                if chain.is_empty() { String::new() } else { format!(" -> {chain}") }
            ),
            sure: !unsure,
            under: !note.is_empty(),
            hops: 0,
            line: *line,
        });
    }
    for (fx, source, line) in &f.direct {
        if fx != e || !seen.insert((source.clone(), *line)) {
            continue;
        }
        let note = call_note(k, id, *line, "");
        out.push(Entry { text: format!("{file}:{line}: {source}{note}"), sure: true, under: !note.is_empty(), hops: 0, line: *line });
    }
    out.sort_by_key(|x| (!x.sure, x.under, x.hops, x.line));
    out
}

/// Entries listed under `--effect`.
const ENTRIES_SHOWN: usize = 15;

/// The first hop (the next node to look at) and the hops from the last located one on
/// (where the effect happens), with a count of what is left out between them.
pub(crate) fn short_witness(hops: &[String]) -> String {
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
/// Call sites shown per function in `fnreach in`.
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

/// The code at a chain step's call site (`file:line`, as `check::steps_in` writes it): what
/// a reader would open the file for.
fn site_code(k: &Crate, cache: &mut BTreeMap<std::path::PathBuf, Vec<String>>, site: &str) -> String {
    let Some((file, line)) = site.rsplit_once(':') else { return String::new() };
    let Ok(line) = line.parse::<usize>() else { return String::new() };
    let code = line_text(cache, &k.root.join(file), line);
    if code.is_empty() {
        String::new()
    } else {
        format!(": `{code}`")
    }
}

/// The functions of the crate that call `id`, each with its first call site and that line's
/// code, by file and line.
fn call_sites<'a>(
    k: &'a Crate,
    id: &str,
    cache: &mut BTreeMap<std::path::PathBuf, Vec<String>>,
) -> Vec<(&'a Func, usize, String)> {
    // Every line a caller calls it from, not only the first.
    let mut v: Vec<(&Func, usize)> = k
        .fns
        .values()
        .flat_map(|g| {
            let lines: BTreeSet<usize> = g.calls.iter().filter(|(t, _, _)| t == id).map(|(_, l, _)| *l).collect();
            lines.into_iter().map(move |l| (g, l))
        })
        .collect();
    v.sort_by(|a, b| (k.rel(&a.0.file), a.1).cmp(&(k.rel(&b.0.file), b.1)));
    v.into_iter().map(|(g, l)| (g, l, line_text(cache, &g.file, l))).collect()
}

/// The other functions of `f`'s type (methods) or module (free functions): the ones a change to
/// `f` most often has to touch too. By file and line.
fn siblings<'a>(k: &'a Crate, f: &Func) -> Vec<&'a Func> {
    let prefix = |id: &str| id.rsplit_once("::").map(|(p, _)| p.to_string()).unwrap_or_default();
    let mine = prefix(&f.id);
    let mut v: Vec<&Func> = k.fns.values().filter(|g| g.owner.is_none() && g.id != f.id && prefix(&g.id) == mine).collect();
    v.sort_by(|a, b| (k.rel(&a.file), a.line).cmp(&(k.rel(&b.file), b.line)));
    v
}

/// Calls `show` gives a line each, unless `--full`.
const CALLS_SHOWN: usize = 30;

/// The calls `f` makes itself, one a line in the order of the source: the line, the
/// condition it is under and the effects it brings. With the places above, it says which
/// branch does what (`if opt.no_deps` calls nothing with an effect). `None` when no call
/// brings anything: the names are enough then.
fn calls_lines(k: &Crate, f: &crate::model::Func, callees: &[&str], full: bool) -> Option<String> {
    let brings = |t: &str| -> String {
        let Some(g) = k.fns.get(t) else { return "-".into() };
        let mut fx: Vec<String> = g.effects.keys().map(|e| if g.unsure.contains(e) { format!("{e}?") } else { e.clone() }).collect();
        if !g.unknown.is_empty() {
            let u: Vec<&str> = g.unknown.keys().map(String::as_str).collect();
            fx.push(if u.len() > 4 { format!("(not ruled out: {} others)", u.len()) } else { format!("(not ruled out: {})", u.join(" ")) });
        }
        if fx.is_empty() { "-".into() } else { fx.join(" ") }
    };
    if !callees.iter().any(|t| brings(t) != "-") {
        return None;
    }
    // (first line, name, where: (conditions, lines), effects)
    let mut rows: Vec<(usize, String, Vec<(Vec<String>, String)>, String)> = vec![];
    // ` (under `a` and `b`)` at the end of a note: what is before it, and the conditions.
    let split = |note: &str| -> (String, Vec<String>) {
        match note.rfind(" (under `").filter(|_| note.ends_with("`)")) {
            Some(i) => (note[..i].to_string(), note[i + 9..note.len() - 2].split("` and `").map(str::to_string).collect()),
            None => (note.to_string(), vec![]),
        }
    };
    for t in callees {
        let lines: BTreeSet<usize> = f.calls.iter().filter(|(c, _, _)| c == t).map(|(_, l, _)| *l).collect();
        // The lines under one condition together: `41,57 (under `if x`); 80`.
        let mut at: Vec<(String, Vec<String>)> = vec![];
        for l in &lines {
            let note = crate::check::call_note(k, &f.id, *l, t);
            match at.iter_mut().find(|(n, _)| *n == note) {
                Some((_, ls)) => ls.push(l.to_string()),
                None => at.push((note, vec![l.to_string()])),
            }
        }
        let at: Vec<(Vec<String>, String)> = at
            .iter()
            .map(|(n, ls)| {
                let (other, conds) = split(n);
                (conds, format!("{}{other}", ls.join(",")))
            })
            .collect();
        let name = t.strip_prefix(&format!("{}::", f.id)).unwrap_or(t.trim_start_matches("crate::"));
        // Not a plain call: its effects are possible ones.
        let hops: Vec<&Hop> = f.calls.iter().filter(|(c, _, _)| c == t).map(|(_, _, h)| h).collect();
        let kind = if hops.iter().any(|h| matches!(h, Hop::Call)) {
            ""
        } else if hops.iter().all(|h| matches!(h, Hop::Drop)) {
            " (its `Drop`, if a value is dropped here)"
        } else {
            " (one of several the call can run)"
        };
        rows.push((lines.first().copied().unwrap_or(0), format!("{name}{kind}"), at, brings(t)));
    }
    rows.sort_by_key(|r| r.0);
    let shown = if full { rows.len() } else { rows.len().min(CALLS_SHOWN) };
    let mut out = format!("calls ({}, in source order: the line, the condition it is under, the effects it brings; `-` none):\n", rows.len());
    let under = |conds: &[String], lead: &str| if conds.is_empty() { String::new() } else { format!(" ({lead} `{}`)", conds.join("` and `")) };
    let listed = &rows[..shown];
    let mut i = 0;
    while i < listed.len() {
        // Consecutive calls whose first condition is the same: it is written once, above them.
        let first = listed[i].2.first().and_then(|(c, _)| c.first());
        let n = match first {
            Some(c) => listed[i..].iter().take_while(|r| r.2.first().and_then(|(c, _)| c.first()) == Some(c)).count(),
            None => 1,
        };
        let grouped = n > 1;
        if let (Some(c), true) = (first, grouped) {
            out.push_str(&format!("  under `{c}`:\n"));
        }
        for (_, name, at, fx) in &listed[i..i + n] {
            let at: Vec<String> = at
                .iter()
                .enumerate()
                .map(|(j, (conds, ls))| if grouped && j == 0 { format!("{ls}{}", under(&conds[1..], "and")) } else { format!("{ls}{}", under(conds, "under")) })
                .collect();
            out.push_str(&format!("{}{name}  at {}:  {fx}\n", if grouped { "    " } else { "  " }, at.join("; ")));
        }
        i += n;
    }
    if shown < rows.len() {
        out.push_str(&format!("  {} more (--full)\n", rows.len() - shown));
    }
    Some(out)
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
/// `in_file` for every function, or those of one file, as JSON (for tools built on fnreach).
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
        .filter(|f| f.owner.is_none() && want.as_ref().is_none_or(|w| &k.rel(&f.file) == w))
        .map(|f| {
            // The first few call sites; a tool drops those inside the lines it shows.
            let sites: Vec<_> = call_sites(k, &f.id, &mut cache)
                .into_iter()
                .take(SITES_IN + 3)
                .map(|(g, l, code)| json!({"caller": g.id, "file": k.rel(&g.file), "line": l, "code": code}))
                .collect();
            let mut row = json!({
                "sites": sites,
                "id": f.id, "file": k.rel(&f.file), "line": f.line, "end_line": f.end_line,
                "sig": f.display, "effects": f.effects.keys().map(|e| if f.unsure.contains(e) { format!("{e}?") } else { e.clone() }).collect::<Vec<_>>(),
                "callers": callers.get(f.id.as_str()).copied().unwrap_or(0), "callees": f.callees.len(),
            });
            if no_effects() {
                row.as_object_mut().unwrap().remove("effects");
            }
            row
        })
        .collect();
    serde_json::to_string(&rows).unwrap()
}

pub fn in_file(k: &Crate, path: &str, range: Option<(usize, usize)>) -> Result<String, String> {
    let want = crate::query::file_of(k, path)?;
    let mut fns: Vec<&Func> = k
        .fns
        .values()
        .filter(|f| f.owner.is_none() && k.rel(&f.file) == want)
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
            "  l.{:<5} {}{}{}  callers={n} callees={}\n",
            f.line,
            f.id,
            cfg_note(k, f),
            eff_field_unk(&f.effects, &f.unsure, &f.unknown),
            f.callees.len()
        ));
        for (g, line, code) in outside_sites(k, f, &want, range, &mut cache) {
            out.push_str(&format!("          called at {}:{line}  `{code}`\n", k.rel(&g.file)));
        }
    }
    if unsure {
        out.push_str("  (? = unproven, either way: `fnreach show FN --effect NAME` names the call it turns on)\n");
    }
    Ok(out)
}

fn show_effect(k: &Crate, id: &str, e: &str, full: bool) -> Result<String, String> {
    // `--full`: every place and every call, not the first ones.
    let shown = if full { usize::MAX } else { ENTRIES_SHOWN };
    let (effects, unsure) = if let Some(m) = k.modules.get(id) {
        (&m.effects, &m.unsure)
    } else if let Some(f) = k.fns.get(id) {
        (&f.effects, &f.unsure)
    } else {
        return Err(format!("no node `{id}`"));
    };
    // With its `?`: an effect that is only possible is not one it "has".
    let have_owned: Vec<String> = effects.keys().map(|e| if unsure.contains(e) { format!("{e}?") } else { e.clone() }).collect();
    let have: Vec<&str> = have_owned.iter().map(String::as_str).collect();
    // `fs` is file-system access of a kind fnreach cannot tell; asked of a function that reads
    // or writes, the question is about those.
    if e == "fs" && !effects.contains_key("fs") {
        let unknown = k.unknown_of(id);
        let kinds: Vec<&str> =
            ["fs.read", "fs.write"].into_iter().filter(|c| effects.contains_key(*c) || unknown.is_some_and(|u| u.contains_key(*c))).collect();
        if !kinds.is_empty() && !unknown.is_some_and(|u| u.contains_key("fs")) {
            let mut out = format!(
                "`fs` alone is file-system access that is neither a read nor a write (a seek, a sync): none here. The reads and writes are `fs.read` and `fs.write`:\n\n"
            );
            for c in kinds {
                out.push_str(&show_effect(k, id, c, full)?);
                out.push('\n');
            }
            return Ok(out);
        }
    }
    // A name fnreach has no effect of (`fs.remove`): not a "no".
    let mut names: BTreeSet<&str> = crate::analyze::RULES.iter().flat_map(|(_, e)| e.split('+')).filter(|e| !e.is_empty()).collect();
    names.extend(k.fns.values().flat_map(|f| f.effects.keys().map(String::as_str)));
    names.extend(["panic", "unsafe"]);
    if !names.contains(e) {
        let list: Vec<&str> = names.into_iter().collect();
        return Err(format!(
            "no effect `{e}`; fnreach's effects are: {} (deleting, renaming and permission changes are fs.write; `fs` is a file system call that is neither a read nor a write; `env` includes OS settings read like it, the Windows registry and macOS SystemConfiguration)",
            list.join(", ")
        ));
    }
    if !effects.contains_key(e) {
        if k.unknown_of(id).is_some_and(|u| u.contains_key(e)) {
            return Ok(unknown_effect(k, id, e));
        }
        return Ok(no_effect(k, id, e, &have));
    }
    let ranked = sinks_ranked(k, id, e);
    let mut steps = witness_steps(k, id, e);
    // Not a rare branch when a certain place under fewer conditions exists (see `effect_lines`).
    if let Some(best) = best_place(&ranked) {
        let end = steps.last().map(|(h, _)| place_key(h)).unwrap_or_default();
        if place_key(best.split("  (via ").next().unwrap_or(best)) != end {
            if let Some(v) = via_steps(k, best) {
                steps = v;
            }
        }
    }
    let sure = !unsure.contains(e);
    let mut out = if sure {
        format!("{id}: yes, {e}. One call chain that does it (each call with its site):\n")
    } else {
        format!(
            "{id}: not certain, `{e}` is possible but unproven. fnreach's only paths to it go through calls that \
             can run one of several functions, calls linked by method name only, or a drop, and fnreach \
             cannot tell which one runs. \
             The chain (each call with its site):\n"
        )
    };
    let mut cache = BTreeMap::new();
    for (i, (h, site)) in steps.iter().enumerate() {
        match site {
            Some(s) => out.push_str(&format!("  {:>2}. {h}   (called at {s}{})\n", i + 1, site_code(k, &mut cache, s))),
            None => out.push_str(&format!("  {:>2}. {h}\n", i + 1)),
        }
    }
    let places: Vec<String> = ranked.into_iter().map(|r| if full { r.3 } else { short_via(&r.3) }).collect();
    if places.len() > 1 {
        out.push_str(&format!("Distinct places where `{e}` happens in what `{id}` calls ({}; certain ones first, each with the shortest way there):\n", places.len()));
        for p in places.iter().take(shown) {
            out.push_str(&format!("  - {p}\n"));
        }
        if places.len() > shown {
            out.push_str(&format!("  {} more, by file (what is called and the line; --full for the way to each):\n", places.len() - shown));
            let rest: Vec<&str> = places[shown..].iter().map(|p| p.split("  (via ").next().unwrap_or(p)).collect();
            out.push_str(&places_by_file(&rest, "    ", e));
        }
    }
    let all = entries(k, id, e, true);
    if all.len() > 1 {
        out.push_str(&format!(
            "Every call in `{id}` that leads to `{e}` ({}; certain ones first, then those under no condition, then shorter chains):\n",
            all.len()
        ));
        for x in all.iter().take(shown) {
            out.push_str(&format!("  - {}{}{}\n", if x.sure { "" } else { "maybe reached: " }, x.text, passed(k, id, x.line)));
        }
        if all.len() > shown {
            out.push_str(&format!("  ({} more)\n", all.len() - shown));
        }
    }
    out.push_str(&names_read(k, id, e, shown));
    if sure {
        // The chain above has the code of each call site: nothing more to read to check it.
    } else if let Some((i, (h, site))) =
        steps.iter().enumerate().find(|(_, (h, _))| {
            h.contains("possible targets in this crate)")
                || h.contains("possible targets: `#[cfg]")
                || h.contains("(if the value is dropped")
                || h.contains("(linked by name only")
                || h.contains("(a call of a function value:")
                || h.contains("(possible only)")
                || h.contains("of a trait from elsewhere")
        })
    {
        // Name the step that makes it uncertain: that is the one call worth reading.
        let callee = h.split(" (").next().unwrap_or(h);
        let at = site.as_deref().map(|s| format!(" at {s}")).unwrap_or_default();
        if h.contains("possible targets: `#[cfg]") {
            out.push_str(&format!(
                "The answer turns on step {}: `{callee}` is defined more than once, and the call{at} runs the one the build has. \
                 Read the `#[cfg(..)]` on each definition: with the features or platform that pick one without `{e}`, the answer is no.\n",
                i + 1
            ));
        } else {
        out.push_str(&format!(
            "The answer turns on step {}: the call{at} reaches `{callee}` only if {}. Read that call and \
             find which type it is made on: if that type's own function does not lead to `{e}`, the answer is no.\n",
            i + 1,
            if h.contains("dropped") { "that value is dropped there" } else { "the value it is called on has that type" }
        ));
        // In a generic function (`impl<T> Trait for &mut T`, a `T: Trait` parameter) the type is
        // only known where the function itself is called: the step before.
        if i > 0 {
            if let Some(prev_site) = &steps[i - 1].1 {
                out.push_str(&format!(
                    "If that call is made on a generic type (`T`, `**self`, `dyn ..`), the type is decided where step {} is called, at {prev_site}.\n",
                    i
                ));
            }
        }
        out.push_str(&receiver_hint(k, id, &steps, i, e));
        }
    }
    Ok(out)
}

/// The distinct places effect `e` happens in what `id` reaches: each call into std or another
/// crate that does it (for a dependency, where its own chain ends), with the shortest chain of
/// this crate's calls to it.
/// The place to show first: a certain one, this crate's before a dependency's (a temporary
/// file removed deep in one says little), then the one under the fewest conditions on the
/// whole way to it.
fn best_place(ranked: &[(bool, bool, usize, String)]) -> Option<&str> {
    ranked.iter().filter(|(maybe, ..)| !maybe).min_by_key(|(_, outside, conds, _)| (*outside, *conds)).map(|(.., s)| s.as_str())
}

/// A place with its way there, the middle of a long way left out: `--full` has all of it.
fn short_via(p: &str) -> String {
    let Some((place, via)) = p.split_once("  (via ") else { return p.to_string() };
    let hops: Vec<&str> = via.trim_end_matches(')').split(" -> ").collect();
    let n = hops.len();
    if n <= 6 {
        return p.to_string();
    }
    format!("{place}  (via {} -> {} -> ({} more) -> {} -> {})", hops[0], hops[1], n - 4, hops[n - 2], hops[n - 1])
}

/// The chain to a place `sinks` found, as `witness_steps` gives one: each call with its site.
fn via_steps(k: &Crate, p: &str) -> Option<Vec<(String, Option<String>)>> {
    let (place, via) = p.split_once("  (via ")?;
    let hops: Vec<(&str, usize)> = via
        .trim_end_matches(')')
        .split(" -> ")
        .map(|h| {
            let (f, lines) = h.rsplit_once(':')?;
            Some((f, lines.split(',').next()?.parse().ok()?))
        })
        .collect::<Option<_>>()?;
    let mut steps = vec![];
    for (i, (f, line)) in hops.iter().enumerate() {
        let caller = k.fns.get(&format!("crate::{f}"))?;
        let site = Some(format!("{}:{line}", k.rel(&caller.file)));
        match hops.get(i + 1) {
            Some((next, _)) => {
                let callee = format!("crate::{next}");
                steps.push((format!("{callee}{}", crate::check::call_note(k, &caller.id, *line, &callee)), site));
            }
            None => steps.push((place.to_string(), site)),
        }
    }
    Some(steps)
}

/// `sinks`, with what orders them: (maybe, in a dependency, conditions on the way, text).
fn sinks_ranked(k: &Crate, id: &str, e: &str) -> Vec<(bool, bool, usize, String)> {
    let mut seen: BTreeSet<String> = BTreeSet::from([id.to_string()]);
    // (function, the way to it, conditions on the way, reached only through an uncertain call)
    let mut queue: std::collections::VecDeque<(String, Vec<String>, usize, bool)> = std::collections::VecDeque::from([(id.to_string(), vec![], 0, false)]);
    // Functions found through a call that can run one of several functions, or a drop: taken
    // up once every function that plain calls reach is done, so that each of those has a
    // certain way, and the places of the others are "maybe".
    let mut later: std::collections::VecDeque<(String, Vec<String>, usize)> = std::collections::VecDeque::new();
    // (maybe, in a dependency, conditions, text)
    let mut out: Vec<(bool, bool, usize, String)> = vec![];
    // Each place once (by what is called and where, its argument aside), at its index in `out`.
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    // A place in a dependency (by its index in `out`): where it is, and each call of this
    // crate that goes there: (maybe, conditions, the call, its note, the way to it).
    let mut entered: BTreeMap<usize, (String, Vec<(bool, usize, String, String, String)>)> = BTreeMap::new();
    // A place in this crate (by its index in `out`): the function it is in.
    let mut inside: BTreeMap<usize, String> = BTreeMap::new();
    while let Some((g, path, way, weak)) = queue.pop_front().or_else(|| loop {
        let (t, p, w) = later.pop_front()?;
        if seen.insert(t.clone()) {
            break Some((t, p, w, true));
        }
    }) {
        let Some(f) = k.fns.get(&g) else { continue };
        let file = k.rel(&f.file);
        for (fx, p, line, unsure, chain) in &f.ext_sites {
            if fx != e {
                continue;
            }
            let unsure = &(*unsure || weak);
            // Where it happens: the end of the dependency's chain, or the call itself.
            let place = match chain.rsplit(" -> ").find(|h| h.contains(" at ")).or(chain.rsplit(" -> ").next()).filter(|_| !chain.is_empty()) {
                Some(end) => end.to_string(),
                // The call itself, with the condition it runs under (`if self.overwrite`).
                None => format!("{p}{} at {file}:{line}{}", arg_note(k, f, *line, p), crate::check::call_note(k, &f.id, *line, p)),
            };
            let (head, tail) = place.split_once(" at ").unwrap_or((&place, ""));
            let called = head.split('(').next().unwrap_or(head);
            // The modes of one `OpenOptions` (`opts.write(true).create(true)`) are one place.
            let called = if called.starts_with("std::fs::OpenOptions::") { "std::fs::OpenOptions" } else { called };
            let key = format!("{called} at {}", tail.split(" (").next().unwrap_or(tail));
            let has_arg = head.contains('(');
            let via: Vec<String> = path.iter().cloned().chain([format!("{}:{line}", f.id.trim_start_matches("crate::"))]).collect();
            // In a dependency: the call of this crate that goes there says what it is for
            // (`File::set_times` in filetime, from `set_file_handle_times` in `unpack`). The
            // text is written once every such call is known.
            if !chain.is_empty() {
                let note = crate::check::call_note(k, &f.id, *line, p);
                let conds = way + note.matches("(under ").count() + chain.matches("(under ").count();
                let i = *found.entry(key).or_insert_with(|| {
                    out.push((*unsure, true, conds, String::new()));
                    out.len() - 1
                });
                let (end, calls) = entered.entry(i).or_insert_with(|| (place.clone(), vec![]));
                if has_arg && !end.split(" at ").next().unwrap_or("").contains('(') {
                    *end = place.clone();
                }
                // One call site once, whatever paths its method name was matched to.
                let site = format!(" at {file}:{line}");
                if !calls.iter().any(|c| c.2.ends_with(&site)) {
                    calls.push((*unsure, conds, format!("`{p}`{site}"), note, via.join(" -> ")));
                }
                continue;
            }
            let outside = false;
            if let Some(&i) = found.get(&key) {
                // The same place seen without its argument: keep the one with it.
                let (u, o, c, old) = &out[i];
                if has_arg && !old.split(" at ").next().unwrap_or("").contains('(') {
                    let rest = old.split_once("  (via ").map(|(_, v)| v.to_string()).unwrap_or_default();
                    let pre = if *u { "maybe reached: " } else { "" };
                    out[i] = (*u, *o, *c, format!("{pre}{place}  (via {rest}"));
                }
                continue;
            }
            found.insert(key, out.len());
            inside.insert(out.len(), g.clone());
            let conds = way + place.matches("(under ").count() + chain.matches("(under ").count();
            out.push((*unsure, outside, conds, format!("{}{place}  (via {})", if *unsure { "maybe reached: " } else { "" }, via.join(" -> "))));
        }
        for (t, line, hop) in &f.calls {
            let plain = weak || matches!(hop, Hop::Call);
            if k.fns.get(t).is_some_and(|c| c.effects.contains_key(e)) && if plain { seen.insert(t.clone()) } else { !seen.contains(t) } {
                let mut p = path.clone();
                // Every line it is called from (`_unpack:241,254`: files and directories).
                let lines: BTreeSet<usize> = f.calls.iter().filter(|(u, _, _)| u == t).map(|(_, l, _)| *l).chain([*line]).collect();
                let lines: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
                p.push(format!("{}:{}", f.id.trim_start_matches("crate::"), lines.join(",")));
                let conds = way + crate::check::call_note(k, &f.id, *line, t).matches("(under ").count();
                if plain {
                    queue.push_back((t.clone(), p, conds, weak));
                } else {
                    later.push_back((t.clone(), p, conds));
                }
            }
        }
    }
    // A place in a helper that several of the functions reached call (the `create(true)` in
    // `Filesystem::open_rw_exclusive_create`): what it is for is at those calls (the one in
    // `lockfile.rs` opens `Cargo.lock`), so they are named.
    let mut called_at: BTreeMap<&str, BTreeSet<(String, usize)>> = BTreeMap::new();
    for h in seen.iter().filter_map(|h| k.fns.get(h)) {
        for (t, line, _) in &h.calls {
            if inside.values().any(|g| g == t) {
                called_at.entry(t.as_str()).or_default().insert((k.rel(&h.file), *line));
            }
        }
    }
    for (i, g) in &inside {
        let Some(sites) = called_at.get(g.as_str()).filter(|s| s.len() > 1) else { continue };
        let list: Vec<String> = sites.iter().take(4).map(|(f, l)| format!("{f}:{l}")).collect();
        let more = if sites.len() > 4 { format!(" +{}", sites.len() - 4) } else { String::new() };
        let segs: Vec<&str> = g.split("::").collect();
        let name = segs[segs.len().saturating_sub(2)..].join("::");
        if let Some((a, b)) = out[*i].3.clone().split_once("  (via ") {
            out[*i].3 = format!("{a} [in `{}`, called at {}{more}]  (via {b}", name.trim_start_matches("crate::"), list.join(", "));
        }
    }
    // A place in a dependency: the call that surely goes there under the fewest conditions
    // first, with the way to that one (not the first one found, which may be a rare branch).
    for (i, (end, mut calls)) in entered {
        if out[i].3.is_empty() {
            calls.sort_by_key(|(u, c, ..)| (*u, *c));
            let (unsure, conds, from, note, via) = calls[0].clone();
            let mut text = format!("{}{end}, from {from}{note}", if unsure { "maybe reached: " } else { "" });
            for c in calls.iter().skip(1).take(3) {
                text.push_str(&format!(", and from {}", c.2));
            }
            if calls.len() > 4 {
                text.push_str(&format!(", and from {} more", calls.len() - 4));
            }
            out[i] = (unsure, true, conds, format!("{text}  (via {via})"));
        }
    }
    // Certain ones first, this crate's before a dependency's, then those under fewer
    // conditions; else nearest first.
    out.sort_by_key(|(u, o, c, _)| (*u, *o, *c));
    out
}

/// The last segment of a path.
fn last_seg(s: &str) -> &str {
    s.rsplit("::").next().unwrap_or(s)
}

/// The first argument of the call named `name` at `line` in `g`, as written.
fn arg_at(g: &crate::model::Func, line: usize, name: &str) -> Option<String> {
    g.args.iter().find(|(n, l, _)| *l == line && last_seg(n) == last_seg(name)).map(|(_, _, t)| t.clone())
}

/// The argument of the call of `p` at `line` in `f`, for the end of one chain: when it is
/// `f`'s parameter, what the chain's previous call (`prev`: caller and line) passes for it,
/// `(key = "TARGET")`, rather than what every call of `f` passes.
pub(crate) fn chain_arg(k: &Crate, f: &crate::model::Func, line: usize, p: &str, prev: Option<(&str, usize)>) -> String {
    let Some(a) = arg_at(f, line, p) else { return String::new() };
    if !from_param(k, f, line, &a) {
        return format!("({a})");
    }
    match prev.and_then(|(c, l)| arg_at(k.fns.get(c)?, l, &f.id)) {
        Some(v) => format!("({a} = {v})"),
        None => format!("({a})"),
    }
}

/// `g`'s first parameter that is not `self`.
fn first_param(g: &crate::model::Func) -> Option<String> {
    let inside = g.display.split_once('(')?.1;
    let first = inside.split(',').map(str::trim).find(|s| !s.is_empty() && !s.ends_with("self"))?;
    Some(first.split(':').next()?.trim().trim_start_matches("mut ").to_string())
}

/// Is `a`, an argument of the call at `line` in `g`, what `g` was given as its first
/// parameter: the parameter itself, or the variable of a loop over it (`for name in names`).
fn from_param(k: &Crate, g: &crate::model::Func, line: usize, a: &str) -> bool {
    let Some(p) = first_param(g) else { return false };
    if p == a {
        return true;
    }
    let note = crate::check::call_note(k, &g.id, line, "");
    [format!("for {a} in {p}`"), format!("for {a} in &{p}`"), format!("for {a} in {p}.iter()`"), format!("for {a} in {p}` and"), format!("for {a} in {p}.iter()` and")]
        .iter()
        .any(|l| note.contains(l.as_str()))
}

/// What the calls of `id` pass as its first argument, as written, following it up through
/// functions that pass their own first parameter on (up to three): the values, and the number
/// of calls. Only calls in `within`, when given.
/// With `conds`, each value with the condition its call runs under (`"SDKROOT" (under `if ..`)`).
fn passed_in(k: &Crate, id: &str, within: Option<&BTreeSet<String>>, conds: bool) -> (BTreeSet<String>, usize) {
    let mut vals: BTreeSet<String> = BTreeSet::new();
    let mut calls = 0;
    let mut todo = vec![(id.to_string(), 0)];
    let mut seen: BTreeSet<String> = BTreeSet::new();
    while let Some((id, depth)) = todo.pop() {
        if !seen.insert(id.clone()) {
            continue;
        }
        for g in k.fns.values().filter(|g| within.is_none_or(|w| w.contains(&g.id))) {
            for (t, l, _) in &g.calls {
                if *t != id {
                    continue;
                }
                let Some(v) = arg_at(g, *l, &id) else { continue };
                calls += 1;
                if depth < 3 && from_param(k, g, *l, &v) {
                    todo.push((g.id.clone(), depth + 1));
                } else if conds {
                    // Where it is read says most (`apple_sdk_root_inner`), then the condition.
                    let note = crate::check::call_note(k, &g.id, *l, &id);
                    let under = note.strip_prefix(" (").and_then(|c| c.strip_suffix(')')).map(|c| format!(", {c}")).unwrap_or_default();
                    vals.insert(format!("{v} (in {}{under})", g.id.trim_start_matches("crate::")));
                } else {
                    vals.insert(v);
                }
            }
        }
    }
    (vals, calls)
}

/// A list of values, at most `shown`.
fn some(vals: &BTreeSet<String>, shown: usize) -> String {
    let list: Vec<&str> = vals.iter().take(shown).map(String::as_str).collect();
    let more = if vals.len() > shown { format!(", +{} more", vals.len() - shown) } else { String::new() };
    format!("{}{more}", list.join(", "))
}

/// For `env` and `process`: the names in the code that say what is read or run. The first
/// arguments, as written, of calls reachable from `id`: to the functions with `env` that take a
/// name (`get_env("CC")`), and of `Command::new` (`"xcrun"`, or what is passed to a helper that
/// takes the program). String literals are the names; other text is built at run time.
fn names_read(k: &Crate, id: &str, e: &str, shown: usize) -> String {
    if e != "env" && e != "process" {
        return String::new();
    }
    let mut reach: BTreeSet<String> = BTreeSet::from([id.to_string()]);
    let mut todo = vec![id.to_string()];
    while let Some(g) = todo.pop() {
        for (t, _, _) in k.fns.get(&g).map(|f| f.calls.as_slice()).unwrap_or_default() {
            if reach.insert(t.clone()) {
                todo.push(t.clone());
            }
        }
    }
    let full = shown == usize::MAX;
    let per = if full { usize::MAX } else { 16 };
    let more = if full { "" } else { "; --full: every name, with the function and condition each is read in" };
    let mut lines: Vec<String> = vec![];
    if e == "env" {
        // A name of an environment variable (`"CC_FORCE_DISABLE"`).
        let var = |v: &str| {
            // Any string literal in it (`&["HTTP_PROXY", "http_proxy"]`).
            let v = v.split(" (in ").next().unwrap_or(v);
            v.split('"').skip(1).step_by(2).any(|t| {
                t.len() > 1 && t.starts_with(|c: char| c.is_ascii_uppercase() || c == '_') && t.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            })
        };
        for f in reach.iter().filter_map(|g| k.fns.get(g)) {
            let Some(p) = first_param(f) else { continue };
            // A helper that makes a command (`cmd(prog)`): it takes a program, not a name.
            let makes = f.args.iter().any(|(n, _, a)| n.ends_with("Command::new") && *a == p);
            if !f.effects.contains_key("env") || makes {
                continue;
            }
            let (vals, calls) = passed_in(k, &f.id, Some(&reach), full);
            if !vals.iter().any(|v| var(v)) {
                continue;
            }
            lines.push(format!("  - {}({p}): {}  ({calls} call{})\n", f.id.trim_start_matches("crate::"), some(&vals, per), if calls == 1 { "" } else { "s" }));
        }
        // Functions of other crates that read the environment (`Env::get_env`, `std::env::var`).
        let mut ext: BTreeMap<&str, (BTreeSet<String>, usize)> = BTreeMap::new();
        for f in reach.iter().filter_map(|g| k.fns.get(g)) {
            for (fx, p, line, _, _) in &f.ext_sites {
                if fx != "env" {
                    continue;
                }
                if let Some(a) = arg_at(f, *line, p) {
                    let x = ext.entry(p.as_str()).or_default();
                    x.0.insert(a);
                    x.1 += 1;
                }
            }
        }
        for (p, (vals, calls)) in ext {
            if vals.iter().any(|v| var(v)) {
                lines.push(format!("  - {p}: {}  ({calls} call{})\n", some(&vals, per), if calls == 1 { "" } else { "s" }));
            }
        }
        if lines.is_empty() {
            return String::new();
        }
        return format!(
            "Variable names: what calls reachable from `{id}` pass to functions that read the environment (the first argument as written; text that is not a string literal is built at run time; a snapshot of the whole environment, read later by name, is one place above{more}):\n{}",
            lines.concat()
        );
    }
    for f in reach.iter().filter_map(|g| k.fns.get(g)) {
        // The same argument at several lines of one function: one line.
        let mut at: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for (n, l, a) in &f.args {
            if n.ends_with("Command::new") {
                at.entry(a.as_str()).or_default().push(l.to_string());
            }
        }
        let file = k.rel(&f.file);
        for (a, ls) in at {
            let ls = ls.join(",");
            if ls.split(',').next().and_then(|l| l.parse().ok()).is_some_and(|l| from_param(k, f, l, a)) {
                let (vals, calls) = passed_in(k, &f.id, Some(&reach), full);
                lines.push(format!("  - {file}:{ls} in {}: {a} = {}  ({calls} call{} of it)\n", f.id.trim_start_matches("crate::"), some(&vals, per), if calls == 1 { "" } else { "s" }));
            } else {
                lines.push(format!("  - {file}:{ls} in {}: {a}\n", f.id.trim_start_matches("crate::")));
            }
        }
    }
    if lines.is_empty() {
        return String::new();
    }
    let n = lines.len();
    if lines.len() > shown {
        lines.truncate(shown);
        lines.push(format!("  ({} more; --full lists them)\n", n - shown));
    }
    format!(
        "Programs named where commands are made (`Command::new`, reachable from `{id}`; {n}; the first argument as written, and for a helper's parameter what its callers pass):\n{}",
        lines.concat()
    )
}

/// The first argument of the call of `p` at `line` in `f`, as written: `("OUT_DIR")`. When it
/// is `f`'s first parameter (`cargo_env_var_os(key)`), what `f`'s callers pass for it, through
/// up to three such functions: `(key: "TARGET", "OUT_DIR", .. at 14 calls)`.
pub(crate) fn arg_note(k: &Crate, f: &crate::model::Func, line: usize, p: &str) -> String {
    // What std reads for these is in no argument.
    match p {
        "std::env::temp_dir" => return " (TMPDIR; on Windows TMP, TEMP, USERPROFILE)".into(),
        "std::env::home_dir" => return " (HOME; on Windows USERPROFILE)".into(),
        "std::env::current_dir" => return " (the working directory, no variable)".into(),
        "std::env::current_exe" => return " (the program's own path, no variable)".into(),
        "std::env::args" | "std::env::args_os" => return " (the command line, no variable)".into(),
        _ => {}
    }
    let Some(a) = arg_at(f, line, p) else { return String::new() };
    if !from_param(k, f, line, &a) {
        return format!("({a})");
    }
    let (vals, calls) = passed_in(k, &f.id, None, false);
    if vals.is_empty() {
        return format!("({a})");
    }
    format!("({a}: {}; from {} of it in the crate)", some(&vals, 12), if calls == 1 { "the one call".to_string() } else { format!("all {calls} calls") })
}

/// For the uncertain step `i` of a chain: the declared type of the value the call is made on
/// (and, for a call in a generic function, at the call one step up), and which of the possible
/// targets that type names, with whether each has effect `e`. From a SCIP index only.
fn receiver_hint(k: &Crate, id: &str, steps: &[(String, Option<String>)], i: usize, e: &str) -> String {
    let callee_of = |h: &str| h.split(" (").next().unwrap_or(h).to_string();
    let caller_of = |j: usize| if j == 0 { id.to_string() } else { callee_of(&steps[j - 1].0) };
    let line_of = |j: usize| steps[j].1.as_deref().and_then(|s| s.rsplit(':').next()).and_then(|l| l.parse::<usize>().ok());
    let recv_at = |j: usize| -> Option<(String, String, String, String)> {
        let site = steps[j].1.clone()?;
        let f = k.fns.get(&caller_of(j))?;
        let callee = callee_of(&steps[j].0);
        let m = callee.rsplit("::").next().unwrap_or(&callee).to_string();
        let (_, h, d) = f.recv_types.get(&line_of(j)?)?.iter().find(|(mm, _, _)| *mm == m)?;
        Some((site, m, h.clone(), d.clone()))
    };
    let mut out = String::new();
    let mut decls: Vec<String> = vec![];
    for j in [Some(i), i.checked_sub(1)].into_iter().flatten() {
        if let Some((site, m, h, d)) = recv_at(j) {
            out.push_str(&format!("At {site}, `.{m}()` is called on a value that comes from `{h}`, declared `{d}`.\n"));
            decls.push(d);
        }
    }
    // The possible targets of the uncertain call, and those whose type the declarations name.
    let (Some(f), Some(line)) = (k.fns.get(&caller_of(i)), line_of(i)) else { return out };
    let targets: Vec<&String> =
        f.calls.iter().filter(|(_, l, h)| *l == line && matches!(h, Hop::OneOf(_) | Hop::Name(_) | Hop::Impl(_))).map(|(t, _, _)| t).collect();
    let words: BTreeSet<&str> = decls.iter().flat_map(|d| d.split(|c: char| !(c.is_alphanumeric() || c == '_'))).collect();
    let named: Vec<&String> = targets
        .iter()
        .copied()
        .filter(|t| {
            k.fns.get(*t).and_then(|g| g.self_ty.as_deref()).is_some_and(|ty| {
                let base = ty.split('<').next().unwrap_or(ty).trim();
                words.contains(base.rsplit("::").next().unwrap_or(base))
            })
        })
        .collect();
    if !named.is_empty() && named.len() < targets.len() {
        let has = |t: &str| k.fns.get(t).is_some_and(|g| g.effects.contains_key(e));
        let list: Vec<String> = named
            .iter()
            .map(|t| format!("`{t}` {}", if has(t) { format!("has `{e}`") } else { format!("does not have `{e}`") }))
            .collect();
        out.push_str(&format!(
            "Of the {} possible targets of that call, the declared type names: {}.{}\n",
            targets.len(),
            list.join("; "),
            if named.iter().all(|t| !has(t)) {
                " If the value is of that type, the answer is no (check that nothing on the way converts it to another type)."
            } else {
                ""
            }
        ));
    }
    out
}

/// `unknown:` in `show`: effects neither proven nor ruled out.
fn unknown_line(k: &Crate, id: &str, u: &EffectMap, out: &mut String) {
    // `e@P`: waits on a call of `P` that nothing makes (`Hole::via`).
    let keys: Vec<&String> = u.keys().filter(|e| !e.contains('@')).collect();
    if no_effects() || keys.is_empty() {
        return;
    }
    // Effects that hinge on the same calls: those are named here, so the reader can rule
    // them out without another command.
    let mut groups: BTreeMap<Vec<String>, Vec<&String>> = BTreeMap::new();
    for e in &keys {
        groups.entry(reachable_holes(k, id, &[*e])).or_default().push(*e);
    }
    out.push_str("unknown (not ruled out: a reachable call fnreach cannot follow could do it; if the calls named cannot, it is a no):\n");
    let mut many: Vec<&String> = vec![];
    let mut n_many = BTreeSet::new();
    for (holes, es) in &groups {
        if holes.is_empty() || holes.len() > UNKNOWN_SHOWN {
            many.extend(es);
            n_many.extend(holes);
            continue;
        }
        out.push_str(&format!("  {}  only through:\n", fmt_set(es)));
        for h in holes {
            out.push_str(&format!("               {h}\n"));
        }
    }
    if !many.is_empty() {
        many.sort();
        let n = if n_many.is_empty() { String::new() } else { format!("through {} kinds of call; ", n_many.len()) };
        out.push_str(&format!("  {}  ({n}--effect NAME names them)\n", fmt_set(&many)));
    }
}

/// In `show`: the calls, in what `id` reaches, of code the crate's user hands in (a closure
/// given to a builder and kept in a field). Like a closure parameter, it is not this crate's.
fn given_line(k: &Crate, id: &str, out: &mut String) {
    if no_effects() {
        return;
    }
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut todo: Vec<&str> =
        if k.fns.contains_key(id) { vec![id] } else { k.fns.values().filter(|f| k.is_descendant(&f.module, id)).map(|f| f.id.as_str()).collect() };
    let mut found: BTreeMap<(&str, &[String]), BTreeMap<String, BTreeSet<usize>>> = BTreeMap::new();
    while let Some(f) = todo.pop() {
        if !seen.insert(f) {
            continue;
        }
        let Some(func) = k.fns.get(f) else { continue };
        for (line, fld, by) in &func.given_calls {
            found.entry((fld.as_str(), by.as_slice())).or_default().entry(k.rel(&func.file)).or_default().insert(*line);
        }
        todo.extend(func.callees.keys().map(String::as_str));
    }
    if found.is_empty() {
        return;
    }
    out.push_str("runs code its caller hands in (what that code does is counted where it is written, not here):\n");
    for ((fld, by), files) in found.iter().take(8) {
        let by: Vec<String> = by.iter().take(4).map(|p| format!("`{}`", p.trim_start_matches("crate::"))).collect();
        let sites: Vec<String> =
            files.iter().map(|(f, ls)| format!("{f}:{}", ls.iter().take(6).map(|l| l.to_string()).collect::<Vec<_>>().join(","))).collect();
        out.push_str(&format!("  the function kept in the field `{fld}`, given to {}  (called at {})\n", by.join(", "), sites.join("; ")));
    }
    if found.len() > 8 {
        out.push_str(&format!("  ({} more fields)\n", found.len() - 8));
    }
}

/// Kinds of call `show` names under an unknown effect before it only counts them.
const UNKNOWN_SHOWN: usize = 6;

/// The calls reachable from `id` that fnreach cannot follow and that keep one of the effects
/// `keys` from being ruled out: one line per kind of call, with where it is made.
fn reachable_holes(k: &Crate, id: &str, keys: &[&String]) -> Vec<String> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut todo: Vec<&str> =
        if k.fns.contains_key(id) { vec![id] } else { k.fns.values().filter(|f| k.is_descendant(&f.module, id)).map(|f| f.id.as_str()).collect() };
    let mut found: BTreeMap<String, BTreeMap<String, BTreeSet<usize>>> = BTreeMap::new();
    while let Some(f) = todo.pop() {
        if !seen.insert(f) {
            continue;
        }
        let Some(func) = k.fns.get(f) else { continue };
        if !keys.iter().any(|e| func.unknown.contains_key(*e)) {
            continue;
        }
        let file = k.rel(&func.file);
        for h in func.holes.iter().filter(|h| h.via.is_empty() && keys.iter().any(|e| h.fx.contains(*e))) {
            found.entry(h.what.clone()).or_default().entry(file.clone()).or_default().insert(h.line);
        }
        for e in keys {
            if let Some(Reason::Extern { path, line, .. }) = func.unknown.get(*e) {
                found.entry(format!("`{path}`, whose own answer is unknown")).or_default().entry(file.clone()).or_default().insert(*line);
            }
        }
        todo.extend(func.callees.keys().map(String::as_str));
    }
    found
        .into_iter()
        .map(|(what, files)| {
            let n: usize = files.values().map(|l| l.len()).sum();
            let mut sites: Vec<String> = vec![];
            let mut left = 6;
            for (file, lines) in &files {
                if left == 0 {
                    break;
                }
                let ls: Vec<String> = lines.iter().take(left).map(|l| l.to_string()).collect();
                left -= ls.len();
                sites.push(format!("{file}:{}", ls.join(",")));
            }
            let more = if n > 6 { format!("; {} more", n - 6) } else { String::new() };
            format!("{what}  ({}{more})", sites.join("; "))
        })
        .collect()
}

/// `FILE:LINE  in FN: WHAT` lines: those that differ only in the line become one, with the
/// lines listed (`src/stack.rs:146,191,214  in ..`).
fn merge_sites(v: Vec<String>) -> Vec<String> {
    let mut order: Vec<(String, String)> = vec![];
    let mut lines: BTreeMap<(String, String), Vec<String>> = BTreeMap::new();
    for s in v {
        let split = s.split_once("  in ").and_then(|(at, rest)| at.rsplit_once(':').map(|(file, line)| (file.to_string(), line.to_string(), rest.to_string())));
        let Some((file, line, rest)) = split else {
            order.push((s, String::new()));
            continue;
        };
        let key = (file, rest);
        if !lines.contains_key(&key) {
            order.push(key.clone());
        }
        lines.entry(key).or_default().push(line);
    }
    order
        .into_iter()
        .map(|key| match lines.get(&key) {
            Some(ls) => format!("{}:{}  in {}", key.0, ls.join(","), key.1),
            None => key.0,
        })
        .collect()
}

/// The answer when `id` has no chain to `e` but calls fnreach cannot follow could lead to it:
/// neither yes nor no, with those calls.
fn unknown_effect(k: &Crate, id: &str, e: &str) -> String {
    let mut out = format!(
        "{id}: unknown, `{e}` is neither proven nor ruled out. No call chain fnreach can follow does `{e}`, \
         but calls it cannot follow are reachable, and they could. One of them (each call with its site):\n"
    );
    let mut cache = BTreeMap::new();
    for (i, (h, site)) in unknown_steps(k, id, e).iter().enumerate() {
        match site {
            Some(s) => out.push_str(&format!("  {:>2}. {h}   (called at {s}{})\n", i + 1, site_code(k, &mut cache, s))),
            None => out.push_str(&format!("  {:>2}. {h}\n", i + 1)),
        }
    }
    // Every such call that is reachable: holes in this crate, and calls into a dependency
    // whose own answer is unknown.
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut todo: Vec<&str> =
        if k.fns.contains_key(id) { vec![id] } else { k.fns.values().filter(|f| k.is_descendant(&f.module, id)).map(|f| f.id.as_str()).collect() };
    let mut found: Vec<String> = vec![];
    while let Some(f) = todo.pop() {
        if !seen.insert(f) {
            continue;
        }
        let Some(func) = k.fns.get(f) else { continue };
        if !func.unknown.contains_key(e) {
            continue;
        }
        let at = |l: usize| format!("{}:{l}", k.rel(&func.file));
        for h in func.holes.iter().filter(|h| h.fx.contains(e) && h.via.is_empty()) {
            found.push(format!("{}  in {}: {}", at(h.line), f.trim_start_matches("crate::"), h.what));
        }
        if let Some(Reason::Extern { path, line, .. }) = func.unknown.get(e) {
            found.push(format!("{}  in {}: `{path}`, whose own answer is unknown", at(*line), f.trim_start_matches("crate::")));
        }
        todo.extend(func.callees.keys().map(String::as_str));
    }
    found.sort();
    found.dedup();
    let found = merge_sites(found);
    out.push_str(&format!("Reachable calls fnreach cannot follow that could do `{e}` ({}):\n", found.len()));
    for x in found.iter().take(ENTRIES_SHOWN) {
        out.push_str(&format!("  - {x}\n"));
    }
    if found.len() > ENTRIES_SHOWN {
        out.push_str(&format!("  ({} more)\n", found.len() - ENTRIES_SHOWN));
    }
    out.push_str(&format!("If none of these can do `{e}` (read each call and find what it runs), the answer is no.\n"));
    out
}

/// What a "no" assumes: the parts of a program fnreach does not see.
pub const NO_ASSUMES: &str = "A proof, assuming: std, FFI and `*-sys` functions do only what the effect rules say; \
macros do nothing beyond the arguments fnreach parses; calls std or a library makes back into this crate \
(`Display` in `format!`, a callback a library keeps) are not followed; and a method call on a value of \
unknown type does at most what the methods of that name do (for a name like `clone` or `iter`, those of this crate).";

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
        dynamic += func.calls.iter().filter(|(_, _, h)| matches!(h, Hop::OneOf(_) | Hop::Name(_))).count();
        todo.extend(func.callees.keys().map(String::as_str));
    }
    format!(
        "{id}: no `{e}`. fnreach followed every call from it: {} functions of this crate are reachable, \
         and none of them does `{e}`, directly or through a call into another crate that the effect \
         rules cover, and every call on the way was followed.{} Its effects are {} (what it can \
         cause through what it calls; what its callers do is not part of it).\n{NO_ASSUMES}\n",
        seen.len(),
        if dynamic > 0 {
            format!(" {dynamic} of the calls on the way can run one of several functions (trait objects, generics); every possible target was followed.")
        } else {
            String::new()
        },
        fmt_set(have)
    ) + &closure_params(k, id, e)
}

/// For a function that takes a closure or function value: that what it does is not part of
/// the answer (a closure this function makes and passes on is).
fn closure_params(k: &Crate, id: &str, e: &str) -> String {
    let Some(f) = k.fns.get(id) else { return String::new() };
    let d = f.display.replace(' ', "");
    if !["Fn(", "FnMut(", "FnOnce(", "fn("].iter().any(|t| d.contains(t)) {
        return String::new();
    }
    format!(
        "It takes a closure or function as an argument: what that one does is up to each caller and \
         is not part of this answer. A caller that passes one doing `{e}` has `{e}` itself.\n"
    )
}

/// `show` for a function of a dependency: what its summary says (its effects and one chain
/// each), as `show` does for this crate's functions.
pub fn show_ext(ext: &crate::analyze::Extern, id: &str, effect: Option<&str>) -> String {
    let fx = &ext[id];
    let own = if ext.contains_key(&format!("at {id}")) { "" } else { ", not its own calls" };
    let mut out = format!(
        "{id}: a function of a dependency. From its summary: its effects with one chain each{own} \
         (`path` and `callers` work on this crate's calls into it).\n"
    );
    // A crate of the workspace: where it is, and where it errors or warns.
    let file = ext.get(&format!("at {id}")).and_then(|v| v.first()).map(|(f, l, _)| (f.clone(), l.clone()));
    if let Some((f, l)) = &file {
        out.push_str(&format!("defined at {f}:{l}\n"));
    }
    if effect.is_none() {
        if let Some(v) = ext.get(&format!("exits {id}")) {
            let all: Vec<(usize, String, String, String)> = v
                .iter()
                .map(|(l, t, _)| {
                    let mut it = t.split('\u{1f}').map(str::to_string);
                    (l.parse().unwrap_or(0), it.next().unwrap_or_default(), it.next().unwrap_or_default(), it.next().unwrap_or_default())
                })
                .collect();
            out.push_str(&exits_text(&all, file.as_ref().map_or("", |(f, _)| f.as_str()), true));
        }
        if let Some(v) = ext.get(&format!("callees {id}")) {
            let mut v: Vec<&(String, String, bool)> = v.iter().collect();
            v.sort_by_key(|(_, ls, _)| ls.split(',').next().and_then(|l| l.parse::<usize>().ok()).unwrap_or(0));
            out.push_str(&format!("calls in its crate ({}, by line; `fnreach show PATH` for each):\n", v.len()));
            for (c, ls, _) in v {
                let all = ext_exits_deep(ext, c);
                let x = if all.is_empty() { String::new() } else { format!("  (errors and warnings in it and below: {})", all.len()) };
                out.push_str(&format!("  {c}  at {ls}{x}\n"));
                for e in &all {
                    out.push_str(&format!("    {e}\n"));
                }
            }
        }
    }
    let shown = |e: &str| fx.iter().filter(|(x, _, _)| x == e).map(|(_, c, u)| (c.clone(), *u)).next();
    if let Some(e) = effect {
        let places: Vec<String> = ext
            .get(&format!("places {id}"))
            .into_iter()
            .flatten()
            .filter(|(x, _, _)| x == e)
            .map(|(_, p, u)| format!("  - {}{p}\n", if *u { "maybe reached: " } else { "" }))
            .collect();
        if !places.is_empty() {
            out.push_str(&format!("Distinct places where it does `{e}` (certain ones first):\n{}", places.concat()));
        }
        match (shown(e), shown(&format!("?{e}"))) {
            (Some((c, false)), _) => out.push_str(&format!("yes, {e}: {c}\n")),
            (Some((c, true)), _) => out.push_str(&format!("not certain, `{e}` is possible but unproven: {c}\n")),
            (None, Some((c, _))) => out.push_str(&format!(
                "unknown, `{e}` is neither proven nor ruled out: it reaches a call fnreach cannot follow: {c}\n"
            )),
            (None, None) => out.push_str(&format!(
                "no `{e}`: its summary has every effect of what it reaches, and not this one.\n{NO_ASSUMES}\n"
            )),
        }
        return out;
    }
    let kinds = |unknown: bool, unsure: bool| -> Vec<&str> {
        fx.iter()
            .filter(|(x, _, u)| x.starts_with('?') == unknown && !x.contains('@') && (unknown || *u == unsure))
            .map(|(x, _, _)| x.trim_start_matches('?'))
            .collect()
    };
    out.push_str(&format!("effects: {}\n", fmt_set(&kinds(false, false))));
    for (name, v) in [("possible", kinds(false, true)), ("unknown", kinds(true, false))] {
        if !v.is_empty() {
            out.push_str(&format!("{name}: {}\n", fmt_set(&v)));
        }
    }
    for (x, c, u) in fx.iter().filter(|(x, _, _)| !x.starts_with('?')) {
        out.push_str(&format!("  {x}{}: {c}\n", if *u { " (possible)" } else { "" }));
    }
    if let Some(ps) = ext.get(&format!("places {id}")) {
        out.push_str("Distinct places where it does them (certain ones first):\n");
        for (x, p, u) in ps {
            out.push_str(&format!("  {x}: {}{p}\n", if *u { "maybe reached: " } else { "" }));
        }
    }
    out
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
