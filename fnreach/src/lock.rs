//! `fnreach.lock.json`: the last accepted summary of every node, plus review
//! state (which version of the parent's spec each node was last checked
//! against, and which facts each doc comment was written against).
//! It's plain JSON so a code review can see architecture-level changes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::hash::hash_str;
use crate::model::*;
use crate::spec::{NodeSpec, Spec};

pub const LOCK_FILE: &str = "fnreach.lock.json";
/// The lock's names under the tool's earlier names; read and kept when one is the one present.
pub const OLD_LOCK_FILES: [&str; 2] = ["fxmap.lock.json", "lod.lock.json"];

fn lock_path(root: &Path) -> std::path::PathBuf {
    let p = root.join(LOCK_FILE);
    if p.exists() {
        return p;
    }
    OLD_LOCK_FILES.iter().map(|n| root.join(n)).find(|o| o.exists()).unwrap_or(p)
}

#[derive(Default, Serialize, Deserialize)]
pub struct Lock {
    /// Spec versions by hash, kept while some node still refers to them, so a
    /// stale node can be shown exactly what changed above it.
    #[serde(default)]
    pub specs: BTreeMap<String, NodeSpec>,
    #[serde(default)]
    pub nodes: BTreeMap<String, LockNode>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct LockNode {
    pub facts: Facts,
    /// Hash of the parent's spec when this node was last reviewed (None: no spec).
    #[serde(default)]
    pub parent_spec: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc: Option<String>,
    /// Summary hash the doc comment was written against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doc_facts: Option<String>,
}

pub fn load_lock(root: &Path) -> Result<Option<Lock>, String> {
    let p = lock_path(root);
    if !p.exists() {
        return Ok(None);
    }
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    serde_json::from_str(&text).map(Some).map_err(|e| format!("{}: {e}", p.display()))
}

pub fn save_lock(root: &Path, lock: &mut Lock, spec: &Spec) -> Result<(), String> {
    let mut keep: BTreeSet<String> = lock.nodes.values().filter_map(|n| n.parent_spec.clone()).collect();
    for s in spec.nodes.values() {
        let h = s.hash();
        lock.specs.entry(h.clone()).or_insert_with(|| s.clone());
        keep.insert(h);
    }
    lock.specs.retain(|h, _| keep.contains(h));
    let text = serde_json::to_string_pretty(lock).map_err(|e| e.to_string())?;
    let p = lock_path(root);
    std::fs::write(&p, text + "\n").map_err(|e| format!("{}: {e}", p.display()))
}

pub fn parent_spec_hash(k: &Crate, spec: &Spec, id: &str) -> Option<String> {
    k.parent_of(id).and_then(|p| spec.nodes.get(&p)).map(NodeSpec::hash)
}

/// Accept the current facts of every node. Review state is kept; nodes seen
/// for the first time count as reviewed against the current parent spec.
pub fn snapshot(k: &Crate, spec: &Spec, old: Option<Lock>) -> Lock {
    let old = old.unwrap_or_default();
    let mut nodes = BTreeMap::new();
    for (id, _) in k.tree_order() {
        let facts = k.facts(&id).unwrap();
        let prev = old.nodes.get(&id);
        let parent_spec = match prev {
            Some(p) => p.parent_spec.clone(),
            None => parent_spec_hash(k, spec, &id),
        };
        let (doc, doc_facts) = doc_state(k, &id, &facts, prev);
        nodes.insert(id, LockNode { facts, parent_spec, doc, doc_facts });
    }
    Lock { specs: old.specs, nodes }
}

fn doc_state(k: &Crate, id: &str, facts: &Facts, prev: Option<&LockNode>) -> (Option<String>, Option<String>) {
    let Some(f) = k.fns.get(id) else { return (None, None) };
    if f.doc.is_empty() {
        return (None, None);
    }
    let dh = hash_str(&f.doc);
    match prev {
        // Doc unchanged: keep the facts it was written against.
        Some(p) if p.doc.as_deref() == Some(dh.as_str()) => (Some(dh), p.doc_facts.clone()),
        // New or edited doc: it describes the current facts.
        _ => (Some(dh), Some(facts.summary_hash())),
    }
}

/// Mark nodes as reviewed against their parent's current spec (and their doc
/// as still accurate).
pub fn ack(k: &Crate, spec: &Spec, lock: &mut Lock, ids: &[String]) {
    for id in ids {
        let facts = k.facts(id).unwrap();
        let ps = parent_spec_hash(k, spec, id);
        let summary = facts.summary_hash();
        let doc = k.fns.get(id).filter(|f| !f.doc.is_empty()).map(|f| hash_str(&f.doc));
        let entry = lock.nodes.entry(id.clone()).or_insert_with(|| LockNode {
            facts: facts.clone(),
            parent_spec: ps.clone(),
            doc: None,
            doc_facts: None,
        });
        entry.parent_spec = ps;
        entry.doc_facts = doc.as_ref().map(|_| summary);
        entry.doc = doc;
    }
}

pub enum Change {
    Same,
    New,
    BodyOnly,
    Summary(Vec<String>),
}

pub fn compare(old: &Facts, new: &Facts) -> Change {
    let mut d = vec![];
    let list = |name: &str, o: &[String], n: &[String], d: &mut Vec<String>| {
        for x in n.iter().filter(|x| !o.contains(x)) {
            d.push(format!("{name} +{x}"));
        }
        for x in o.iter().filter(|x| !n.contains(x)) {
            d.push(format!("{name} -{x}"));
        }
    };
    list("interface", &old.interface, &new.interface, &mut d);
    list("effects", &old.effects, &new.effects, &mut d);
    list("errors", &old.errors, &new.errors, &mut d);
    if !d.is_empty() {
        Change::Summary(d)
    } else if old.body != new.body {
        Change::BodyOnly
    } else {
        Change::Same
    }
}

/// Show which summaries changed since the lock and where propagation stopped.
pub fn diff(k: &Crate, lock: &Lock) -> String {
    let order = k.tree_order();
    let mut changes: BTreeMap<String, Change> = BTreeMap::new();
    for (id, _) in &order {
        let new = k.facts(id).unwrap();
        let c = match lock.nodes.get(id) {
            None => Change::New,
            Some(old) => compare(&old.facts, &new),
        };
        changes.insert(id.clone(), c);
    }
    let summary_changed = |id: &str| matches!(changes.get(id), Some(Change::Summary(_) | Change::New));

    let mut out = String::new();
    let mut resummarized = 0;
    for (id, depth) in &order {
        let pad = "  ".repeat(*depth);
        let line = match &changes[id] {
            Change::New => {
                resummarized += 1;
                Some(format!("{pad}{id}  NEW"))
            }
            Change::Summary(d) => {
                resummarized += 1;
                Some(format!("{pad}{id}  summary changed: {}", d.join(", ")))
            }
            Change::BodyOnly => Some(format!("{pad}{id}  body changed, summary unchanged -> stops here")),
            Change::Same => {
                let cutoff = order
                    .iter()
                    .filter(|(c, _)| k.parent_of(c).as_deref() == Some(id.as_str()))
                    .any(|(c, _)| summary_changed(c));
                cutoff.then(|| format!("{pad}{id}  unchanged -> stops here"))
            }
        };
        if let Some(l) = line {
            out.push_str(&l);
            out.push('\n');
        }
    }
    let mut removed = 0;
    for id in lock.nodes.keys().filter(|id| !k.exists(id)) {
        removed += 1;
        out.push_str(&format!("{id}  REMOVED\n"));
    }
    if out.is_empty() {
        out.push_str("no changes since the last snapshot\n");
    }
    out.push_str(&format!(
        "\n{resummarized} of {} node summaries changed{}; the other {} were untouched.\n",
        order.len(),
        if removed > 0 { format!(" ({removed} removed)") } else { String::new() },
        order.len() - resummarized
    ));
    out
}
