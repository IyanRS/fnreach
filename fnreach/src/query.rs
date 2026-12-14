//! Queries over the call graph that the tree does not answer: who calls a function
//! (what a change to it affects), and how one function reaches another.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

use crate::model::*;

/// Most lines a query prints before it stops (the rest is summarized).
const MAX_LINES: usize = 150;

const SCOPE_NOTE: &str = "test code and other crates of the workspace are not included";

/// A node by its full path, or by a unique tail of it (`Note::new` for `crate::model::Note::new`).
pub fn find_node(k: &Crate, name: &str) -> Result<String, String> {
    let name = name.trim().trim_start_matches("::");
    // `src/x.rs:142`: the innermost function whose body holds that line.
    if let Some((file, line)) = name.rsplit_once(':').filter(|(f, _)| f.ends_with(".rs")) {
        let line: usize = line.parse().map_err(|_| format!("`{line}` is not a line number"))?;
        let file = file_of(k, file)?;
        return k
            .fns
            .values()
            .filter(|f| k.rel(&f.file) == file && f.line <= line && line <= f.end_line)
            .max_by_key(|f| f.line)
            .map(|f| f.id.clone())
            .ok_or_else(|| format!("no function of the crate holds {file}:{line}"));
    }
    if k.exists(name) {
        return Ok(name.to_string());
    }
    let full = format!("crate::{name}");
    if k.exists(&full) {
        return Ok(full);
    }
    let tail = format!("::{name}");
    let mut hits: Vec<&String> = k.modules.keys().chain(k.fns.keys()).filter(|id| id.ends_with(&tail)).collect();
    hits.sort();
    // `cargo::ops::x` for `crate::ops::x`: the crate's own name in place of `crate`. Only
    // when the name is no tail of a node (`Header::entry_type` is a method of `Header`, not
    // `crate::entry_type` of a crate named `Header`).
    if hits.is_empty() {
        if let Some((_, rest)) = name.split_once("::") {
            let full = format!("crate::{rest}");
            if k.exists(&full) {
                return Ok(full);
            }
        }
    }
    // A path through a re-export (`reqwest::blocking::Client::new` for
    // `crate::blocking::client::Client::new`): its last two segments end the node's path and
    // the others are among its modules, in order (the first may be the crate's own name).
    if hits.is_empty() {
        let segs: Vec<&str> = name.trim_start_matches("crate::").split("::").collect();
        if segs.len() >= 3 {
            let end = format!("::{}", segs[segs.len() - 2..].join("::"));
            let within = |id: &str, from: usize| {
                let mut ms = id.trim_end_matches(&end).split("::");
                segs[from..segs.len() - 2].iter().all(|s| ms.any(|m| m == *s))
            };
            let ids = || k.modules.keys().chain(k.fns.keys()).filter(|id| id.ends_with(&end));
            let mut found: Vec<&String> = ids().filter(|id| within(id, 0)).collect();
            if found.is_empty() {
                found = ids().filter(|id| within(id, 1)).collect();
            }
            found.sort();
            if found.len() == 1 {
                return Ok(found[0].clone());
            }
            if found.len() > 1 {
                let shown: Vec<&str> = found.iter().take(8).map(|s| s.as_str()).collect();
                return Err(format!("no node `{name}`; did you mean: {}", shown.join(", ")));
            }
        }
    }
    match hits.len() {
        0 => {
            // Suggest nodes with the same last segment, then ones that contain it.
            let last = name.rsplit("::").next().unwrap_or(name);
            let all = || k.modules.keys().chain(k.fns.values().filter(|f| f.owner.is_none()).map(|f| &f.id));
            let mut near: Vec<&String> = all().filter(|id| id.rsplit("::").next() == Some(last)).collect();
            if near.is_empty() {
                let l = last.to_lowercase();
                near = all()
                    .filter(|id| {
                        id.rsplit("::").next().is_some_and(|s| {
                            let s = s.to_lowercase();
                            s.contains(&l) || (s.len() >= 4 && l.contains(&s))
                        })
                    })
                    .collect();
            }
            // Nodes under the same parent as the name asked for come first.
            let parent = name.rsplit_once("::").map(|(p, _)| p.trim_start_matches("crate::")).unwrap_or("");
            near.sort_by_key(|id| (parent.is_empty() || !id.contains(parent), id.len(), (*id).clone()));
            if near.is_empty() {
                Err(format!("no node `{name}`"))
            } else {
                let n = near.len();
                let shown: Vec<&str> = near.iter().take(8).map(|s| s.as_str()).collect();
                let more = if n > 8 { format!(", and {} more", n - 8) } else { String::new() };
                Err(format!("no node `{name}`; did you mean: {}{more}", shown.join(", ")))
            }
        }
        1 => Ok(hits[0].clone()),
        // `main`: the binary's entry point, not `cli::main` or another function of that name.
        _ if name == "main" && hits.iter().filter(|h| is_bin_main(h)).count() == 1 => {
            Ok(hits.iter().find(|h| is_bin_main(h)).unwrap().to_string())
        }
        n => {
            let shown: Vec<&str> = hits.iter().take(12).map(|s| s.as_str()).collect();
            let more = if n > 12 { format!(", and {} more", n - 12) } else { String::new() };
            Err(format!("`{name}` matches {n} nodes: {}{more}; give the full path", shown.join(", ")))
        }
    }
}

/// `crate::main` or `crate::bin_NAME::main`: where a binary starts.
fn is_bin_main(id: &str) -> bool {
    id == "crate::main" || id.strip_prefix("crate::").and_then(|r| r.strip_suffix("::main")).is_some_and(|m| m.starts_with("bin_") && !m.contains("::"))
}

/// For a module declared once per platform: which file fnreach read and which it did not.
pub fn unread_note(k: &Crate, module: &str) -> String {
    let not: Vec<&str> = k.unread.iter().filter(|(m, _)| m == module).map(|(_, f)| f.as_str()).collect();
    let read = k.fns.values().find(|f| f.module == module).map(|f| k.rel(&f.file)).unwrap_or_else(|| "the first".into());
    format!(
        "`{module}` is declared once per platform (`#[cfg]`): fnreach read {read} and not {}, so what this module does on the other platforms is in no answer",
        not.join(", ")
    )
}

