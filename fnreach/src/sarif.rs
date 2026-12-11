//! SARIF 2.1.0 output for `check` and `changes`, for code scanning in CI (GitHub, GitLab, and
//! editors that read it). One rule per kind of finding; each result points at the line where
//! the finding enters: the call that brings an effect in, or the item the finding is about.

use std::path::Path;
use std::process::Command;

use serde_json::{json, Value};

use crate::check::{witness_steps, Issue, Severity};
use crate::model::Crate;

const SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";

/// A finding: rule, level (`error`, `warning`, `note`), message, and where (path relative to
/// the crate root, line).
pub struct Finding {
    pub rule: String,
    pub level: &'static str,
    pub message: String,
    pub at: Option<(String, usize)>,
}

/// The crate root's path inside its git repository (`crates/foo/`, or empty), so that paths
/// are relative to the repository, as code scanning expects.
pub fn repo_prefix(root: &Path) -> String {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--show-prefix"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default()
}

/// `src/a.rs:12` -> (`src/a.rs`, 12).
pub fn parse_site(s: &str) -> Option<(String, usize)> {
    let (file, line) = s.rsplit_once(':')?;
    Some((file.to_string(), line.trim().parse().ok()?))
}

/// The first place a witness chain gives for `effect` from `node`: the call site in `node`
/// itself (or in the first function below a module), else where the effect happens.
pub fn effect_site(k: &Crate, node: &str, effect: &str) -> Option<(String, usize)> {
    let steps = witness_steps(k, node, effect);
    if let Some(s) = steps.iter().find_map(|(_, s)| s.as_deref().and_then(parse_site)) {
        return Some(s);
    }
    // A direct use: the step reads `std::fs::write at src/a.rs:12`.
    steps.iter().find_map(|(h, _)| {
        let at = h.rsplit_once(" at ")?.1;
        parse_site(at.split_whitespace().next()?)
    })
}

/// Where a node is declared: a function's first line, or a module's file.
pub fn node_site(k: &Crate, node: &str) -> Option<(String, usize)> {
    if let Some(f) = k.fns.get(node) {
        return Some((k.rel(&f.file), f.line));
    }
    k.modules.get(node).map(|m| (k.rel(&m.file), 1))
}

pub fn render(findings: &[Finding], rules: &[(&str, &str)], prefix: &str) -> String {
    let results: Vec<Value> = findings
        .iter()
        .map(|f| {
            let mut r = json!({"ruleId": f.rule, "level": f.level, "message": {"text": f.message}});
            if let Some((file, line)) = &f.at {
                r["locations"] = json!([{"physicalLocation": {
                    "artifactLocation": {"uri": format!("{prefix}{file}"), "uriBaseId": "%SRCROOT%"},
                    "region": {"startLine": (*line).max(1)},
                }}]);
            }
            r
        })
        .collect();
    let rules: Vec<Value> =
        rules.iter().map(|(id, text)| json!({"id": id, "shortDescription": {"text": text}})).collect();
    serde_json::to_string_pretty(&json!({
        "$schema": SCHEMA,
        "version": "2.1.0",
        "runs": [{
            "tool": {"driver": {
                "name": "fnreach",
                "version": env!("CARGO_PKG_VERSION"),
                "informationUri": "https://github.com/IyanRS/fnreach",
                "rules": rules,
            }},
            "results": results,
        }],
    }))
    .expect("sarif")
}

/// `fnreach check` as SARIF: one rule per kind of issue (`fnreach/effect`, `fnreach/interface`, ...).
pub fn check(k: &Crate, issues: &[Issue], prefix: &str) -> String {
    let findings: Vec<Finding> = issues
        .iter()
        .map(|i| {
            let effect = (i.kind == "effect").then(|| i.msg.split('`').nth(1)).flatten();
            let mut message = format!("{}: {}", i.node, i.msg);
            for d in &i.detail {
                message.push_str(&format!("\n{d}"));
            }
            Finding {
                rule: format!("fnreach/{}", i.kind),
                level: match i.severity {
                    Severity::Error => "error",
                    Severity::Warning => "warning",
                    Severity::Info => "note",
                },
                message,
                at: effect.and_then(|e| effect_site(k, &i.node, e)).or_else(|| node_site(k, &i.node)),
            }
        })
        .collect();
    let mut kinds: Vec<&str> = issues.iter().map(|i| i.kind).collect();
    kinds.sort();
    kinds.dedup();
    let ids: Vec<String> = kinds.iter().map(|k| format!("fnreach/{k}")).collect();
    let rules: Vec<(&str, &str)> = ids.iter().map(|id| (id.as_str(), rule_text(id))).collect();
    render(&findings, &rules, prefix)
}

pub fn rule_text(id: &str) -> &'static str {
    match id {
        "fnreach/effect" => "A module does more than its spec in fnreach.toml allows",
        "fnreach/interface" => "An item differs from the interface its spec declares",
        "fnreach/missing" => "Something the spec declares does not exist",
        "fnreach/design" => "A spec allows more than its ancestor's",
        "fnreach/spec" => "The spec cannot be read",
        "fnreach/undeclared" => "A pub item is not in the spec interface",
        "fnreach/gained" => "A change gives functions an effect they did not have",
        "fnreach/now-certain" => "A change makes an effect certain that was only possible",
        _ => "fnreach finding",
    }
}
