//! Text views meant to be read by an LLM (or a person): the zoomable tree and
//! a detailed view of one node. Plus a JSON dump for tools.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::json;

use crate::check::{fmt_set, witness, Issue, Severity};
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

pub fn show(k: &Crate, spec: &Spec, issues: &[Issue], id: &str) -> Result<String, String> {
    let mut out = String::new();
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
        out.push_str("effects (derived, with witness):\n");
        effect_lines(k, id, &m.effects, &m.unsure, &mut out);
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
        out.push_str("effects (derived, with witness):\n");
        effect_lines(k, id, &f.effects, &f.unsure, &mut out);
        if !f.errors.is_empty() {
            out.push_str(&format!("errors:    {}\n", fmt_set(&f.errors.iter().collect::<Vec<_>>())));
        }
        let callees: Vec<&str> = f.callees.keys().map(String::as_str).collect();
        let callers: Vec<&str> = k.fns.values().filter(|g| g.callees.contains_key(id)).map(|g| g.id.as_str()).collect();
        out.push_str(&format!("calls:     {}\n", if callees.is_empty() { "-".into() } else { callees.join(", ") }));
        out.push_str(&format!("called by: {}\n", if callers.is_empty() { "-".into() } else { callers.join(", ") }));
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

fn effect_lines(k: &Crate, id: &str, effects: &EffectMap, unsure: &BTreeSet<String>, out: &mut String) {
    for e in effects.keys() {
        let label = if unsure.contains(e) { format!("{e}?") } else { e.clone() };
        out.push_str(&format!("  {label:<10} {}\n", witness(k, id, e)));
    }
    if !unsure.is_empty() {
        out.push_str(&format!("  ({UNSURE_NOTE})\n"));
    }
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