/// A source file as fnreach names it (relative to the crate root), from that path or a unique
/// end of it (`walk.rs` for `src/walk.rs`).
pub fn file_of(k: &Crate, path: &str) -> Result<String, String> {
    let want = path.trim_start_matches("./").replace('\\', "/");
    let files: BTreeSet<String> = k.fns.values().map(|f| k.rel(&f.file)).collect();
    if files.contains(&want) {
        return Ok(want);
    }
    let end = format!("/{want}");
    let hits: Vec<&String> = files.iter().filter(|f| f.ends_with(&end)).collect();
    if let Some((m, file)) = k.unread.iter().find(|(_, f)| *f == want || f.ends_with(&end)) {
        return Err(format!("{file} is not read. {}", unread_note(k, m)));
    }
    match hits.len() {
        1 => Ok(hits[0].clone()),
        0 => Err(format!("no file `{want}` among the files fnreach read (paths are relative to the crate root: `src/lib.rs`)")),
        _ => Err(format!("`{want}` is the end of several files: {}", hits.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "))),
    }
}

/// The functions a node stands for: itself, or every function in a module's subtree.
fn members(k: &Crate, id: &str) -> Vec<String> {
    if k.fns.contains_key(id) {
        vec![id.to_string()]
    } else {
        k.fns.keys().filter(|f| k.is_descendant(&k.fns[*f].module, id)).cloned().collect()
    }
}

/// A function's name as a caller line gives it: its last two segments (`Layout::new`).
fn short(id: &str) -> String {
    let segs: Vec<&str> = id.trim_start_matches("crate::").split("::").collect();
    segs[segs.len().saturating_sub(2)..].join("::")
}

fn hop_note(hop: Hop) -> String {
    match hop {
        Hop::Call => String::new(),
        Hop::OneOf(n) => format!("  [dynamic call: one of {n} possible targets in this crate]"),
        Hop::Name(1) => "  [linked by method name only: the receiver's type is not known, and no other method here has that name]".into(),
        Hop::Name(n) => format!("  [linked by method name only: one of {n}; the receiver's type is not known]"),
        Hop::Drop => "  [drop of a returned value]".into(),
        Hop::Value => VALUE_NOTE.into(),
        Hop::Ptr(1) => "  [a call of a function value: the only function of this crate kept as a value with its type]".into(),
        Hop::Ptr(n) => format!("  [a call of a function value: one of the {n} functions of this crate kept as values with its type]"),
        Hop::Impl(n) => format!("  [one of {n} implementations of a trait from elsewhere; the receiver's type is not known]"),
    }
}

type Edge<'a> = (&'a str, usize, Hop);

/// Callers of each function: (caller, line of the call site in the caller, hop), one per caller.
fn reverse(k: &Crate) -> HashMap<&str, Vec<Edge<'_>>> {
    let mut rev: HashMap<&str, Vec<Edge>> = HashMap::new();
    for f in k.fns.values() {
        for (t, line, hop) in &f.calls {
            let v = rev.entry(t.as_str()).or_default();
            match v.iter_mut().find(|(c, _, _)| *c == f.id) {
                // Keep one edge per caller: the most certain one, then the first.
                Some(e) if rank(*hop) < rank(e.2) => *e = (f.id.as_str(), *line, *hop),
                Some(_) => {}
                None => v.push((f.id.as_str(), *line, *hop)),
            }
        }
    }
    // Plain calls first, then the rest; by name within each.
    for v in rev.values_mut() {
        v.sort_by(|a, b| (weak(a.2), a.0).cmp(&(weak(b.2), b.0)));
    }
    rev
}

/// A link by method name only, or to one of several implementations of a trait from
/// elsewhere: the receiver's type is not known.
fn weak(h: Hop) -> bool {
    matches!(h, Hop::Name(_) | Hop::Impl(_))
}

/// Past this many such callers of one function, `callers` sums them up in one line.
const WEAK_CAP: usize = 5;

fn rank(h: Hop) -> u8 {
    match h {
        Hop::Call => 0,
        Hop::OneOf(_) | Hop::Ptr(_) => 1,
        Hop::Name(_) | Hop::Impl(_) => 2,
        Hop::Drop | Hop::Value => 3,
    }
}

const VALUE_NOTE: &str = "  [not a call: the function runs where that value is called]";

fn via_note(hop: Hop) -> &'static str {
    if hop == Hop::Value { "taken as a value at" } else { "call at" }
}

fn site(k: &Crate, caller: &str, line: usize) -> String {
    k.fns.get(caller).map(|f| format!("{}:{line}", k.rel(&f.file))).unwrap_or_default()
}

/// `at src/a.rs:50 under `match x: A`; at 66 under `match x: B``: a caller's calls of a
/// function, the lines under one condition together. A line with calls under different
/// conditions names none, as in `check::call_note`.
fn sites(k: &Crate, caller: &str, lines: &BTreeSet<usize>) -> String {
    let Some(f) = k.fns.get(caller) else { return String::new() };
    let mut groups: Vec<(Option<&String>, Vec<String>)> = vec![];
    for &l in lines {
        let on: BTreeSet<&String> = f.conds.range((l, 0)..(l + 1, 0)).map(|(_, c)| c).collect();
        let c = if on.len() == 1 { on.first().copied() } else { None };
        let l = if groups.is_empty() { format!("{}:{l}", k.rel(&f.file)) } else { l.to_string() };
        match groups.iter_mut().find(|g| g.0 == c) {
            Some(g) => g.1.push(l),
            None => groups.push((c, vec![l])),
        }
    }
    let parts: Vec<String> = groups
        .iter()
        .map(|(c, ls)| match c {
            Some(c) => format!("at {} under `{c}`", ls.join(", ")),
            None => format!("at {}", ls.join(", ")),
        })
        .collect();
    parts.join("; ")
}

/// What a function's parameters must be for it to reach what `callers` was asked about: any
/// one of these sets of values. `None`: nothing is required of them.
type Req = Option<Vec<Guard>>;

/// Past this many sets, a function counts as reaching it whatever it is given.
const MAX_ALTS: usize = 6;

/// The callers that can reach a set of functions, once the values they pass are followed: a
/// call made only under `match action: Action::Login(..)` is not reached by a caller that
/// passes `Action::Get(..)`, directly or through functions that pass their parameter on.
struct Live<'a> {
    /// The functions that can reach them -> what their parameters must be for it.
    req: HashMap<&'a str, Req>,
    /// (caller, callee) -> the lines of the calls that can lead there.
    lines: HashMap<(&'a str, &'a str), BTreeSet<usize>>,
}

/// What one caller's calls of one function give: see `via`.
struct Via {
    req: Option<Req>,
    lines: BTreeSet<usize>,
    /// When a call is ruled out by a literal argument: who passes what, and what was needed.
    why: Option<String>,
}

fn lit_text(l: &ArgLit) -> String {
    match l {
        ArgLit::Bool(b) => b.to_string(),
        ArgLit::Variant(v) => v.clone(),
    }
}

/// Can all of these hold at once?
fn consistent(g: &Guard) -> bool {
    g.iter().enumerate().all(|(i, (n, a))| {
        g[i + 1..].iter().filter(|(m, _)| m == n).all(|(_, b)| match (a, b) {
            (Want::Is(x), Want::Is(y)) => x == y,
            (Want::In(x), Want::In(y)) => x.iter().any(|v| y.contains(v)),
            (Want::In(x), Want::NotIn(y)) | (Want::NotIn(y), Want::In(x)) => x.iter().any(|v| !y.contains(v)),
            _ => true,
        })
    })
}

