//! The top-down half: `fnreach.toml` declares, per node, what it is for
//! (`intent`), what it may do (`effects`) and what it offers (`interface`).
//! Specs are written before code and checked against derived facts; they are
//! never regenerated from code.

use std::collections::BTreeMap;
use std::path::Path;

use quote::ToTokens;
use serde::{Deserialize, Serialize};

use crate::hash::hash_str;

pub const SPEC_FILE: &str = "fnreach.toml";
/// The spec's names under the tool's earlier names; still read when there is no `fnreach.toml`.
pub const OLD_SPEC_FILES: [&str; 2] = ["fxmap.toml", "lod.toml"];

/// `fnreach.toml`, or a file under an earlier name when only that exists.
pub fn spec_path(root: &Path) -> std::path::PathBuf {
    let p = root.join(SPEC_FILE);
    if p.exists() {
        return p;
    }
    OLD_SPEC_FILES.iter().map(|n| root.join(n)).find(|o| o.exists()).unwrap_or(p)
}

#[derive(Debug, Default, Deserialize)]
struct SpecFile {
    #[serde(default)]
    effects: BTreeMap<String, String>,
    #[serde(default)]
    node: BTreeMap<String, NodeSpec>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct NodeSpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intent: Option<String>,
    /// Allowed effects (transitive). `None` = unconstrained, `[]` = pure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effects: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub interface: Vec<String>,
    /// `use` lines for scaffolding. Not part of the contract.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses: Vec<String>,
}

pub struct Spec {
    pub effect_rules: BTreeMap<String, String>,
    pub nodes: BTreeMap<String, NodeSpec>,
}

pub fn load_spec(root: &Path) -> Result<Spec, String> {
    let p = spec_path(root);
    if !p.exists() {
        return Ok(Spec { effect_rules: BTreeMap::new(), nodes: BTreeMap::new() });
    }
    let text = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    let f: SpecFile = toml::from_str(&text).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(Spec { effect_rules: f.effects, nodes: f.node })
}

impl NodeSpec {
    /// Hash of the contract. Children record the hash of their parent's spec
    /// when reviewed; a different hash later means the "what" above them moved.
    pub fn hash(&self) -> String {
        let mut eff = self.effects.clone();
        if let Some(e) = eff.as_mut() {
            e.sort();
        }
        let mut iface: Vec<String> = self.interface.iter().map(|s| iface_key(s)).collect();
        iface.sort();
        hash_str(&format!("{:?}|{:?}|{:?}", self.intent.as_deref().map(str::trim), eff, iface))
    }
}

fn iface_key(s: &str) -> String {
    parse_iface(s).map(|i| i.key()).unwrap_or_else(|_| s.trim().to_string())
}

#[derive(Debug, Clone)]
pub enum IfaceItem {
    Fn {
        /// `load` or `Note::new`.
        name: String,
        /// Token string of the signature, comparable with `Func::sig_norm`.
        norm: String,
        /// Unqualified declaration without `pub`, e.g. `fn new(id: u64) -> Note`.
        decl: String,
        src: String,
    },
    Type { kind: String, name: String, src: String },
}

impl IfaceItem {
    pub fn name(&self) -> &str {
        match self {
            IfaceItem::Fn { name, .. } | IfaceItem::Type { name, .. } => name,
        }
    }
    pub fn src(&self) -> &str {
        match self {
            IfaceItem::Fn { src, .. } | IfaceItem::Type { src, .. } => src,
        }
    }
    fn key(&self) -> String {
        match self {
            IfaceItem::Fn { name, norm, .. } => format!("fn {name}: {norm}"),
            IfaceItem::Type { kind, name, .. } => format!("{kind} {name}"),
        }
    }
}

