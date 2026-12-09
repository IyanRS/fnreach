//! Compare the top-down spec with the bottom-up facts, and report review
//! state (stale nodes, stale docs) from the lock file.

use crate::hash::hash_str;
use crate::lock::{parent_spec_hash, Lock};
use crate::model::*;
use crate::spec::{covers, parse_iface, spec_diff, IfaceItem, Spec};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone)]
pub struct Issue {
    pub node: String,
    pub severity: Severity,
    pub kind: &'static str,
    pub msg: String,
    pub detail: Vec<String>,
}

fn issue(node: &str, severity: Severity, kind: &'static str, msg: String) -> Issue {
    Issue { node: node.to_string(), severity, kind, msg, detail: vec![] }
}

pub fn check(k: &Crate, spec: &Spec, lock: Option<&Lock>) -> Vec<Issue> {
    use Severity::*;
    let mut out = vec![];

    for (path, ns) in &spec.nodes {
        // Design-level: a child may not be allowed more than its ancestors.
        if let Some(allowed) = &ns.effects {
            if let Some((anc, anc_allowed)) = nearest_constraint(spec, path) {
                for e in allowed.iter().filter(|e| !covers(anc_allowed, e)) {
                    out.push(issue(path, Error, "design", format!("spec allows `{e}` but ancestor {anc} does not")));
                }
            }
        }
        let parsed: Vec<IfaceItem> = ns
            .interface
            .iter()
            .filter_map(|s| match parse_iface(s) {
                Ok(i) => Some(i),
                Err(e) => {
                    out.push(issue(path, Error, "spec", e));
                    None
                }
            })
            .collect();

        let Some(m) = k.modules.get(path) else {
            out.push(issue(path, Error, "missing", "module declared in spec does not exist (try `fxmap scaffold`)".into()));
            continue;
        };

        // Effects: derived (transitive) effects must be covered by the contract.
        if let Some(allowed) = &ns.effects {
            for e in m.effects.keys().filter(|e| !covers(allowed, e)) {
                let mut i = issue(path, Error, "effect", format!("has effect `{e}`, spec allows {}", fmt_set(allowed)));
                i.detail.push(format!("witness: {}", witness(k, path, e)));
                out.push(i);
            }
        }

        // Interface: every declared item exists, is public, and matches.
        for item in &parsed {
            match item {
                IfaceItem::Type { kind, name, src } => match m.types.iter().find(|t| &t.name == name) {
                    None => out.push(issue(path, Error, "missing", format!("`{src}` not implemented"))),
                    Some(t) if &t.kind != kind => {
                        out.push(issue(path, Error, "interface", format!("`{name}` is a {} but spec says {kind}", t.kind)))
                    }
                    Some(t) if !t.is_pub => out.push(issue(path, Error, "interface", format!("`{name}` should be pub"))),
                    _ => {}
                },
                IfaceItem::Fn { name, norm, src, .. } => match k.fns.get(&format!("{path}::{name}")) {
                    None => out.push(issue(path, Error, "missing", format!("`{src}` not implemented"))),
                    Some(f) => {
                        if !f.is_pub {
                            out.push(issue(&f.id, Error, "interface", "declared in spec but not pub".into()));
                        }
                        if &f.sig_norm != norm {
                            let mut i = issue(&f.id, Error, "interface", "signature differs from spec".into());
                            i.detail.push(format!("spec: {src}"));
                            i.detail.push(format!("code: {}", f.display));
                            out.push(i);
                        }
                    }
                },
            }
        }
        if !ns.interface.is_empty() {
            for t in m.types.iter().filter(|t| t.is_pub) {
                if !parsed.iter().any(|i| i.name() == t.name) {
                    out.push(issue(path, Warning, "undeclared", format!("pub {} {} is not in the spec interface", t.kind, t.name)));
                }
            }
            for f in m.fns.iter().map(|f| &k.fns[f]).filter(|f| f.is_pub && f.trait_impl.is_none()) {
                if !parsed.iter().any(|i| i.name() == f.name) {
                    out.push(issue(&f.id, Warning, "undeclared", "pub but not in the spec interface".into()));
                }
            }
        }
    }

    for f in k.fns.values().filter(|f| f.todo) {
        out.push(issue(&f.id, Info, "todo", "body is todo!()/unimplemented!()".into()));
    }

    if let Some(lock) = lock {
        for (id, _) in k.tree_order() {
            let Some(ln) = lock.nodes.get(&id) else { continue };
            let cur = parent_spec_hash(k, spec, &id);
            if ln.parent_spec != cur {
                let parent = k.parent_of(&id).unwrap_or_default();
                let old = ln.parent_spec.as_ref().and_then(|h| lock.specs.get(h)).cloned().unwrap_or_default();
                let new = spec.nodes.get(&parent).cloned().unwrap_or_default();
                let changes = spec_diff(&old, &new);
                // Additions to the interface and newly allowed effects don't
                // invalidate what already exists (new items show up as
                // missing instead). Anything else changes the "what" for
                // existing children.
                let compatible = changes.iter().all(|c| c.starts_with("interface: +") || c.starts_with("effects: +"));
                if !compatible {
                    let mut i = issue(&id, Warning, "stale", format!("spec of {parent} changed since this node was reviewed (`fxmap ack {id}`)"));
                    i.detail = changes;
                    out.push(i);
                }
            }
            if let Some(f) = k.fns.get(&id) {
                let facts = k.facts(&id).unwrap();
                if !f.doc.is_empty()
                    && ln.doc.as_deref() == Some(hash_str(&f.doc).as_str())
                    && ln.doc_facts.as_deref() != Some(facts.summary_hash().as_str())
                {
                    out.push(issue(&id, Warning, "doc-stale", "summary facts changed but the doc comment did not".into()));
                }
            }
        }
    }

    out.sort_by(|a, b| (a.severity, &a.node).cmp(&(b.severity, &b.node)));
    out
}