/// What `c` must be given to reach the targets through its calls of `g`, which needs `rg`
/// itself, and the lines of the calls that can lead there. `req` is `None` when none can.
fn via(k: &Crate, c: &str, g: &str, rg: &Req) -> Via {
    let (fc, fg) = (&k.fns[c], &k.fns[g]);
    // A closure written in `c` tests `c`'s parameters under their own names.
    let owned = fg.owner.as_deref() == Some(c);
    let base: Vec<Guard> = match rg {
        None => vec![vec![]],
        Some(a) => a.clone(),
    };
    let mut out = Via { req: None, lines: BTreeSet::new(), why: None };
    let mut alts: Vec<Guard> = vec![];
    let mut any = false;
    for (targets, line, guard, args) in &fc.call_sites {
        if !targets.iter().any(|t| t == g) {
            continue;
        }
        for alt in &base {
            let mut need = guard.clone();
            let mut ok = true;
            for (p, want) in alt {
                if owned {
                    need.push((p.clone(), want.clone()));
                    continue;
                }
                // What this call passes for `g`'s parameter `p`: a value that settles it, a
                // parameter of `c` that then must be so, or something not known.
                let (Some(pos), Some(a)) = (fg.params.iter().find(|(_, n)| n == p).map(|(i, _)| *i), args) else { continue };
                let at = pos + (a.path_call && fg.is_method) as usize;
                if let Some((_, lit)) = a.lits.iter().find(|(i, _)| *i == at) {
                    if !want.admits(lit) {
                        ok = false;
                        if out.why.is_none() {
                            // Every variant it would go on for, over the alternatives.
                            let mut wanted: BTreeSet<&str> = BTreeSet::new();
                            let mut plain = true;
                            for al in &base {
                                match al.iter().find(|(n, _)| n == p) {
                                    Some((_, Want::In(vs))) => wanted.extend(vs.iter().map(String::as_str)),
                                    _ => plain = false,
                                }
                            }
                            let only = match want {
                                _ if plain && !wanted.is_empty() => {
                                    format!("only for `{}`", wanted.into_iter().collect::<Vec<_>>().join("` or `"))
                                }
                                Want::Is(b) => format!("only for `{b}`"),
                                Want::In(vs) => format!("only for `{}`", vs.join("` or `")),
                                Want::NotIn(vs) => format!("not for `{}`", vs.join("` or `")),
                            };
                            out.why = Some(format!(
                                "{} passes `{}` to {} at {}, which goes on {only}",
                                c.trim_start_matches("crate::"),
                                lit_text(lit),
                                g.trim_start_matches("crate::"),
                                site(k, c, *line)
                            ));
                        }
                        break;
                    }
                } else if let Some((_, q)) = a.fwd.iter().find(|(i, _)| *i == at) {
                    need.push((q.clone(), want.clone()));
                }
            }
            if !ok || !consistent(&need) {
                continue;
            }
            out.lines.insert(*line);
            if need.is_empty() {
                any = true;
            } else {
                need.sort();
                need.dedup();
                if !alts.contains(&need) {
                    alts.push(need);
                }
            }
        }
    }
    out.req = if any {
        Some(None)
    } else if alts.is_empty() {
        None
    } else {
        Some(Some(alts))
    };
    out
}

fn live<'a>(k: &'a Crate, rev: &HashMap<&'a str, Vec<Edge<'a>>>, targets: &BTreeSet<&'a str>) -> Live<'a> {
    let mut req: HashMap<&str, Req> = targets.iter().map(|t| (*t, None)).collect();
    let mut q: VecDeque<&str> = targets.iter().copied().collect();
    while let Some(g) = q.pop_front() {
        let rg = req[g].clone();
        for &(c, _, _) in rev.get(g).into_iter().flatten() {
            if targets.contains(c) || matches!(req.get(c), Some(None)) {
                continue;
            }
            let Some(new) = via(k, c, g, &rg).req else { continue };
            let merged: Req = match (req.get(c), new) {
                (None, n) => n,
                (Some(Some(old)), Some(n)) => {
                    let mut all = old.clone();
                    for a in n {
                        if !all.contains(&a) {
                            all.push(a);
                        }
                    }
                    if all.len() == old.len() {
                        continue;
                    }
                    Some(all)
                }
                (Some(Some(_)), None) => None,
                (Some(None), _) => continue,
            };
            // Too many ways to tell apart: whatever it is given.
            req.insert(c, merged.filter(|a| a.len() <= MAX_ALTS));
            q.push_back(c);
        }
    }
    let mut lines = HashMap::new();
    for (&g, rg) in &req {
        for &(c, _, _) in rev.get(g).into_iter().flatten() {
            let v = via(k, c, g, rg);
            if !v.lines.is_empty() {
                lines.insert((c, g), v.lines);
            }
        }
    }
    Live { req, lines }
}

/// `fnreach callers NODE`: the functions that call NODE, as a tree upward to `depth` levels,
/// then every transitive caller summed up by module. For a module, the calls into it
/// from outside it.
/// The variant of one of this crate's types that `f` exists to build, when it is a short
/// function that builds only that one (`fn library_go_away(r) -> Self { Self::GoAway(.., r, ..) }`):
/// the type's name and the variant's.
fn made_variant(f: &crate::model::Func) -> Option<(String, String)> {
    if f.end_line.saturating_sub(f.line) > 8 {
        return None;
    }
    // The type it returns: a variant of another type in it (`Initiator::Library` passed on) is
    // not what it makes.
    let ret = f.display.rsplit_once("->")?.1.trim();
    let ret = ret.strip_prefix("Result<").map_or(ret, |r| r.split(',').next().unwrap_or(r)).trim();
    let ret = if ret == "Self" { f.self_ty.as_deref()? } else { ret };
    let ret = ret.split('<').next()?.rsplit("::").next()?.trim();
    let mut found: BTreeSet<(String, String)> = BTreeSet::new();
    for (segs, _, _) in &f.refs {
        if let Some(key) = variant_key(f, segs).filter(|(t, _)| t == ret) {
            found.insert(key);
        }
    }
    (found.len() == 1).then(|| found.into_iter().next().unwrap())
}

/// `Self::GoAway` or `Error::GoAway` in `f`: (the type, the variant), `Self` read as `f`'s type.
fn variant_key(f: &crate::model::Func, segs: &[String]) -> Option<(String, String)> {
    let [.., ty, v] = segs else { return None };
    let upper = |s: &str| s.chars().next().is_some_and(|c| c.is_ascii_uppercase());
    if !upper(v) || !upper(ty) {
        return None;
    }
    let ty = if ty == "Self" {
        let st = f.self_ty.as_deref()?;
        st.split('<').next()?.rsplit("::").next()?.to_string()
    } else {
        ty.clone()
    };
    Some((ty, v.clone()))
}

/// For a function that builds one variant (an error made by a helper): the other functions that
/// build the same variant, and the places that build it directly. The callers of the one helper
/// are not all the places the value is made, and an agent took them as such.
fn same_value(k: &Crate, f: &crate::model::Func, rev: &HashMap<&str, Vec<Edge>>, full: bool) -> String {
    let Some(key) = made_variant(f) else { return String::new() };
    let mut makers: Vec<&crate::model::Func> = Vec::new();
    let mut direct: Vec<(&str, usize)> = Vec::new();
    for g in k.fns.values() {
        if g.id == f.id {
            continue;
        }
        if made_variant(g).as_ref() == Some(&key) {
            makers.push(g);
            continue;
        }
        for (segs, l, _) in &g.refs {
            if variant_key(g, segs).as_ref() == Some(&key) {
                direct.push((g.id.as_str(), *l));
            }
        }
    }
    if makers.is_empty() && direct.is_empty() {
        return String::new();
    }
    let (ty, v) = key;
    let mut out = format!(
        "the same `{ty}::{v}` is also made without `{}` (its callers above are not all the places it is made):\n",
        f.name
    );
    makers.sort_by(|a, b| a.id.cmp(&b.id));
    for g in &makers {
        // Where each is called, inline: an agent did not spend a call on `callers` of each.
        let mut at: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
        for e in rev.get(g.id.as_str()).into_iter().flatten() {
            at.entry(e.0).or_default().insert(e.1);
            if let Some(c) = k.fns.get(e.0) {
                at.get_mut(e.0).unwrap().extend(c.calls.iter().filter(|(t, _, _)| *t == g.id).map(|(_, l, _)| *l));
            }
        }
        let sites: Vec<String> = at
            .iter()
            .map(|(c, ls)| {
                let ls: Vec<String> = ls.iter().map(usize::to_string).collect();
                format!("{} at {}:{}", short(c), k.rel(&k.fns[*c].file), ls.join(","))
            })
            .collect();
        let n = sites.len();
        let shown = if full { n } else { n.min(6) };
        out.push_str(&format!(
            "  by {}  ({}:{}), called in {}{}\n",
            g.id.trim_start_matches("crate::"),
            k.rel(&g.file),
            g.line,
            if n == 0 { "no function of this crate".to_string() } else { sites[..shown].join("; ") },
            if shown < n { format!("; and {} more (`fnreach callers {}`)", n - shown, g.id.trim_start_matches("crate::")) } else { String::new() }
        ));
    }
    direct.sort();
    direct.dedup();
    let cap = if full { direct.len() } else { direct.len().min(10) };
    for (c, l) in &direct[..cap] {
        out.push_str(&format!("  directly in {}  ({}:{l})\n", c.trim_start_matches("crate::"), k.rel(&k.fns[*c].file)));
    }
    if cap < direct.len() {
        out.push_str(&format!("  ... {} more made directly (--full)\n", direct.len() - cap));
    }
    out
}