/// Parse an interface entry: `struct Note`, `fn load(p: &Path) -> X`,
/// `fn Note::new(id: u64) -> Note` (a method on `Note`). A leading `pub` is optional.
pub fn parse_iface(s: &str) -> Result<IfaceItem, String> {
    let src = s.trim().to_string();
    let t = src.strip_prefix("pub ").unwrap_or(&src).trim();
    for kind in ["struct", "enum", "trait", "type"] {
        if let Some(rest) = t.strip_prefix(kind).and_then(|r| r.strip_prefix(' ')) {
            let name: String = rest.trim().chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            if name.is_empty() {
                return Err(format!("interface entry `{src}`: missing name"));
            }
            return Ok(IfaceItem::Type { kind: kind.into(), name, src });
        }
    }
    let fn_pos = if t.starts_with("fn ") {
        0
    } else {
        t.find(" fn ").map(|p| p + 1).ok_or_else(|| format!("interface entry `{src}`: expected `fn`, `struct`, `enum`, `trait` or `type`"))?
    };
    let after = &t[fn_pos + 3..];
    let name_end = after.find(['(', '<']).ok_or_else(|| format!("interface entry `{src}`: no parameter list"))?;
    let qual = after[..name_end].trim();
    let (ty, m) = match qual.rsplit_once("::") {
        Some((ty, m)) => (Some(ty.trim()), m.trim()),
        None => (None, qual),
    };
    let decl = format!("{}fn {}{}", &t[..fn_pos], m, &after[name_end..]).trim().trim_end_matches(';').to_string();
    let item: syn::TraitItemFn =
        syn::parse_str(&format!("{decl};")).map_err(|e| format!("interface entry `{src}`: {e}"))?;
    let name = match ty {
        Some(ty) => format!("{ty}::{m}"),
        None => m.to_string(),
    };
    Ok(IfaceItem::Fn { name, norm: item.sig.to_token_stream().to_string(), decl, src })
}

/// Does an allowed-effects list cover `e`? `fs` covers `fs.read`; `*` covers all.
pub fn covers(allowed: &[String], e: &str) -> bool {
    allowed.iter().any(|a| a == "*" || a == e || e.starts_with(&format!("{a}.")))
}

/// Human-readable differences between two versions of a node's spec.
pub fn spec_diff(old: &NodeSpec, new: &NodeSpec) -> Vec<String> {
    let mut out = vec![];
    if old.intent.as_deref().map(str::trim) != new.intent.as_deref().map(str::trim) {
        out.push(format!("intent: {:?} -> {:?}", old.intent.as_deref().unwrap_or(""), new.intent.as_deref().unwrap_or("")));
    }
    match (&old.effects, &new.effects) {
        (Some(o), Some(n)) => {
            for e in n.iter().filter(|e| !o.contains(e)) {
                out.push(format!("effects: +{e}"));
            }
            for e in o.iter().filter(|e| !n.contains(e)) {
                out.push(format!("effects: -{e}"));
            }
        }
        (o, n) if o != n => out.push(format!("effects: {o:?} -> {n:?}")),
        _ => {}
    }
    let ok: Vec<String> = old.interface.iter().map(|s| iface_key(s)).collect();
    let nk: Vec<String> = new.interface.iter().map(|s| iface_key(s)).collect();
    for (k, s) in nk.iter().zip(&new.interface) {
        if !ok.contains(k) {
            out.push(format!("interface: +{}", s.trim()));
        }
    }
    for (k, s) in ok.iter().zip(&old.interface) {
        if !nk.contains(k) {
            out.push(format!("interface: -{}", s.trim()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_methods_and_types() {
        match parse_iface("pub fn Note::new(id: u64, text: String) -> Note").unwrap() {
            IfaceItem::Fn { name, decl, .. } => {
                assert_eq!(name, "Note::new");
                assert_eq!(decl, "fn new(id: u64, text: String) -> Note");
            }
            _ => panic!(),
        }
        assert!(matches!(parse_iface("enum StorageError").unwrap(), IfaceItem::Type { .. }));
        assert!(parse_iface("let x = 1").is_err());
    }

    #[test]
    fn whitespace_does_not_change_the_contract() {
        let a = NodeSpec { interface: vec!["fn f(x: &str)->bool".into()], ..Default::default() };
        let b = NodeSpec { interface: vec!["fn f( x : & str ) -> bool".into()], ..Default::default() };
        assert_eq!(a.hash(), b.hash());
    }

    #[test]
    fn effect_cover() {
        let allowed = vec!["fs".to_string()];
        assert!(covers(&allowed, "fs.read"));
        assert!(!covers(&allowed, "fsx"));
        assert!(!covers(&["fs.read".to_string()], "fs"));
    }
}
