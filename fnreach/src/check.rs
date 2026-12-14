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
            out.push(issue(path, Error, "missing", "module declared in spec does not exist (try `fnreach scaffold`)".into()));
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
                    let mut i = issue(&id, Warning, "stale", format!("spec of {parent} changed since this node was reviewed (`fnreach ack {id}`)"));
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

/// What to know about the call of `callee` at `line` of `caller` beyond that it is made: the
/// innermost condition it runs under, and, for a closure, that it may run later and elsewhere.
pub fn call_note(k: &Crate, caller: &str, line: usize, callee: &str) -> String {
    let mut out = String::new();
    let Some(f) = k.fns.get(caller) else { return out };
    if k.fns.get(callee).is_some_and(|g| g.is_static) {
        out.push_str(" (the static's initializer: it runs the first time the static is used)");
    }
    if let Some(g) = k.fns.get(callee).filter(|g| g.owner.is_some() && g.line == line) {
        // The closure is made here; when its body runs depends on where it goes.
        match &g.sink {
            Some(Sink::Struct(segs)) => out.push_str(&format!(
                " (a closure stored in a `{}` value: it runs when that value calls it, not here)",
                segs.join("::")
            )),
            Some(Sink::Assign(_)) => out.push_str(" (a closure stored here: it runs when it is called later, not here)"),
            Some(Sink::Call { at, .. }) => {
                let name = f
                    .method_calls
                    .iter()
                    .find(|(_, l, c, _)| (*l, *c) == *at)
                    .map(|(m, _, _, _)| m.clone())
                    .or_else(|| f.refs.iter().find(|(_, l, c)| (*l, *c) == *at).map(|(s, _, _)| s.join("::")));
                let last = name.as_deref().map(|n| n.rsplit("::").next().unwrap_or(n));
                let now = last.is_some_and(|l| crate::parse::ELEM_CLOSURE_METHODS.contains(&l) || IMMEDIATE_CLOSURE_FNS.contains(&l));
                match (name.as_deref(), now) {
                    // `thread::spawn`, `Builder::spawn`, `Scope::spawn`: on a new thread (or task), always.
                    (Some(n), false) if last == Some("spawn") => {
                        out.push_str(&format!(" (a closure passed to `{n}`: it runs on a new thread or task)"))
                    }
                    // A function of this crate that calls the function values it is given
                    // (`f(path)`): it runs there.
                    (Some(n), false)
                        if {
                            let mut same = k.fns.values().filter(|g| g.owner.is_none() && g.id.rsplit("::").next() == last);
                            let first = same.next();
                            first.is_some_and(|g| !g.fn_calls.is_empty()) && same.all(|g| !g.fn_calls.is_empty())
                        } =>
                    {
                        out.push_str(&format!(" (a closure passed to `{n}`, which calls the function it is given)"))
                    }
                    (Some(n), false) => out.push_str(&format!(" (a closure passed to `{n}`: it runs when and if `{n}` calls it)")),
                    _ => {}
                }
            }
            None => {}
        }
    }
    // Calls are known by line here: where a line has calls under different conditions, none
    // is named.
    let on_line: std::collections::BTreeSet<&String> = f.conds.range((line, 0)..(line + 1, 0)).map(|(_, c)| c).collect();
    if let (Some(c), 1) = (on_line.first(), on_line.len()) {
        out.push_str(&format!(" (under `{c}`)"));
    }
    out
}

/// Functions and methods that call the closure they are given before they return.
/// What `call_note` says of a closure that may run later or never: not a certain step.
pub fn runs_later(note: &str) -> bool {
    note.contains(": it runs when")
}

const IMMEDIATE_CLOSURE_FNS: &[&str] = &[
    "unwrap_or_else", "or_else", "map_err", "ok_or_else", "get_or_insert_with", "or_insert_with", "then",
    "with", "with_context", "context", "scope", "catch_unwind", "try_with", "unwrap_or_else_default",
    "get_or_init", "get_or_try_init", "map_or_else", "fold", "try_fold", "reduce", "for_each", "retain_mut",
    "extract_if", "dedup_by_key", "sort_by_cached_key", "is_none_or", "zip_with", "chunk_by", "split",
    "splitn", "rsplit", "trim_matches", "trim_start_matches", "trim_end_matches", "matches", "replace",
    "in_scope", "with_borrow", "with_borrow_mut", "with_subscriber", "try_borrow_with", "borrow_with",
    "get_or_try_insert_with", "or_try_insert_with", "or_insert_with_key", "get_or_insert_with_key",
];

/// The hops of `witness`, each with the call site that leads to it (`file:line` in the
/// previous hop's function), where there is one.
pub fn witness_steps(k: &Crate, node: &str, effect: &str) -> Vec<(String, Option<String>)> {
    steps_in(k, node, effect, false)
}

/// Like `witness_steps`, for an effect that is unknown (see `Func::unknown`): the chain to the
/// call fnreach could not follow.
pub fn unknown_steps(k: &Crate, node: &str, effect: &str) -> Vec<(String, Option<String>)> {
    steps_in(k, node, effect, true)
}

