//! The level-of-detail tree: modules contain functions, types and submodules.
//! Everything in the "derived" fields is computed deterministically from code.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::hash::hash_str;

pub type Segs = Vec<String>;

/// Why a node has an effect. Following reasons from any node down to a
/// `Direct` one gives the witness chain for that effect.
#[derive(Debug, Clone)]
pub enum Reason {
    /// Performed directly in this function's body (a std call, a macro, `unsafe`).
    Direct { source: String, line: usize },
    /// Inherited from a crate function this one calls (`line` is the call site).
    #[allow(dead_code)]
    Via { callee: String, line: usize },
    /// Rolled up into a module from one of its children.
    Child { node: String },
}

pub type EffectMap = BTreeMap<String, Reason>;

#[derive(Debug, Clone)]
pub struct TypeItem {
    pub kind: String,
    pub name: String,
    pub is_pub: bool,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Module {
    pub path: String,
    pub parent: Option<String>,
    pub file: PathBuf,
    pub inline: bool,
    pub is_pub: bool,
    pub doc: String,
    pub children: Vec<String>,
    pub fns: Vec<String>,
    pub types: Vec<TypeItem>,
    pub uses: BTreeMap<String, Segs>,
    pub globs: Vec<Segs>,
    // derived
    pub effects: EffectMap,
    pub errors: BTreeSet<String>,
    pub todo: usize,
}

#[derive(Debug)]
pub struct Func {
    pub id: String,
    pub module: String,
    /// `load`, or `Note::new` for methods.
    pub name: String,
    pub self_ty: Option<String>,
    pub trait_impl: Option<String>,
    /// A provided (default) method of the trait named in `self_ty`.
    pub trait_default: bool,
    pub is_pub: bool,
    pub is_method: bool,
    /// Signature as a token string: whitespace- and comment-insensitive.
    pub sig_norm: String,
    /// Human/LLM-readable one-line signature, e.g. `pub fn Note::new(id: u64) -> Note`.
    pub display: String,
    pub doc: String,
    pub body_hash: String,
    pub todo: bool,
    pub file: PathBuf,
    pub line: usize,
    /// 0-based column of the function's name, for matching a SCIP index.
    pub col: usize,
    /// (path, line, 0-based column of the last segment)
    pub refs: Vec<(Segs, usize, usize)>,
    /// (method name, line, 0-based column of the name, receiver is `self`)
    pub method_calls: Vec<(String, usize, usize, bool)>,
    pub direct: Vec<(String, String, usize)>,
    pub errors: BTreeSet<String>,
    // derived
    pub callees: BTreeMap<String, usize>,
    pub effects: EffectMap,
}

pub struct Crate {
    pub root: PathBuf,
    pub modules: BTreeMap<String, Module>,
    pub fns: BTreeMap<String, Func>,
    /// Things skipped while loading (missing files, parse errors).
    pub warnings: Vec<String>,
    /// Lines of `#[cfg(test)]`/`#[test]` code per file (skipped by the analysis).
    pub test_lines: BTreeMap<PathBuf, usize>,
}

/// The summary of a node: what a reader one level up needs to know.
/// `body` is the only field that is *not* part of the summary; a change that
/// only touches `body` stops propagating at that node (early cutoff).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Facts {
    pub kind: String,
    pub interface: Vec<String>,
    pub effects: Vec<String>,
    pub errors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
}

impl Facts {
    pub fn summary_hash(&self) -> String {
        let mut s = self.clone();
        s.body = None;
        hash_str(&serde_json::to_string(&s).expect("facts serialize"))
    }
}

impl Crate {
    pub fn rel(&self, p: &Path) -> String {
        p.strip_prefix(&self.root).unwrap_or(p).display().to_string().replace('\\', "/")
    }

    pub fn exists(&self, id: &str) -> bool {
        self.modules.contains_key(id) || self.fns.contains_key(id)
    }

    pub fn parent_of(&self, id: &str) -> Option<String> {
        if let Some(m) = self.modules.get(id) {
            m.parent.clone()
        } else {
            self.fns.get(id).map(|f| f.module.clone())
        }
    }

    pub fn effects_of(&self, id: &str) -> Option<&EffectMap> {
        self.modules.get(id).map(|m| &m.effects).or_else(|| self.fns.get(id).map(|f| &f.effects))
    }

    pub fn is_descendant(&self, id: &str, ancestor: &str) -> bool {
        id == ancestor || id.starts_with(&format!("{ancestor}::"))
    }

    /// Every node (modules and functions) in tree order, with depth.
    pub fn tree_order(&self) -> Vec<(String, usize)> {
        fn rec(k: &Crate, id: &str, d: usize, out: &mut Vec<(String, usize)>) {
            out.push((id.to_string(), d));
            let m = &k.modules[id];
            for f in &m.fns {
                out.push((f.clone(), d + 1));
            }
            for c in &m.children {
                rec(k, c, d + 1, out);
            }
        }
        let mut out = vec![];
        if self.modules.contains_key("crate") {
            rec(self, "crate", 0, &mut out);
        }
        out
    }

    pub fn facts(&self, id: &str) -> Option<Facts> {
        if let Some(m) = self.modules.get(id) {
            let mut interface = vec![];
            for t in m.types.iter().filter(|t| t.is_pub) {
                interface.push(format!("pub {} {}", t.kind, t.name));
            }
            for f in m.fns.iter().map(|f| &self.fns[f]) {
                if f.is_pub && f.trait_impl.is_none() {
                    interface.push(f.display.clone());
                }
            }
            for c in &m.children {
                let cm = &self.modules[c];
                let vis = if cm.is_pub { "pub mod" } else { "mod" };
                interface.push(format!("{vis} {}", last_seg(c)));
            }
            Some(Facts {
                kind: "mod".into(),
                interface,
                effects: m.effects.keys().cloned().collect(),
                errors: m.errors.iter().cloned().collect(),
                body: None,
            })
        } else {
            self.fns.get(id).map(|f| Facts {
                kind: "fn".into(),
                interface: vec![f.display.clone()],
                effects: f.effects.keys().cloned().collect(),
                errors: f.errors.iter().cloned().collect(),
                body: Some(f.body_hash.clone()),
            })
        }
    }
}

pub fn last_seg(id: &str) -> &str {
    id.rsplit("::").next().unwrap_or(id)
}

pub fn parent_path(id: &str) -> Option<&str> {
    id.rsplit_once("::").map(|(p, _)| p)
}