pub fn callers(k: &Crate, id: &str, depth: usize, full: bool) -> Result<String, String> {
    // A function of another crate (`cargo_util::paths::remove_dir_all`): this crate's calls of
    // it, as far as they are recorded (calls that lead to an effect).
    let (id, ext) = match find_node(k, id) {
        Ok(i) => (i, None),
        Err(e) => {
            let want = id.trim().trim_start_matches("::");
            let mut by: BTreeMap<&str, BTreeSet<usize>> = BTreeMap::new();
            for f in k.fns.values() {
                let direct = f.direct.iter().map(|(_, p, l)| (p, *l));
                // A call fnreach cannot see into (a dependency not on this machine) is a hole: "`p`, in ..".
                let holes = f.holes.iter().filter_map(|h| Some((h.what.strip_prefix('`')?.split('`').next()?, h.line)));
                let calls = f.ext_calls.iter().map(|(p, l)| (p.as_str(), *l));
                for (p, l) in f.ext_sites.iter().map(|(_, p, l, _, _)| (p.as_str(), *l)).chain(direct.map(|(p, l)| (p.as_str(), l))).chain(holes).chain(calls) {
                    if p == want || p.ends_with(&format!("::{want}")) {
                        by.entry(f.id.as_str()).or_default().insert(l);
                    }
                }
            }
            if by.is_empty() {
                return Err(e);
            }
            (want.to_string(), Some(by))
        }
    };
    let rev_all = reverse(k);
    let inside: BTreeSet<String> = members(k, &id).into_iter().collect();
    // The callers that can get here with the values they pass (see `Live`).
    let targets: BTreeSet<&str> = match &ext {
        Some(by) => by.keys().copied().collect(),
        None => inside.iter().filter_map(|s| k.fns.get_key_value(s).map(|(n, _)| n.as_str())).collect(),
    };
    let lv = live(k, &rev_all, &targets);
    let rev: HashMap<&str, Vec<Edge>> = rev_all
        .iter()
        .map(|(g, es)| (*g, es.iter().filter(|(c, _, _)| lv.lines.contains_key(&(*c, *g))).copied().collect()))
        .collect();
    let is_mod = k.modules.contains_key(&id);
    let mut out = String::new();
    let mut lines = 0;
    let mut cut = false;
    let mut seen: BTreeSet<&str> = BTreeSet::new();

    fn up<'a>(
        k: &'a Crate,
        rev: &HashMap<&str, Vec<Edge<'a>>>,
        id: &str,
        d: usize,
        depth: usize,
        skip: &BTreeSet<String>,
        seen: &mut BTreeSet<&'a str>,
        out: &mut String,
        lines: &mut usize,
        cut: &mut bool,
        full: bool,
        live: &HashMap<(&'a str, &'a str), BTreeSet<usize>>,
    ) {
        let edges: Vec<&Edge> = rev.get(id).into_iter().flatten().filter(|e| !skip.contains(e.0)).collect();
        let n_weak = edges.iter().filter(|e| weak(e.2)).count();
        for &&(c, line, hop) in &edges {
            if weak(hop) && n_weak > WEAK_CAP && !full {
                let ind = "  ".repeat(d);
                let names: Vec<&str> = edges.iter().filter(|e| weak(e.2)).map(|e| e.0.trim_start_matches("crate::")).collect();
                out.push_str(&format!(
                    "{ind}<- and {n_weak} possible callers, each linked by method name only or as one of several implementations of a trait from elsewhere (the receiver's type is not known; --full lists them): {}\n",
                    if names.len() > 8 { format!("{}, ...", names[..8].join(", ")) } else { names.join(", ") }
                ));
                *lines += 1;
                break;
            }
            if *lines >= MAX_LINES {
                *cut = true;
                return;
            }
            let ind = "  ".repeat(d);
            // Every call of it in the caller, by line, with the condition each is under: what
            // tells a caller that can reach it from one that does.
            let all: BTreeSet<usize> = match live.iter().find(|((a, b), _)| *a == c && *b == id) {
                Some((_, ls)) => ls.clone(),
                None => k.fns[c].calls.iter().filter(|(t, _, _)| t == id).map(|(_, l, _)| *l).chain([line]).collect(),
            };
            // Below the first level, name what is called: "calls it" read as a call of the function
            // asked about, and an agent listed the callers of a caller as its call sites.
            let callee = if d == 1 { "it".to_string() } else { short(id) };
            let verb = if hop == Hop::Value { format!("takes {callee} as a value") } else { format!("calls {callee}") };
            let mut l = format!("{ind}<- {c}  ({verb} {}){}", sites(k, c, &all), hop_note(hop));
            let n_up = rev.get(c).map_or(0, |v| v.iter().filter(|e| !skip.contains(e.0)).count());
            let expand = d + 1 < depth;
            let again = seen.contains(c);
            if again && n_up > 0 {
                l.push_str("  (its callers are listed above)");
            } else if !expand && n_up > 0 {
                l.push_str(&format!("  (+{n_up} caller{})", if n_up == 1 { "" } else { "s" }));
            }
            out.push_str(&l);
            out.push('\n');
            *lines += 1;
            if !again && expand {
                seen.insert(c);
                up(k, rev, c, d + 1, depth, skip, seen, out, lines, cut, full, live);
            }
        }
    }

    if is_mod {
        out.push_str(&format!("calls into module {id} from outside it:\n"));
        for f in &inside {
            let n = rev.get(f.as_str()).map_or(0, |v| v.iter().filter(|e| !inside.contains(e.0)).count());
            if n == 0 {
                continue;
            }
            if lines >= MAX_LINES {
                cut = true;
                break;
            }
            out.push_str(&format!("{f}\n"));
            lines += 1;
            up(k, &rev, f, 1, depth, &inside, &mut seen, &mut out, &mut lines, &mut cut, full, &lv.lines);
        }
    } else if let Some(by) = &ext {
        out.push_str(&format!(
            "{id}  (a function of another crate: the calls of it found here, among this crate's calls that lead to an effect)\n"
        ));
        for (c, ls) in by {
            if lines >= MAX_LINES {
                cut = true;
                break;
            }
            let first = *ls.iter().next().unwrap();
            let more: String = ls.iter().skip(1).map(|l| format!(", {l}")).collect();
            let n_up = rev.get(c).map_or(0, |v| v.len());
            let mut l = format!("  <- {c}  (calls it at {}{more})", site(k, c, first));
            if depth <= 1 && n_up > 0 {
                l.push_str(&format!("  (+{n_up} caller{})", if n_up == 1 { "" } else { "s" }));
            }
            out.push_str(&l);
            out.push('\n');
            lines += 1;
            if depth > 1 && seen.insert(c) {
                up(k, &rev, c, 2, depth + 1, &inside, &mut seen, &mut out, &mut lines, &mut cut, full, &lv.lines);
            }
        }
        if cut {
            out.push_str(&format!("... more not shown (output is capped at {MAX_LINES} lines; use a smaller depth, or ask for one caller)\n"));
        }
        return Ok(out);
    } else {
        let f = &k.fns[&id];
        out.push_str(&format!("{id}  ({}:{})\n", k.rel(&f.file), f.line));
        seen.insert(&f.id);
        up(k, &rev, &id, 1, depth, &inside, &mut seen, &mut out, &mut lines, &mut cut, full, &lv.lines);
    }
    if cut {
        out.push_str(&format!("... more not shown (output is capped at {MAX_LINES} lines; use a smaller depth, or ask for one caller)\n"));
    }
    if let Some(f) = k.fns.get(&id) {
        out.push_str(&same_value(k, f, &rev_all, full));
    }

    // Every transitive caller, by module, nearest first.
    let mut dist: BTreeMap<&str, usize> = BTreeMap::new();
    let mut q: VecDeque<(&str, usize)> = inside.iter().map(|s| (s.as_str(), 0)).collect();
    while let Some((cur, d)) = q.pop_front() {
        for &(c, _, _) in rev.get(cur).into_iter().flatten() {
            if !inside.contains(c) && !dist.contains_key(c) {
                dist.insert(c, d + 1);
                q.push_back((c, d + 1));
            }
        }
    }
    // The functions the values passed rule out: they call the way here, never with a value
    // the call on the way is made for.
    let mut blind: BTreeSet<&str> = BTreeSet::new();
    let mut q: VecDeque<&str> = inside.iter().map(String::as_str).collect();
    while let Some(cur) = q.pop_front() {
        for &(c, _, _) in rev_all.get(cur).into_iter().flatten() {
            if !inside.contains(c) && blind.insert(c) {
                q.push_back(c);
            }
        }
    }
    let left_out = blind.iter().filter(|c| !dist.contains_key(*c)).count();
    let left_note = if left_out == 0 {
        String::new()
    } else {
        let mut near: Vec<(&str, usize)> = inside.iter().map(|s| (s.as_str(), 0)).chain(dist.iter().map(|(c, d)| (*c, *d))).collect();
        near.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(b.0)));
        let mut why: Vec<String> = vec![];
        for (g, _) in near {
            let Some(rg) = lv.req.get(g) else { continue };
            for &(c, _, _) in rev_all.get(g).into_iter().flatten() {
                if why.len() < 2 && !lv.lines.contains_key(&(c, g)) {
                    why.extend(via(k, c, g, rg).why);
                }
            }
        }
        format!(
            "not counted: {left_out} function{} that call the way here only with a value the call is not made for{}\n",
            if left_out == 1 { "" } else { "s" },
            if why.is_empty() { String::new() } else { format!(" ({})", why.join("; ")) }
        )
    };
    if dist.is_empty() {
        out.push_str(&format!("no callers ({SCOPE_NOTE})\n{left_note}"));
        return Ok(out);
    }
    // The same, through plain calls only (no dynamic calls or drops).
    let mut certain: BTreeSet<&str> = BTreeSet::new();
    let mut q: VecDeque<&str> = inside.iter().map(String::as_str).collect();
    while let Some(cur) = q.pop_front() {
        for &(c, _, _) in rev.get(cur).into_iter().flatten() {
            let plain = k.fns[c].calls.iter().any(|(t, _, h)| t == cur && *h == Hop::Call);
            if plain && !inside.contains(c) && certain.insert(c) {
                q.push_back(c);
            }
        }
    }
    let mut by_mod: BTreeMap<&str, usize> = BTreeMap::new();
    for c in dist.keys() {
        *by_mod.entry(k.fns[*c].module.as_str()).or_default() += 1;
    }
    let mut mods: Vec<(&str, usize)> = by_mod.into_iter().collect();
    mods.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    let shown: Vec<String> = mods.iter().take(20).map(|(m, n)| format!("{m} ({n})")).collect();
    let more = if mods.len() > 20 { format!(", and {} more modules", mods.len() - 20) } else { String::new() };
    let how = if certain.len() == dist.len() {
        "all through plain calls".to_string()
    } else {
        format!(
            "{} through plain calls only; the other {} have a dynamic call or a drop on the way",
            certain.len(),
            dist.len() - certain.len()
        )
    };
    out.push_str(&format!(
        "\nall transitive callers (each can reach it; the conditions on the way decide whether it does): {} functions ({how}), in {} modules: {}{more}\n",
        dist.len(),
        mods.len(),
        shown.join(", ")
    ));
    let mut public: Vec<(&str, usize)> =
        dist.iter().filter(|(c, _)| k.fns[**c].is_pub && k.fns[**c].trait_impl.is_none()).map(|(c, d)| (*c, *d)).collect();
    public.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(b.0)));
    if !public.is_empty() {
        let shown: Vec<&str> = public.iter().take(15).map(|(c, _)| *c).collect();
        let more = if public.len() > 15 { format!(", and {} more", public.len() - 15) } else { String::new() };
        out.push_str(&format!("public functions among them ({}, nearest first): {}{more}\n", public.len(), shown.join(", ")));
    }
    out.push_str(&left_note);
    out.push_str(&format!("({SCOPE_NOTE})\n"));
    Ok(out)
}