/// The closest strict ancestor spec that constrains effects.
fn nearest_constraint<'a>(spec: &'a Spec, path: &str) -> Option<(&'a str, &'a Vec<String>)> {
    let mut cur = parent_path(path);
    while let Some(p) = cur {
        if let Some((k, ns)) = spec.nodes.get_key_value(p) {
            if let Some(e) = &ns.effects {
                return Some((k.as_str(), e));
            }
        }
        cur = parent_path(p);
    }
    None
}

/// Follow the recorded reasons from `node` down to where `effect` happens.
pub fn witness(k: &Crate, node: &str, effect: &str) -> String {
    witness_hops(k, node, effect).join(" -> ")
}

/// The hops of `witness`, one per element; the last is where the effect happens.
pub fn witness_hops(k: &Crate, node: &str, effect: &str) -> Vec<String> {
    witness_steps(k, node, effect).into_iter().map(|(h, _)| h).collect()
}

/// The hops of `witness`, each with the call site that leads to it (`file:line` in the
/// previous hop's function), where there is one.
pub fn witness_steps(k: &Crate, node: &str, effect: &str) -> Vec<(String, Option<String>)> {
    let mut hops: Vec<(String, Option<String>)> = vec![];
    let site = |cur: &str, line: usize| k.fns.get(cur).map(|f| format!("{}:{line}", k.rel(&f.file)));
    let mut cur = node.to_string();
    for _ in 0..64 {
        match k.effects_of(&cur).and_then(|m| m.get(effect)).cloned() {
            Some(Reason::Child { node }) => {
                hops.push((node.clone(), None));
                cur = node;
            }
            Some(Reason::Via { callee, hop, line }) => {
                let h = match hop {
                    Hop::Call => callee.clone(),
                    Hop::OneOf(n) => format!("{callee} (one of {n} possible targets)"),
                    Hop::Drop => format!("{callee} (if the value is dropped here)"),
                };
                hops.push((h, site(&cur, line)));
                cur = callee;
            }
            Some(Reason::Extern { path, line, chain }) => {
                let file = k.fns.get(&cur).map(|f| k.rel(&f.file)).unwrap_or_default();
                hops.push((format!("{path} at {file}:{line}"), None));
                if !chain.is_empty() {
                    hops.push((chain, None));
                }
                break;
            }
            Some(Reason::Direct { source, line }) => {
                let file = k.fns.get(&cur).map(|f| k.rel(&f.file)).unwrap_or_default();
                hops.push((format!("{source} at {file}:{line}"), None));
                break;
            }
            None => break,
        }
    }
    hops
}

pub fn fmt_set<S: AsRef<str>>(items: &[S]) -> String {
    format!("{{{}}}", items.iter().map(|s| s.as_ref()).collect::<Vec<_>>().join(", "))
}