pub fn unknown_witness(k: &Crate, node: &str, effect: &str) -> String {
    unknown_steps(k, node, effect).into_iter().map(|(h, _)| h).collect::<Vec<_>>().join(" -> ")
}

fn steps_in(k: &Crate, node: &str, effect: &str, unknown: bool) -> Vec<(String, Option<String>)> {
    let mut hops: Vec<(String, Option<String>)> = vec![];
    let site = |cur: &str, line: usize| k.fns.get(cur).map(|f| format!("{}:{line}", k.rel(&f.file)));
    let mut cur = node.to_string();
    // The call that led to `cur`: its caller and line.
    let mut prev_call: Option<(String, usize)> = None;
    let mut seen: std::collections::BTreeSet<(bool, String)> = std::collections::BTreeSet::new();
    // After a call, `cur` is a function, even where a module has the same path (`fn config`
    // next to `mod config`).
    let mut called = false;
    for _ in 0..64 {
        if !seen.insert((called, cur.clone())) {
            // Each witness is chosen so that its chain ends; this only guards the output.
            hops.push((format!("(back to `{cur}`: the chain loops here)"), None));
            break;
        }
        let reasons = match (called, k.fns.get(&cur)) {
            (true, Some(f)) => Some(if unknown { &f.unknown } else { &f.effects }),
            _ if unknown => k.unknown_of(&cur),
            _ => k.effects_of(&cur),
        };
        match reasons.and_then(|m| m.get(effect)).cloned() {
            Some(Reason::Child { node }) => {
                hops.push((node.clone(), None));
                cur = node;
                called = false;
            }
            Some(Reason::Via { callee, hop, line }) => {
                let mut h = match hop {
                    Hop::Call => callee.clone(),
                    Hop::OneOf(n) => {
                        // The same function defined more than once (`#[cfg(feature = "color")]` and
                        // `#[cfg(not(..))]`): the build decides, not the value's type.
                        let base = callee.split('#').next().unwrap_or(&callee);
                        let defs = k.fns.keys().filter(|id| *id == base || id.strip_prefix(base).is_some_and(|r| r.starts_with('#'))).count();
                        if defs == n {
                            let c = k.fns.get(&callee).map(|g| crate::render::cfg_note(k, g)).unwrap_or_default();
                            if c.is_empty() {
                                format!("{callee} (one of {n} definitions of it, possible targets: `#[cfg]` variants, which the build picks, or impls for different type parameters)")
                            } else {
                                format!("{callee}{c} (one of {n} definitions of it: the build picks by `#[cfg]`)")
                            }
                        } else {
format!("{callee}{} (one of {n} possible targets in this crate)", k.fns.get(&callee).map(|g| crate::render::cfg_note(k, g)).unwrap_or_default())
                        }
                    }
                    Hop::Name(n) => format!(
                        "{callee} (linked by name only: the type `.{}()` is called on is not known{})",
                        callee.rsplit("::").next().unwrap_or(&callee),
                        if n > 1 { format!("; one of {n} methods of that name") } else { String::new() }
                    ),
                    Hop::Drop => format!("{callee} (if the value is dropped here)"),
                    Hop::Value => format!("{callee} (a callback handed to C code here, not called: C code may call it later)"),
                    Hop::Ptr(1) => format!("{callee} (a call of a function value: the only function of this crate kept as a value with its type)"),
                    Hop::Ptr(n) => format!("{callee} (a call of a function value: one of the {n} functions of this crate kept as values with its type)"),
                    Hop::Impl(n) => format!(
                        "{callee} (an implementation in this crate of a trait from elsewhere: the type the method is called on is not known{})",
                        if n > 1 { format!("; one of {n} implementations") } else { String::new() }
                    ),
                };
                h.push_str(&call_note(k, &cur, line, &callee));
                hops.push((h, site(&cur, line)));
                prev_call = Some((cur.clone(), line));
                cur = callee;
                called = true;
            }
            Some(Reason::Extern { path, line, chain }) => {
                let file = k.fns.get(&cur).map(|f| k.rel(&f.file)).unwrap_or_default();
                // With its argument as written: `std::process::exit(self.exit_code())`.
                let prev = prev_call.as_ref().map(|(c, l)| (c.as_str(), *l));
                let arg = k.fns.get(&cur).map(|f| crate::render::chain_arg(k, f, line, &path, prev)).unwrap_or_default();
                hops.push((format!("{path}{arg} at {file}:{line}{}", call_note(k, &cur, line, "")), None));
                if !chain.is_empty() {
                    hops.push((chain, None));
                }
                break;
            }
            Some(Reason::Direct { source, line }) => {
                let file = k.fns.get(&cur).map(|f| k.rel(&f.file)).unwrap_or_default();
                let prev = prev_call.as_ref().map(|(c, l)| (c.as_str(), *l));
                let arg = k.fns.get(&cur).map(|f| crate::render::chain_arg(k, f, line, &source, prev)).unwrap_or_default();
                hops.push((format!("{source}{arg} at {file}:{line}{}", call_note(k, &cur, line, "")), None));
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