/// `fnreach path FROM TO`: a shortest call chain from FROM to TO, with the call site of each
/// hop. Either end may be a module, meaning any function in it.
pub fn path(k: &Crate, from: &str, to: &str) -> Result<String, String> {
    let from = find_node(k, from)?;
    let to = find_node(k, to)?;
    let src = members(k, &from);
    let dst: BTreeSet<String> = members(k, &to).into_iter().collect();
    if src.is_empty() || dst.is_empty() {
        return Err(format!("`{}` has no functions", if src.is_empty() { &from } else { &to }));
    }
    let found = bfs(k, &src, &dst, true);
    let mut out = String::new();
    match found {
        Some(chain) => {
            let first = &k.fns[&chain[0].0];
            out.push_str(&format!("{}  ({}:{})\n", first.id, k.rel(&first.file), first.line));
            for w in chain.windows(2) {
                let (prev, _, _) = &w[0];
                let (cur, line, hop) = &w[1];
                out.push_str(&format!("  -> {cur}  ({} {}){}\n", via_note(*hop), site(k, prev, *line), hop_note(*hop)));
            }
            let n = chain.len() - 1;
            out.push_str(&format!("{n} call{} (a shortest chain; there may be others)\n", if n == 1 { "" } else { "s" }));
        }
        None => {
            out.push_str(&format!("no call path from {from} to {to}"));
            let back: BTreeSet<String> = src.iter().cloned().collect();
            if let Some(chain) = bfs(k, &src, &dst, false) {
                out.push_str(&format!(" for the values passed on the way\n  {}", blocked(k, &chain)));
            } else if bfs(k, &dst.iter().cloned().collect::<Vec<_>>(), &back, true).is_some() {
                out.push_str(&format!(" (but {to} reaches {from}; ask for that path)"));
            }
            out.push_str(&format!("\n({SCOPE_NOTE}; calls through function pointers are not followed)\n"));
        }
    }
    Ok(out)
}

/// The function of a dependency that `name` names, in the summaries of `ext`: the full path,
/// or one path that ends in `::name`.
pub fn find_ext(ext: &crate::analyze::Extern, name: &str) -> Option<String> {
    if ext.contains_key(name) {
        return Some(name.to_string());
    }
    let tail = format!("::{name}");
    let mut hits: Vec<&String> = ext.keys().filter(|p| !p.contains(' ') && p.ends_with(&tail)).collect();
    hits.sort_by_key(|p| (p.len(), p.as_str()));
    let first = *hits.first()?;
    // One function under several paths (a `use` of it elsewhere in its crate): the same place.
    let at = |p: &str| ext.get(&format!("at {p}")).cloned();
    (hits.len() == 1 || (at(first).is_some() && hits.iter().all(|p| at(p) == at(first)))).then(|| first.clone())
}

/// A function of another crate (std's included) that this crate calls, by its path or a
/// unique tail of it (`fs::remove_file`).
pub fn find_called(k: &Crate, name: &str) -> Option<String> {
    let tail = format!("::{}", name.trim_start_matches("::"));
    let hits: BTreeSet<&str> =
        k.fns.values().flat_map(|f| f.ext_calls.iter().map(|(p, _)| p.as_str())).filter(|p| *p == name || p.ends_with(&tail)).collect();
    let mut it = hits.into_iter();
    let first = it.next()?;
    it.next().is_none().then(|| first.to_string())
}

/// `path` to a function of a dependency: the shortest chain to a call of it that has an
/// effect (calls without effects are not recorded), as `path` prints it.
pub fn path_ext(k: &Crate, from: &str, to: &str) -> Result<String, String> {
    let from = find_node(k, from)?;
    let src = members(k, &from);
    // A call of `to` itself, or of a function whose chain in its own crate goes through it.
    let hit = |p: &str, chain: &str| p == to || chain.split(" -> ").any(|h| h.split(' ').next() == Some(to));
    let dst: BTreeSet<String> = k
        .fns
        .values()
        .filter(|f| f.ext_sites.iter().any(|(_, p, _, _, c)| hit(p, c)) || f.ext_calls.iter().any(|(p, _)| p == to))
        .map(|f| f.id.clone())
        .collect();
    let Some(chain) = bfs(k, &src, &dst, true) else {
        return Ok(format!(
            "not recorded: fnreach has no chain from {from} to {to}. This is not a proof that there is none. \r
             Inside a dependency fnreach keeps only the chains to where effects happen, so it finds `{to}` \r
             only on one of those, or where this crate calls it directly and the call has an effect. \r
             `show {to}` gives its own chains; read the dependency's code for its other callers.
"
        ));
    };
    let first = &k.fns[&chain[0].0];
    let mut out = format!("{}  ({}:{})\n", first.id, k.rel(&first.file), first.line);
    for w in chain.windows(2) {
        let (prev, _, _) = &w[0];
        let (cur, line, hop) = &w[1];
        out.push_str(&format!("  -> {cur}  ({} {}){}\n", via_note(*hop), site(k, prev, *line), hop_note(*hop)));
    }
    let last = &chain[chain.len() - 1].0;
    let (_, p, line, _, c) = k.fns[last].ext_sites.iter().find(|(_, p, _, _, c)| hit(p, c)).unwrap();
    out.push_str(&format!("  -> {p}  (call at {})\n", site(k, last, *line)));
    if p != to {
        let inside: Vec<&str> = c.split(" -> ").take_while(|h| h.split(' ').next() != Some(to)).collect();
        out.push_str(&format!("  -> {} -> {to}  (inside the dependency)\n", inside.join(" -> ")));
    }
    out.push_str(&format!("{} calls in this crate (a shortest chain; there may be others)\n", chain.len()));
    Ok(out)
}

/// A function on a chain, and the values of its parameters that the chain settles.
type State = (String, Vec<(String, ArgLit)>);

/// The parameters of `t` whose value is known when `cur` calls it with `args`: the literal
/// arguments, and what `cur` passes on of its own. A closure written in `cur` sees `cur`'s.
fn passed_on(k: &Crate, cur: &State, t: &str, args: &Option<CallArgs>) -> Vec<(String, ArgLit)> {
    let g = &k.fns[t];
    let mut fixed = if g.owner.as_deref() == Some(cur.0.as_str()) {
        cur.1.clone()
    } else {
        args.as_ref().map(|a| crate::analyze::fixed_params(g, a, &cur.1)).unwrap_or_default()
    };
    fixed.sort();
    fixed.dedup();
    fixed
}

/// Shortest chain of (function, line of the call that reached it, hop) from any of `src`
/// to any of `dst`. Certain calls are preferred: `Drop` edges are only used when there is
/// no chain without them. With `values`, a call made only for some values of a parameter
/// (`match action: Action::Login(..)`) is not taken on a chain that passed another.
fn bfs(k: &Crate, src: &[String], dst: &BTreeSet<String>, values: bool) -> Option<Vec<(String, usize, Hop)>> {
    if let Some(s) = src.iter().find(|s| dst.contains(*s)) {
        return Some(vec![(s.clone(), 0, Hop::Call)]);
    }
    let starts: BTreeSet<&str> = src.iter().map(String::as_str).collect();
    for (allow_drop, allow_value) in [(false, false), (true, false), (true, true)] {
        let mut prev: BTreeMap<State, (State, usize, Hop)> = BTreeMap::new();
        let mut q: VecDeque<State> = src.iter().map(|s| (s.clone(), vec![])).collect();
        while let Some(cur) = q.pop_front() {
            let f = &k.fns[&cur.0];
            // The first hop recorded for each (callee, line): a function can have thousands of calls.
            let hops: HashMap<(&str, usize), Hop> = f.calls.iter().rev().map(|(t, l, h)| ((t.as_str(), *l), *h)).collect();
            for (targets, line, guard, args) in &f.call_sites {
                if guard.iter().any(|(n, want)| cur.1.iter().any(|(m, lit)| m == n && !want.admits(lit))) {
                    continue;
                }
                for t in targets {
                    let hop = hops.get(&(t.as_str(), *line)).copied().unwrap_or(Hop::Call);
                    if (hop == Hop::Drop && !allow_drop) || (hop == Hop::Value && !allow_value) || starts.contains(t.as_str()) {
                        continue;
                    }
                    let next: State = (t.clone(), if values { passed_on(k, &cur, t, args) } else { vec![] });
                    if prev.contains_key(&next) {
                        continue;
                    }
                    prev.insert(next.clone(), (cur.clone(), *line, hop));
                    if dst.contains(t) {
                        let mut chain = vec![];
                        let mut at = next;
                        while let Some((p, line, hop)) = prev.get(&at) {
                            chain.push((at.0.clone(), *line, *hop));
                            at = p.clone();
                        }
                        chain.push((at.0, 0, Hop::Call));
                        chain.reverse();
                        return Some(chain);
                    }
                    q.push_back(next);
                }
            }
        }
    }
    None
}

/// Where a chain that exists in the graph stops once the values passed along it are followed.
fn blocked(k: &Crate, chain: &[(String, usize, Hop)]) -> String {
    let mut cur: State = (chain[0].0.clone(), vec![]);
    // Who passed each value that is known: the parameter -> (the function, the line).
    let mut origin: BTreeMap<String, (String, usize)> = BTreeMap::new();
    for w in chain.windows(2) {
        let (t, line, _) = &w[1];
        let f = &k.fns[&cur.0];
        let Some((_, _, guard, args)) = f.call_sites.iter().find(|(ts, l, _, _)| l == line && ts.contains(t)) else { break };
        if let Some((n, _)) = guard.iter().find(|(n, want)| cur.1.iter().any(|(m, lit)| m == n && !want.admits(lit))) {
            let lit = &cur.1.iter().find(|(m, _)| m == n).unwrap().1;
            let by = origin.get(n).map(|(p, l)| format!(" (passed by {p} at {})", site(k, p, *l))).unwrap_or_default();
            return format!(
                "the shortest chain in the graph stops in {}: it is called with `{n}` = `{}`{by}, and its call of {t} is {}",
                cur.0,
                lit_text(lit),
                sites(k, &cur.0, &BTreeSet::from([*line]))
            );
        }
        let g = &k.fns[t];
        let mut next_origin = BTreeMap::new();
        if g.owner.as_deref() == Some(cur.0.as_str()) {
            next_origin = origin.clone();
        } else if let Some(a) = args {
            let shift = (a.path_call && g.is_method) as usize;
            let name = |pos: usize| pos.checked_sub(shift).and_then(|p| g.params.iter().find(|(q, _)| *q == p)).map(|(_, n)| n.clone());
            for (pos, _) in &a.lits {
                if let Some(n) = name(*pos) {
                    next_origin.insert(n, (cur.0.clone(), *line));
                }
            }
            for (pos, p) in &a.fwd {
                if let (Some(n), Some(o)) = (name(*pos), origin.get(p)) {
                    next_origin.insert(n, o.clone());
                }
            }
        }
        cur = (t.clone(), passed_on(k, &cur, t, args));
        origin = next_origin;
    }
    "a call on the shortest chain in the graph is made only for other values".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::path::Path;

    fn demo() -> Crate {
        let mut k = crate::parse::load_crate(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../demo/notes")).unwrap();
        crate::analyze::analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        k
    }

    #[test]
    fn names_resolve_by_tail_and_crate_name() {
        let k = demo();
        assert_eq!(find_node(&k, "storage::append").unwrap(), "crate::storage::append");
        assert_eq!(find_node(&k, "notes::storage::append").unwrap(), "crate::storage::append");
        assert!(find_node(&k, "no_such_fn").is_err());
    }

    #[test]
    fn callers_and_path() {
        let k = demo();
        let c = callers(&k, "storage::append", 3, false).unwrap();
        assert!(c.contains("<- crate::cli::run  (calls it at src/cli.rs:"), "{c}");
        assert!(c.contains("    <- crate::main"), "{c}");
        let p = path(&k, "crate::main", "storage::append").unwrap();
        assert!(p.contains("-> crate::cli::run") && p.contains("-> crate::storage::append"), "{p}");
        assert!(path(&k, "storage::append", "crate::main").unwrap().starts_with("no call path"));
    }

    /// A call made in some arms of a `match` on a parameter is not reached by a caller that
    /// passes another variant, directly or through a function that passes it on.
    #[test]
    fn values_passed_are_followed() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-values-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]
name = \"demo\"
version = \"0.1.0\"
").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub enum Action { Get, Login(String), Logout }
fn save() { std::fs::write("creds", "").ok(); }
fn perform(action: &Action) {
    match action {
        Action::Get => { std::env::var("TOKEN").ok(); }
        Action::Login(_) => save(),
        Action::Logout => save(),
    }
}
fn act(action: Action) { perform(&action); }
pub fn token() { act(Action::Get); }
pub fn login(t: String) { act(Action::Login(t)); }
pub fn logout() { act(Action::Logout); }
// A local under the parameter's name: nothing is concluded from the argument.
fn shadowed(action: Option<Action>) {
    let action = action.unwrap_or(Action::Logout);
    match action {
        Action::Logout => save(),
        _ => {}
    }
}
pub fn uses_shadowed() { shadowed(Some(Action::Get)); }
fn maybe(dir: Option<&str>) {
    if let Some(d) = dir { std::fs::create_dir_all(d).ok(); }
}
pub fn without() { maybe(None); }
pub fn with() { maybe(Some("x")); }
fn rest(action: Action) {
    match action {
        Action::Get => {}
        _ => save(),
    }
}
pub fn rest_get() { rest(Action::Get); }
pub fn rest_logout() { rest(Action::Logout); }
// A wrapper that derefs to the enum matched: its own name says nothing of the variant.
pub struct Wrapped(Action);
impl std::ops::Deref for Wrapped { type Target = Action; fn deref(&self) -> &Action { &self.0 } }
fn through(w: Wrapped) {
    match *w {
        Action::Logout => save(),
        _ => {}
    }
}
pub fn wraps() { through(Wrapped(Action::Logout)); }
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        crate::analyze::analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        std::fs::remove_dir_all(&dir).ok();
        let has = |f: &str, e: &str| k.fns[f].effects.contains_key(e);
        assert!(has("crate::token", "env") && !has("crate::token", "fs.write"), "{:?}", k.fns["crate::token"].effects.keys());
        assert!(has("crate::login", "fs.write") && has("crate::logout", "fs.write"));
        assert!(has("crate::uses_shadowed", "fs.write"));
        assert!(!has("crate::without", "fs.write") && has("crate::with", "fs.write"));
        assert!(!has("crate::rest_get", "fs.write") && has("crate::rest_logout", "fs.write"));
        assert!(has("crate::wraps", "fs.write"));
        let c = callers(&k, "save", 16, false).unwrap();
        assert!(c.contains("<- crate::login") && c.contains("<- crate::logout") && c.contains("<- crate::uses_shadowed"), "{c}");
        assert!(c.contains("<- crate::rest_logout") && !c.contains("<- crate::rest_get"), "{c}");
        assert!(!c.contains("<- crate::token"), "{c}");
        assert!(c.contains("not counted: 2 functions") && c.contains("passes `Action::Get` to act"), "{c}");
        let p = path(&k, "crate::token", "save").unwrap();
        assert!(p.starts_with("no call path") && p.contains("for the values passed") && p.contains("`action` = `Action::Get`"), "{p}");
        assert!(path(&k, "crate::login", "save").unwrap().contains("-> crate::save"));
    }

    /// `show` lists where a function returns an error, panics or warns, with the condition and
    /// the message, in its closures too, before the effects.
    #[test]
    fn show_lists_errors_and_warnings() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-exits-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub struct Shell;
impl Shell { pub fn warn(&mut self, m: String) { eprintln!("{m}"); } }
pub fn check(name: &str, sh: &mut Shell) -> Result<(), String> {
    if name.is_empty() {
        return Err("name cannot be empty".to_string());
    }
    if name == "test" {
        anyhow::bail!("invalid name `{}`: \
                       it is reserved", name);
    }
    anyhow::ensure!(name.len() < 64, "too long");
    if name.contains('X') {
        sh.warn(format!("`{}` is not lowercase", name));
    }
    std::fs::write(name, "").with_context(|| format!("failed to write `{}`", name))?;
    let _ = Some(1).map(|v| if v > 1 { panic!("no") } else { v });
    Ok(())
}
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        crate::analyze::analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let spec = crate::spec::Spec { effect_rules: BTreeMap::new(), nodes: BTreeMap::new() };
        let out = crate::render::show(&k, &spec, &[], "crate::check", &Default::default()).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        let at = out.find("errors and warnings (6,").unwrap_or_else(|| panic!("{out}"));
        assert!(at < out.find("\neffects (").unwrap(), "{out}");
        for l in [
            "  6  Err(..)  under `if name.is_empty()`  \"name cannot be empty\"",
            "  9  bail!  under `if name == \"test\"`  \"invalid name `{}`: it is reserved\"",
            "  12  ensure!  under `unless name.len() < 64`  \"too long\"",
            "  14  .warn(..)  under `if name.contains('X')`  \"`{}` is not lowercase\"",
            "  16  .with_context(..)  \"failed to write `{}`\"",
            "  17  panic!  under `if v > 1`  \"no\"",
        ] {
            assert!(out.contains(&format!("{l}\n")), "{l}\n{out}");
        }
    }

    /// `callers` of a helper that makes an error: the other helpers and the places that make
    /// the same variant, which its callers do not include.
    #[test]
    fn callers_names_other_makers_of_the_same_value() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-made-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub enum Kind { Lib, Remote }
pub enum Error { GoAway(u8, Kind), Io }
impl Error {
    pub fn go_away(r: u8) -> Self {
        Self::GoAway(r, Kind::Lib)
    }
    pub fn go_away_data(r: u8, d: u8) -> Self {
        Error::GoAway(r + d, Kind::Lib)
    }
}
pub fn a() -> Error { Error::go_away(1) }
pub fn b() -> Error { Error::go_away_data(1, 2) }
pub fn c(x: u8) -> Result<(), Error> {
    if x > 3 {
        return Err(Error::GoAway(x, Kind::Remote));
    }
    match Error::Io { Error::GoAway(..) => Ok(()), _ => Ok(()) }
}
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        crate::analyze::analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let out = callers(&k, "go_away", 3, false).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        for l in [
            "the same `Error::GoAway` is also made without `Error::go_away`",
            "  by Error::go_away_data  (src/lib.rs:8), called in b at src/lib.rs:13\n",
            "  directly in c  (src/lib.rs:16)\n",
        ] {
            assert!(out.contains(l), "{l}\n{out}");
        }
        assert!(!out.contains("(src/lib.rs:18)"), "{out}");
    }

    /// `log`/`tracing` macros, stubs, `.error("..")` on any receiver (not a setter's `.error(e)`),
    /// and the calls of this crate that error themselves.
    #[test]
    fn show_lists_logged_errors_and_erring_callees() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-exits2-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("Cargo.toml"), "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("src/lib.rs"),
            r#"
pub struct Diag;
impl Diag { pub fn error(&mut self, m: &str) {} }
pub struct B;
impl B { pub fn error(self, e: u8) -> B { self } }
fn parse(s: &str) -> Result<u8, String> {
    if s.is_empty() {
        return Err("empty".into());
    }
    Ok(1)
}
pub fn run(s: &str, d: &mut Diag, b: B) -> Result<(), String> {
    let n = parse(s)?;
    if n > 3 {
        log::warn!("big: {}", n);
    }
    tracing::error!(target: "x", "bad {}", n);
    d.error("oops");
    let _ = b.error(n);
    if n == 9 {
        todo!("nine")
    }
    Ok(())
}
"#,
        )
        .unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        crate::analyze::analyze(&mut k, &BTreeMap::new(), None, &Default::default());
        let spec = crate::spec::Spec { effect_rules: BTreeMap::new(), nodes: BTreeMap::new() };
        let out = crate::render::show(&k, &spec, &[], "crate::run", &Default::default()).unwrap();
        std::fs::remove_dir_all(&dir).ok();
        assert!(out.contains("errors and warnings (4,"), "{out}");
        for l in [
            "  15  warn!  under `if n > 3`  \"big: {}\"",
            "  18  .error(..)  \"oops\"",
            "  21  todo!  under `if n == 9`  \"nine\"",
            "calls in this crate that error, panic or warn themselves (1, by line; `fnreach show NAME` lists them):\n  parse  at 13  (1)",
        ] {
            assert!(out.contains(&format!("{l}\n")), "{l}\n{out}");
        }
        assert!(out.contains("  17  error!  \"x\"") || out.contains("  17  error!  \"bad {}\""), "{out}");
        assert!(!out.contains("  19  .error"), "{out}");
    }

    /// A call into another crate of the workspace is listed with where the function is; `show`
    /// on it gives its errors and the calls it makes in its crate, under any of its paths.
    #[test]
    fn workspace_crates_errors_and_calls() {
        let dir = std::env::temp_dir().join(format!("fnreach-test-ws-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::create_dir_all(dir.join("names/src")).unwrap();
        std::fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname = \"app\"\nversion = \"0.1.0\"\n\n[dependencies]\nnames = { path = \"names\" }\n",
        )
        .unwrap();
        std::fs::write(dir.join("names/Cargo.toml"), "[package]\nname = \"names\"\nversion = \"0.1.0\"\n").unwrap();
        std::fs::write(
            dir.join("names/src/lib.rs"),
            r#"
pub mod rules;
pub use rules::Name;
"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("names/src/rules.rs"),
            r#"pub struct Name(String);
impl Name {
    pub fn new(s: &str) -> Result<Name, String> {
        validate(s)?;
        Ok(Name(s.to_string()))
    }
}
fn validate(s: &str) -> Result<(), String> {
    if s.is_empty() {
        return Err("name cannot be empty".into());
    }
    Ok(())
}
"#,
        )
        .unwrap();
        std::fs::write(dir.join("src/lib.rs"), "pub fn make(s: &str) {\n    let _ = names::Name::new(s);\n}\n").unwrap();
        let mut k = crate::parse::load_crate(&dir).unwrap();
        let mut w = vec![];
        let ext = crate::deps::load(&dir, &dir, &dir, &BTreeMap::new(), None, &mut w);
        crate::analyze::analyze(&mut k, &BTreeMap::new(), None, &ext);
        let spec = crate::spec::Spec { effect_rules: BTreeMap::new(), nodes: BTreeMap::new() };
        let o = crate::render::ShowOpts { ext: Some(&ext), ..Default::default() };
        let out = crate::render::show(&k, &spec, &[], "crate::make", &o).unwrap();
        let new = find_ext(&ext, "Name::new");
        let validate = find_ext(&ext, "validate").map(|p| crate::render::show_ext(&ext, &p, None));
        std::fs::remove_dir_all(&dir).ok();
        assert!(out.contains("calls into the workspace's other crates (1;"), "{out}");
        assert!(out.contains("Name::new  at 2  (defined at names/src/rules.rs:3; errors and warnings in it and the calls it makes in its crate: 1)\n"), "{out}");
        assert!(out.contains("    names/src/rules.rs:10  Err(..)  under `if s.is_empty()`  \"name cannot be empty\"  (in rules::validate)\n"), "{out}");
        let new = new.expect("`Name::new` under its two paths is one function");
        let shown = crate::render::show_ext(&ext, &new, None);
        assert!(shown.contains("defined at names/src/rules.rs:3\n"), "{shown}");
        assert!(shown.contains("  names::rules::validate  at 4  (errors and warnings in it and below: 1)\n"), "{shown}");
        let validate = validate.unwrap();
        assert!(validate.contains("  10  Err(..)  under `if s.is_empty()`  \"name cannot be empty\"\n"), "{validate}");
    }
}
