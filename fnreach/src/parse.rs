//! Loads a crate's module tree with `syn` and extracts per-function raw facts:
//! signature, doc, body hash, referenced paths, method calls and the effects
//! that are visible syntactically (macros, `unsafe`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use quote::ToTokens;
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::visit_mut::VisitMut;

use crate::hash::hash_str;
use crate::model::*;

thread_local! {
    /// Names a `use .. as ..` gives or hides in the crate being read (both sides).
    static RENAMED: std::cell::RefCell<BTreeSet<String>> = const { std::cell::RefCell::new(BTreeSet::new()) };
}

pub fn load_crate(root: &Path) -> Result<Crate, String> {
    load(root, None, true)
}

/// `load_crate`, leaving out code behind `#[cfg(feature = "..")]` for features not in
/// `features` (a dependency, with the features cargo enables for it).
pub fn load_crate_with(root: &Path, features: Option<&BTreeSet<String>>) -> Result<Crate, String> {
    load(root, features, false)
}

/// `bins`: also read the crate's binaries (`src/main.rs`, `src/bin/`, `[[bin]] path`), each
/// as a module `crate::bin_<name>` of the library, so that `main` is a function like others.
fn load(root: &Path, features: Option<&BTreeSet<String>>, bins: bool) -> Result<Crate, String> {
    RENAMED.with(|s| s.borrow_mut().clear());
    // The library's root file: `[lib] path` in Cargo.toml if set, else src/lib.rs or src/main.rs.
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).ok().and_then(|t| toml::from_str::<toml::Value>(&t).ok());
    let lib_path = manifest.as_ref().and_then(|t| t.get("lib")?.get("path")?.as_str().map(|p| root.join(p)));
    let entry = lib_path
        .into_iter()
        .chain(["lib.rs", "main.rs"].iter().map(|f| root.join("src").join(f)))
        .find(|p| p.exists())
        .ok_or_else(|| {
            let shown = root.display().to_string();
            // `D:\claude\x` given unquoted to a POSIX shell arrives as `D:claudex`.
            let hint = if !root.exists() && shown.len() > 2 && shown.as_bytes()[1] == b':' && !shown[2..].contains(['/', '\\']) {
                " (a path written with backslashes in a POSIX shell such as Git Bash loses them: quote it or use forward slashes)"
            } else {
                ""
            };
            format!("no src/lib.rs or src/main.rs in {shown}{hint}")
        })?;
    let src = entry.parent().unwrap_or(root).to_path_buf();
    let mut file = parse_file(&entry)?;
    let features = features.map(|f| std::rc::Rc::new(f.clone()));
    if let Some(f) = &features {
        CfgFilter(f).visit_file_mut(&mut file);
    }
    let mut k = Crate { root: root.to_path_buf(), modules: BTreeMap::new(), fns: BTreeMap::new(), warnings: vec![], unread: vec![], test_lines: BTreeMap::new(), activated: BTreeSet::new() };
    let cx = ModCtx { path: "crate".into(), parent: None, file: entry.clone(), child_dir: src, inline: false, is_pub: true, features, bin: None };
    walk_module(&mut k, cx, &file.attrs, &file.items)?;
    if bins {
        let package = manifest.as_ref().and_then(|t| t.get("package")?.get("name")?.as_str()).unwrap_or("main").to_string();
        let lib = manifest.as_ref().and_then(|t| t.get("lib")?.get("name")?.as_str()).unwrap_or(&package).replace('-', "_");
        for (name, file) in bin_targets(root, manifest.as_ref(), &package) {
            if file != entry {
                walk_bin(&mut k, &lib, &name, file);
            }
        }
    }
    // A variant imported under another name (`use Action::Login as DoLogin`) does not match
    // itself by name: nothing is concluded from a name that is renamed anywhere in the crate.
    let renamed = RENAMED.with(|s| std::mem::take(&mut *s.borrow_mut()));
    if !renamed.is_empty() {
        for f in k.fns.values_mut() {
            for g in f.guards.values_mut() {
                g.retain(|(_, w)| match w {
                    Want::In(vs) | Want::NotIn(vs) => !vs.iter().any(|v| v.split("::").any(|n| renamed.contains(n))),
                    Want::Is(_) => true,
                });
            }
            for c in f.const_args.values_mut() {
                c.lits.retain(|(_, l)| !matches!(l, ArgLit::Variant(v) if v.split("::").any(|n| renamed.contains(n))));
            }
        }
    }
    Ok(k)
}

/// The binaries of a package: (name, root file).
fn bin_targets(root: &Path, manifest: Option<&toml::Value>, package: &str) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = vec![];
    let main = root.join("src").join("main.rs");
    if main.exists() {
        out.push((package.to_string(), main));
    }
    if let Ok(dir) = std::fs::read_dir(root.join("src").join("bin")) {
        let mut found: Vec<(String, PathBuf)> = dir
            .flatten()
            .filter_map(|e| {
                let p = e.path();
                let stem = p.file_stem()?.to_str()?.to_string();
                if p.is_dir() {
                    let m = p.join("main.rs");
                    m.exists().then_some((stem, m))
                } else {
                    (p.extension()? == "rs").then_some((stem, p))
                }
            })
            .collect();
        found.sort();
        out.extend(found);
    }
    for b in manifest.and_then(|t| t.get("bin")?.as_array().cloned()).unwrap_or_default() {
        let Some(p) = b.get("path").and_then(|p| p.as_str()).map(|p| root.join(p)) else { continue };
        let name = b.get("name").and_then(|n| n.as_str()).or_else(|| p.file_stem()?.to_str()).unwrap_or("bin").to_string();
        if p.exists() && !out.iter().any(|(_, q)| *q == p) {
            out.push((name, p));
        }
    }
    out
}

fn walk_bin(k: &mut Crate, lib: &str, name: &str, file: PathBuf) {
    let module = format!("bin_{}", name.replace(|c: char| !c.is_alphanumeric(), "_"));
    let path = format!("crate::{module}");
    if k.modules.contains_key(&path) {
        return;
    }
    let mut f = match parse_file(&file) {
        Ok(f) => f,
        Err(e) => return k.warnings.push(e),
    };
    let bin = std::rc::Rc::new((lib.to_string(), module));
    BinPaths(&bin).visit_file_mut(&mut f);
    k.modules.get_mut("crate").unwrap().children.push(path.clone());
    let child_dir = file.parent().unwrap_or(Path::new(".")).to_path_buf();
    let cx = ModCtx { path: path.clone(), parent: Some("crate".into()), file, child_dir, inline: false, is_pub: false, features: None, bin: Some(bin) };
    if let Err(e) = walk_module(k, cx, &f.attrs, &f.items) {
        k.warnings.push(e);
        k.modules.get_mut("crate").unwrap().children.retain(|c| c != &path);
    }
}

/// In a binary's files, `<the library's name>::x` is the library (`crate::x` here, where the
/// binary is a module of it) and `crate::x` is the binary's own root (`crate::bin_<name>::x`).
struct BinPaths<'a>(&'a (String, String));

impl BinPaths<'_> {
    fn use_tree(&self, t: &mut syn::UseTree) {
        match t {
            syn::UseTree::Group(g) => g.items.iter_mut().for_each(|t| self.use_tree(t)),
            syn::UseTree::Path(p) if p.ident == self.0 .0.as_str() => p.ident = syn::Ident::new("crate", p.ident.span()),
            syn::UseTree::Path(p) if p.ident == "crate" => {
                let glob = syn::UseTree::Glob(syn::UseGlob { star_token: Default::default() });
                let tree = Box::new(std::mem::replace(&mut *p.tree, glob));
                *p.tree = syn::UseTree::Path(syn::UsePath { ident: syn::Ident::new(&self.0 .1, p.ident.span()), colon2_token: Default::default(), tree });
            }
            _ => {}
        }
    }
}

impl VisitMut for BinPaths<'_> {
    fn visit_path_mut(&mut self, p: &mut syn::Path) {
        if let Some(first) = p.segments.first_mut() {
            if first.ident == self.0 .0.as_str() {
                first.ident = syn::Ident::new("crate", first.ident.span());
                p.leading_colon = None;
            } else if first.ident == "crate" {
                let seg = syn::PathSegment::from(syn::Ident::new(&self.0 .1, first.ident.span()));
                p.segments.insert(1, seg);
            }
        }
        syn::visit_mut::visit_path_mut(self, p);
    }

    fn visit_item_use_mut(&mut self, u: &mut syn::ItemUse) {
        u.leading_colon = None;
        self.use_tree(&mut u.tree);
    }

    fn visit_macro_mut(&mut self, m: &mut syn::Macro) {
        if let Ok(mut args) = m.parse_body_with(Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated) {
            args.iter_mut().for_each(|a| self.visit_expr_mut(a));
            m.tokens = args.to_token_stream();
        }
        syn::visit_mut::visit_macro_mut(self, m);
    }
}

pub fn parse_file(p: &Path) -> Result<syn::File, String> {
    let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
    syn::parse_file(&text).map_err(|e| format!("{}:{}: parse error: {e}", p.display(), e.span().start().line))
}

struct ModCtx {
    path: String,
    parent: Option<String>,
    file: PathBuf,
    child_dir: PathBuf,
    inline: bool,
    is_pub: bool,
    /// The enabled features, when code behind others is left out.
    features: Option<std::rc::Rc<BTreeSet<String>>>,
    /// In a binary read as a module of the library: (the library's name, that module).
    bin: Option<std::rc::Rc<(String, String)>>,
}

fn walk_module(k: &mut Crate, cx: ModCtx, attrs: &[syn::Attribute], items: &[syn::Item]) -> Result<(), String> {
    // Items written inside a macro call (`if_hyper! { mod blocking; }`, `cfg_rt! { .. }`,
    // `cfg_if! { if #[cfg(..)] { .. } }`): read as if written here.
    let expanded;
    let items = if items.iter().any(|i| matches!(i, syn::Item::Macro(m) if macro_items(m).is_some() || rules_items(m).is_some())) {
        expanded = expand_macro_items(items, 0);
        &expanded[..]
    } else {
        items
    };
    let path = cx.path.clone();
    let mut m = Module {
        path: path.clone(),
        parent: cx.parent.clone(),
        file: cx.file.clone(),
        inline: cx.inline,
        is_pub: cx.is_pub,
        doc: doc_of(attrs),
        children: vec![],
        fns: vec![],
        types: vec![],
        uses: BTreeMap::new(),
        globs: vec![],
        fields: BTreeMap::new(),
        owns: BTreeMap::new(),
        derefs: BTreeMap::new(),
        param_fields: BTreeSet::new(),
        aliases: BTreeMap::new(),
        fn_tys: BTreeMap::new(),
        fn_aliases: BTreeMap::new(),
        uses_alt: BTreeMap::new(),
        trait_fns: BTreeMap::new(),
        trait_private: BTreeSet::new(),
        cfg: cfg_label(attrs),
        effects: BTreeMap::new(),
        unsure: BTreeSet::new(),
        unknown: BTreeMap::new(),
        errors: BTreeSet::new(),
        todo: 0,
    };
    let mut subs: Vec<&syn::ItemMod> = vec![];
    let add_fn = |k: &mut Crate, m: &mut Module, (mut f, cls): (Func, Vec<ClosureBody>)| {
        if k.fns.contains_key(&f.id) {
            // e.g. two `From` impls for one type: keep both, distinctly named.
            let mut n = 2;
            while k.fns.contains_key(&format!("{}#{n}", f.id)) {
                n += 1;
            }
            f.id = format!("{}#{n}", f.id);
        }
        add_closures(k, &mut f, cls);
        m.fns.push(f.id.clone());
        k.fns.insert(f.id.clone(), f);
    };
    for item in items {
        match item {
            syn::Item::Mod(im) => {
                if is_cfg_test(&im.attrs) {
                    count_test_lines(k, &cx.file, item);
                    continue;
                }
                let child = format!("{path}::{}", im.ident);
                if m.children.contains(&child) {
                    // `#[cfg(unix)] mod imp; #[cfg(windows)] mod imp;`: keep the first.
                    k.warnings.push(format!("{child}: declared more than once (cfg variants); using the first"));
                    let alt = match (path_attr(&im.attrs), &im.content) {
                        (Some(p), _) => k.rel(&cx.file.parent().unwrap_or(Path::new(".")).join(p)),
                        (None, Some(_)) => format!("{}:{} (an inline module)", k.rel(&cx.file), im.ident.span().start().line),
                        (None, None) => k.rel(&cx.child_dir.join(format!("{}.rs", im.ident))),
                    };
                    k.unread.push((child, alt));
                    continue;
                }
                m.children.push(child);
                subs.push(im);
            }
            syn::Item::Use(u) => {
                let mut uses = BTreeMap::new();
                flatten_use(&u.tree, vec![], &mut uses, &mut m.globs);
                for (name, segs) in uses {
                    // The same name once per `cfg`: all of them are kept.
                    if let Some(old) = m.uses.insert(name.clone(), segs.clone()) {
                        if old != segs {
                            m.uses_alt.entry(name).or_default().push(old);
                        }
                    }
                }
            }
            syn::Item::Fn(f) => {
                if is_test(&f.attrs) || is_cfg_test(&f.attrs) {
                    count_test_lines(k, &cx.file, item);
                    continue;
                }
                let func = make_fn(&path, None, None, None, &f.attrs, &f.vis, &f.sig, &f.block, &cx.file);
                add_fn(k, &mut m, func);
                local_structs(&f.block, &mut m);
            }
            syn::Item::Impl(imp) => {
                if is_cfg_test(&imp.attrs) {
                    count_test_lines(k, &cx.file, item);
                    continue;
                }
                let ty = type_name(&imp.self_ty);
                let tr = imp.trait_.as_ref().map(|(_, p, _)| compact(&p.to_token_stream().to_string()));
                if imp.trait_.as_ref().is_some_and(|(_, p, _)| p.segments.last().is_some_and(|s| s.ident == "Deref")) {
                    let mut g = Generics::new();
                    generics_of(&imp.generics, &mut g);
                    for ii in &imp.items {
                        if let syn::ImplItem::Type(t) = ii {
                            if t.ident == "Target" {
                                if let Some(d) = dty(&t.ty, &g) {
                                    m.derefs.insert(ty.clone(), d);
                                }
                            }
                        }
                    }
                }
                for ii in &imp.items {
                    if let syn::ImplItem::Fn(f) = ii {
                        if is_test(&f.attrs) {
                            continue;
                        }
                        let mut func = make_fn(&path, Some(&ty), tr.as_deref(), Some(&imp.generics), &f.attrs, &f.vis, &f.sig, &f.block, &cx.file);
                        let on_impl = cfg_label(&imp.attrs);
                        if !on_impl.is_empty() {
                            func.0.display = format!("{}  [impl under {on_impl}]", func.0.display);
                            func.0.cfg = if func.0.cfg.is_empty() { on_impl } else { format!("{on_impl}, {}", func.0.cfg) };
                        }
                        add_fn(k, &mut m, func);
                        local_structs(&f.block, &mut m);
                    }
                }
            }
            syn::Item::Struct(s) => add_struct(s, &mut m),
            syn::Item::Enum(s) => add_enum(s, &mut m),
            syn::Item::Trait(s) => {
                m.types.push(ty_item("trait", &s.ident, &s.vis));
                if !matches!(s.vis, syn::Visibility::Public(_)) {
                    m.trait_private.insert(s.ident.to_string());
                }
                m.trait_fns.insert(
                    s.ident.to_string(),
                    s.items.iter().filter_map(|ti| if let syn::TraitItem::Fn(f) = ti { Some(f.sig.ident.to_string()) } else { None }).collect(),
                );
                if is_cfg_test(&s.attrs) {
                    continue;
                }
                // Provided methods have a body like any other function: `Trait::method`. Calls
                // through the trait that land on the default (and the default's own calls) go
                // through this node.
                let tr = s.ident.to_string();
                for ti in &s.items {
                    if let syn::TraitItem::Fn(f) = ti {
                        if let Some(block) = &f.default {
                            if is_test(&f.attrs) {
                                continue;
                            }
                            let mut func = make_fn(&path, Some(&tr), None, Some(&s.generics), &f.attrs, &s.vis, &f.sig, block, &cx.file);
                            func.0.display = format!("{}  (default in trait)", func.0.display);
                            func.0.trait_default = true;
                            add_fn(k, &mut m, func);
                        }
                    }
                }
            }
            // A static's initializer runs when it is first used (`LazyLock::new(|| ..)`, the
            // initializer of a `thread_local!`); a constant one does nothing at run time.
            syn::Item::Static(st) => {
                if !is_cfg_test(&st.attrs) {
                    add_fn(k, &mut m, make_static(&path, st, &cx.file));
                }
            }
            syn::Item::Macro(im) if is_cfg_test(&im.attrs) => {}
            syn::Item::Macro(im) if im.mac.path.segments.last().is_some_and(|s| s.ident == "lazy_static" || s.ident == "thread_local") => {
                for st in macro_statics(&im.mac) {
                    add_fn(k, &mut m, make_static(&path, &st, &cx.file));
                }
            }
            syn::Item::Type(s) => {
                m.types.push(ty_item("type", &s.ident, &s.vis));
                if let syn::Type::BareFn(_) = &*s.ty {
                    if let Some(shape) = fn_ty_shape(&s.ty) {
                        m.fn_aliases.insert(s.ident.to_string(), shape);
                    }
                }
                if let Some(d) = dty(&s.ty, &Generics::new()) {
                    // A parameter with a default is `E=Error` (`type Result<T, E = Error>`).
                    let params = s
                        .generics
                        .type_params()
                        .map(|p| match &p.default {
                            Some(t) => format!("{}={}", p.ident, t.to_token_stream()),
                            None => p.ident.to_string(),
                        })
                        .collect();
                    m.aliases.insert(s.ident.to_string(), (params, d));
                }
            }
            _ => {}
        }
    }
    k.modules.insert(path.clone(), m);

    for im in subs {
        let name = im.ident.to_string();
        let child_path = format!("{path}::{name}");
        let is_pub = is_pub_vis(&im.vis);
        let child_dir = cx.child_dir.join(&name);
        if let Some((_, items)) = &im.content {
            let ccx = ModCtx {
                path: child_path,
                parent: Some(path.clone()),
                file: cx.file.clone(),
                child_dir,
                inline: true,
                is_pub,
                features: cx.features.clone(),
                bin: cx.bin.clone(),
            };
            walk_module(k, ccx, &im.attrs, items)?;
        } else {
            let a = match path_attr(&im.attrs) {
                Some(p) => cx.file.parent().unwrap_or(Path::new(".")).join(p),
                None => cx.child_dir.join(format!("{name}.rs")),
            };
            let b = child_dir.join("mod.rs");
            // Only under a `cfg_attr`: the first of those files there is (fnreach reads one
            // platform's: on others, the module's functions may do differently).
            let cfg_files: Vec<PathBuf> =
                cfg_paths(&im.attrs).into_iter().map(|p| cx.file.parent().unwrap_or(Path::new(".")).join(p)).filter(|p| p.exists()).collect();
            let by_cfg = cfg_files.first().cloned();
            if !a.exists() && !b.exists() {
                for other in cfg_files.iter().skip(1) {
                    let other = k.rel(other);
                    k.unread.push((child_path.clone(), other));
                }
            }
            let file_path = if a.exists() {
                a
            } else if b.exists() {
                b
            } else if let Some(c) = by_cfg {
                c
            } else {
                // Generated or platform-specific files: skip, don't abort.
                k.warnings.push(format!("{}: `mod {name};` but neither {} nor {} exists", k.rel(&cx.file), k.rel(&a), k.rel(&b)));
                k.modules.get_mut(&path).unwrap().children.retain(|c| c != &child_path);
                continue;
            };
            let mut f = match parse_file(&file_path) {
                Ok(f) => f,
                Err(e) => {
                    k.warnings.push(e);
                    k.modules.get_mut(&path).unwrap().children.retain(|c| c != &child_path);
                    continue;
                }
            };
            if let Some(feats) = &cx.features {
                CfgFilter(feats).visit_file_mut(&mut f);
            }
            if let Some(b) = &cx.bin {
                BinPaths(b).visit_file_mut(&mut f);
            }
            let mut all_attrs = im.attrs.clone();
            all_attrs.extend(f.attrs.iter().cloned());
            let ccx = ModCtx {
                path: child_path,
                parent: Some(path.clone()),
                file: file_path,
                child_dir,
                inline: false,
                is_pub,
                features: cx.features.clone(),
                bin: cx.bin.clone(),
            };
            walk_module(k, ccx, &all_attrs, &f.items)?;
        }
    }
    Ok(())
}

fn count_test_lines(k: &mut Crate, file: &Path, item: &syn::Item) {
    let sp = item.span();
    *k.test_lines.entry(file.to_path_buf()).or_insert(0) += sp.end().line.saturating_sub(sp.start().line) + 1;
}

fn ty_item(kind: &str, ident: &syn::Ident, vis: &syn::Visibility) -> TypeItem {
    TypeItem { kind: kind.into(), name: ident.to_string(), is_pub: is_pub_vis(vis) }
}

#[allow(clippy::too_many_arguments)]
fn make_fn(
    module: &str,
    self_ty: Option<&str>,
    trait_impl: Option<&str>,
    outer_generics: Option<&syn::Generics>,
    attrs: &[syn::Attribute],
    vis: &syn::Visibility,
    sig: &syn::Signature,
    block: &syn::Block,
    file: &Path,
) -> (Func, Vec<ClosureBody>) {
    let name = match self_ty {
        Some(t) => format!("{t}::{}", sig.ident),
        None => sig.ident.to_string(),
    };
    let bool_params: Vec<(usize, String)> = sig
        .inputs
        .iter()
        .filter(|a| matches!(a, syn::FnArg::Typed(_)))
        .enumerate()
        .filter_map(|(i, a)| match a {
            syn::FnArg::Typed(pt) => match (&*pt.pat, &*pt.ty) {
                (syn::Pat::Ident(pi), syn::Type::Path(tp)) if tp.path.is_ident("bool") => Some((i, pi.ident.to_string())),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let mut generics = Generics::new();
    if let Some(g) = outer_generics {
        generics_of(g, &mut generics);
    }
    generics_of(&sig.generics, &mut generics);
    // Every parameter with a name, by position among the arguments (the receiver not counted).
    let params: Vec<(usize, String)> = sig
        .inputs
        .iter()
        .filter(|a| matches!(a, syn::FnArg::Typed(_)))
        .enumerate()
        .filter_map(|(i, a)| match a {
            syn::FnArg::Typed(pt) => match &*pt.pat {
                syn::Pat::Ident(pi) => Some((i, pi.ident.to_string())),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let mut v = BodyVisitor { bool_params: bool_params.iter().map(|(_, n)| n.clone()).collect(), ..Default::default() };
    // `Self::Login` in an `impl Action`: `Action::Login`.
    v.self_name = self_ty
        .map(|t| t.rsplit([' ', '&', '*']).next().unwrap_or(t))
        .map(|t| t.split('<').next().unwrap_or(t))
        .map(|t| t.rsplit("::").next().unwrap_or(t).to_string())
        .filter(|t| is_variant_name(t));
    for a in &sig.inputs {
        if let syn::FnArg::Typed(pt) = a {
            if let syn::Pat::Ident(pi) = &*pt.pat {
                v.env.insert(pi.ident.to_string(), dty(&pt.ty, &generics).map(RTy::Decl));
                // A parameter the body cannot change: `#name` is in scope for as long as the
                // name still means what the caller passed (see `intact_param`).
                if pi.mutability.is_none() && !matches!(&*pt.ty, syn::Type::Reference(r) if r.mutability.is_some()) {
                    v.env.insert(format!("#{}", pi.ident), None);
                }
                v.env.insert(format!("%{}", pi.ident), None);
                v.given.insert(pi.ident.to_string());
                v.fn_params.insert(pi.ident.to_string());
            }
        }
    }
    let ret = match &sig.output {
        syn::ReturnType::Type(_, t) => dty(t, &generics),
        syn::ReturnType::Default => None,
    };
    // `&'a mut P` -> `P`: an impl for a type parameter, if `P` is one.
    let self_param = self_ty.and_then(|t| {
        let base = t.rsplit([' ', '&', '*']).next().unwrap_or(t);
        let base = base.split('<').next().unwrap_or(base);
        generics.get(base).map(|b| match b {
            Some(DTy::Dyn { segs, .. }) => segs.last().cloned().unwrap_or_default(),
            _ => String::new(),
        })
    });
    v.generics = generics;
    let mut tail = vec![];
    block_tail(block, &mut tail);
    v.ret_at = tail.iter().map(|(_, l, c)| (*l, *c)).collect();
    v.visit_block(block);
    // The body of an `unsafe fn` is an unsafe context: its FFI calls and raw pointer reads
    // need no `unsafe` block.
    if sig.unsafety.is_some() && !block.stmts.is_empty() {
        v.body.direct.push(("unsafe".into(), "unsafe fn".into(), sig.ident.span().start().line));
    }
    block_tail(block, &mut v.body.rets);
    let is_pub = trait_impl.is_some() || is_pub_vis(vis);
    let mut display = pretty_sig(sig);
    if let Some(t) = self_ty {
        display = display.replacen(&format!("fn {}", sig.ident), &format!("fn {t}::{}", sig.ident), 1);
    }
    if let Some(tr) = trait_impl {
        display = format!("{display}  (impl {tr})");
    } else if is_pub {
        display = format!("pub {display}");
    }
    // Which build has it: shown wherever the signature is.
    if !cfg_label(attrs).is_empty() {
        display = format!("{display}  [{}]", cfg_label(attrs));
    }
    let f = Func {
        id: format!("{module}::{name}"),
        module: module.to_string(),
        name,
        self_ty: self_ty.map(String::from),
        trait_impl: trait_impl.map(String::from),
        trait_default: false,
        self_param,
        is_pub,
        is_method: sig.receiver().is_some(),
        n_params: Some(sig.inputs.iter().filter(|a| matches!(a, syn::FnArg::Typed(_))).count()),
        sig_norm: sig.to_token_stream().to_string(),
        display,
        doc: doc_of(attrs),
        cfg: cfg_label(attrs),
        // Line endings inside string literals don't count: a CRLF checkout (git's autocrlf) and
        // the LF blob it came from have the same body.
        body_hash: hash_str(&block.to_token_stream().to_string().replace("\r\n", "\n")),
        todo: v.todo,
        file: file.to_path_buf(),
        line: sig.ident.span().start().line,
        end_line: block.span().end().line,
        col: sig.ident.span().start().column,
        ret,
        errors: error_types(sig),
        ret_types: ret_types(sig, self_ty),
        params,
        ..Func::from_body(v.body)
    };
    (f, v.closures)
}

/// The `#[cfg(..)]` attributes among `attrs`, as written: `cfg(unix)`, or "" for none.
fn cfg_label(attrs: &[syn::Attribute]) -> String {
    attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .map(|a| a.meta.to_token_stream().to_string().split_whitespace().collect::<String>().replace(',', ", ").replace("=", " = "))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The mode setters between `OpenOptions::new()` (or `File::options()`) and the `open` they
/// end in, with where each is: None for any other receiver. `write(false)` is "off".
fn open_modes(mut e: &syn::Expr) -> Option<Vec<(String, (usize, usize))>> {
    let mut out = vec![];
    loop {
        match e {
            syn::Expr::MethodCall(m) => {
                let off = matches!(m.args.first(), Some(syn::Expr::Lit(l)) if matches!(&l.lit, syn::Lit::Bool(b) if !b.value));
                let at = m.method.span().start();
                out.push((if off { "off".to_string() } else { m.method.to_string() }, (at.line, at.column)));
                e = &m.receiver;
            }
            syn::Expr::Call(c) => {
                let syn::Expr::Path(p) = &*c.func else { return None };
                let segs = path_segs(&p.path);
                let n = segs.len();
                let ok = n >= 2 && matches!((segs[n - 2].as_str(), segs[n - 1].as_str()), ("OpenOptions", "new") | ("File", "options"));
                return ok.then_some(out);
            }
            syn::Expr::Paren(p) => e = &p.expr,
            syn::Expr::Reference(r) => e = &r.expr,
            _ => return None,
        }
    }
}

/// Is the value a function or method call returned (through `?`, a field of it, an element)?
/// With no field of `self` on the way: those are traced where they are assigned.
fn from_call(t: &RTy) -> bool {
    match t {
        RTy::Ret(_) | RTy::MRet(..) => !has_field(t),
        RTy::Elem(b) | RTy::Unwrap(b) | RTy::Part(b, _) | RTy::Wrap(_, b) => from_call(b),
        _ => false,
    }
}

fn has_field(t: &RTy) -> bool {
    match t {
        RTy::Field(..) => true,
        RTy::Elem(b) | RTy::Unwrap(b) | RTy::Part(b, _) | RTy::MRet(b, _) | RTy::Wrap(_, b) => has_field(b),
        _ => false,
    }
}

/// An array, a range or a `vec![..]` written in place (`for x in [a, b]`, `for i in 0..n`).
fn plain_iter(e: &syn::Expr) -> bool {
    match e {
        syn::Expr::Array(_) | syn::Expr::Repeat(_) | syn::Expr::Range(_) => true,
        syn::Expr::Reference(r) => plain_iter(&r.expr),
        syn::Expr::Paren(p) => plain_iter(&p.expr),
        syn::Expr::Group(g) => plain_iter(&g.expr),
        syn::Expr::Macro(m) => m.mac.path.is_ident("vec"),
        // `(0..n).rev()`, `[a, b].iter()`, `[a, b].into_iter().enumerate()`.
        syn::Expr::MethodCall(m) => {
            matches!(m.method.to_string().as_str(), "rev" | "iter" | "iter_mut" | "into_iter" | "enumerate" | "step_by" | "skip" | "take" | "copied" | "cloned")
                && plain_iter(&m.receiver)
        }
        _ => false,
    }
}

/// The initializer of a `static` as a function of its own, named like the static: a use of
/// the static is a call of it.
fn make_static(module: &str, st: &syn::ItemStatic, file: &Path) -> (Func, Vec<ClosureBody>) {
    let mut v = BodyVisitor::default();
    v.visit_expr(&st.expr);
    let name = st.ident.to_string();
    let is_pub = is_pub_vis(&st.vis);
    let ty = compact(&st.ty.to_token_stream().to_string());
    let f = Func {
        id: format!("{module}::{name}"),
        module: module.to_string(),
        name: name.clone(),
        is_pub,
        sig_norm: format!("static {name} : {ty}"),
        display: format!("{}static {name}: {ty}  (its initializer: it runs when the static is first used)", if is_pub { "pub " } else { "" }),
        doc: doc_of(&st.attrs),
        body_hash: hash_str(&st.expr.to_token_stream().to_string().replace("
", "
")),
        todo: v.todo,
        file: file.to_path_buf(),
        line: st.ident.span().start().line,
        end_line: st.expr.span().end().line,
        col: st.ident.span().start().column,
        is_static: true,
        ..Func::from_body(v.body)
    };
    (f, v.closures)
}

/// The statics declared in a `lazy_static! { static ref X: T = e; }` or `thread_local! { static
/// X: T = e; }`: the same syntax as a `static` item, but for `ref` and `const { e }`.
fn macro_statics(mac: &syn::Macro) -> Vec<syn::ItemStatic> {
    use proc_macro2::TokenTree;
    let mut out: Vec<TokenTree> = vec![];
    for t in mac.tokens.clone() {
        let after_static = matches!(out.last(), Some(TokenTree::Ident(i)) if i == "static");
        if matches!(&t, TokenTree::Ident(i) if i == "ref") && after_static {
            continue;
        }
        out.push(t);
    }
    let ts: proc_macro2::TokenStream = out.into_iter().collect();
    let Ok(f) = syn::parse2::<syn::File>(ts) else { return vec![] };
    f.items
        .into_iter()
        .filter_map(|i| match i {
            syn::Item::Static(s) => Some(s),
            _ => None,
        })
        .collect()
}

impl Func {
    /// A function with what `body` does, and nothing else known yet. Its closures are linked
    /// by `add_closures`: `closures` holds their indices until then.
    fn from_body(b: Body) -> Func {
        let value_refs = b.refs.iter().map(|(_, l, c)| (*l, *c)).filter(|p| !b.callee_pos.contains(p) && !b.arg_pos.contains(p)).collect();
        Func {
            id: String::new(),
            module: String::new(),
            name: String::new(),
            self_ty: None,
            trait_impl: None,
            trait_default: false,
            self_param: None,
            is_pub: false,
            is_method: false,
            sig_norm: String::new(),
            display: String::new(),
            doc: String::new(),
            body_hash: String::new(),
            todo: false,
            file: PathBuf::new(),
            line: 0,
            end_line: 0,
            col: 0,
            refs: b.refs,
            structs: b.structs,
            method_calls: b.methods,
            recv_heads: b.recv_heads,
            recv_direct: b.recv_direct,
            implicit: b.implicit,
            recv_call: b.recv_call,
            tried: b.tried,
            args: b.args,
            rets: b.rets,
            recv_rtys: b.recv_rtys,
            ret_rtys: b.ret_rtys,
            macro_writes: b.macro_writes,
            io_params: vec![],
            ret: None,
            direct: b.direct,
            errors: BTreeSet::new(),
            ret_types: vec![],
            params: vec![],
            guards: b.guards,
            conds: b.conds,
            const_args: b.const_args,
            fn_calls: b.fn_calls,
            struct_fns: b.struct_fns,
            value_refs,
            ptr_calls: b.ptr_calls,
            exits: b.exits,
            value_calls: b.value_calls,
            argc: b.argc,
            field_calls: b.field_calls,
            field_stores: b.field_stores,
            param_stores: b.param_stores,
            given_calls: vec![],
            n_params: None,
            cfg: String::new(),
            closures: b.closures.into_iter().map(|(i, l, c)| (i.to_string(), l, c)).collect(),
            owner: None,
            sink: None,
            is_static: false,
            holes: vec![],
            callees: BTreeMap::new(),
            calls: vec![],
            call_sites: vec![],
            effects: BTreeMap::new(),
            unsure: BTreeSet::new(),
            recv_types: BTreeMap::new(),
            ext_sites: vec![],
            ext_calls: vec![],
            unknown: BTreeMap::new(),
        }
    }
}

/// Add the closures written in `f` (which has its final id) to the crate, as functions of
/// their own named `{f}::{closure@line}`, and link each body to the closures it holds.
fn add_closures(k: &mut Crate, f: &mut Func, cls: Vec<ClosureBody>) {
    let mut ids: Vec<String> = Vec::with_capacity(cls.len());
    for cb in &cls {
        let base = format!("{}::{{closure@{}}}", f.id, cb.line);
        let mut id = base.clone();
        let mut n = 2;
        while ids.contains(&id) {
            id = format!("{base}#{n}");
            n += 1;
        }
        ids.push(id);
    }
    let link = |v: &mut Vec<(String, usize, usize)>| {
        for e in v.iter_mut() {
            e.0 = ids[e.0.parse::<usize>().unwrap()].clone();
        }
    };
    link(&mut f.closures);
    for (cb, id) in cls.into_iter().zip(&ids) {
        let mut c = Func::from_body(cb.body);
        link(&mut c.closures);
        c.name = format!("{}::{}", f.name, last_seg(id));
        c.display = format!("closure in {}", f.name);
        c.id = id.clone();
        c.module = f.module.clone();
        c.self_ty = f.self_ty.clone();
        c.trait_default = f.trait_default;
        c.body_hash = cb.hash;
        c.file = f.file.clone();
        c.line = cb.line;
        c.col = cb.col;
        c.end_line = cb.end_line;
        c.owner = Some(f.id.clone());
        c.sink = cb.sink;
        k.fns.insert(c.id.clone(), c);
    }
}

/// The field or variable a receiver expression starts from, through method calls, `?`,
/// `.await`, derefs, borrows and indexing: `self.a.b.get(x)?` -> `b`, `(**self)` -> `self`.
/// A variable or a field of one, maybe borrowed or dereferenced: its declared type is the
/// receiver's (up to references).
fn is_place(e: &syn::Expr) -> bool {
    use syn::Expr;
    match e {
        Expr::Path(p) => p.path.get_ident().is_some(),
        Expr::Field(f) => is_place(&f.base),
        Expr::Paren(p) => is_place(&p.expr),
        Expr::Group(g) => is_place(&g.expr),
        Expr::Reference(r) => is_place(&r.expr),
        Expr::Unary(u) => matches!(u.op, syn::UnOp::Deref(_)) && is_place(&u.expr),
        _ => false,
    }
}

/// The method call a receiver is the result of (`self.stderr()` in `self.stderr().write_all(..)`):
/// its name and position.
fn inner_call(e: &syn::Expr) -> Option<(String, usize, usize)> {
    use syn::Expr;
    match e {
        Expr::MethodCall(m) => {
            let at = m.method.span().start();
            Some((m.method.to_string(), at.line, at.column))
        }
        // A plain call `error_chain(..)`: the name and its last segment's place.
        Expr::Call(c) => match &*c.func {
            Expr::Path(p) if p.qself.is_none() => {
                let s = p.path.segments.last()?;
                let at = s.ident.span().start();
                Some((s.ident.to_string(), at.line, at.column))
            }
            _ => None,
        },
        Expr::Paren(p) => inner_call(&p.expr),
        Expr::Group(g) => inner_call(&g.expr),
        Expr::Reference(r) => inner_call(&r.expr),
        Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => inner_call(&u.expr),
        _ => None,
    }
}

/// What a block gives back, as `ret_places` says.
fn block_tail(b: &syn::Block, out: &mut Vec<(String, usize, usize)>) {
    if let Some(syn::Stmt::Expr(e, None)) = b.stmts.last() {
        ret_places(e, out);
    }
}

/// The variables and fields a returned value is, through branches: `match self { A { out, .. }
/// => out, B(w) => w }` gives `out` and `w`; a method call, `.name` at the name. Anything else
/// gives `("?", 0, 0)`; arms that do
/// not give a value (`return`, `panic!`) give nothing.
fn ret_places(e: &syn::Expr, out: &mut Vec<(String, usize, usize)>) {
    use syn::Expr;
    let mut push = |i: &syn::Ident| {
        let at = i.span().start();
        out.push((i.to_string(), at.line, at.column));
    };
    match e {
        Expr::Path(p) if p.path.get_ident().is_some() => push(p.path.get_ident().unwrap()),
        Expr::Field(f) if matches!(f.member, syn::Member::Named(_)) => {
            if let syn::Member::Named(i) = &f.member {
                push(i)
            }
        }
        Expr::Paren(p) => ret_places(&p.expr, out),
        Expr::Group(g) => ret_places(&g.expr, out),
        Expr::Reference(r) => ret_places(&r.expr, out),
        Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => ret_places(&u.expr, out),
        Expr::Cast(c) => ret_places(&c.expr, out),
        Expr::Block(b) => block_tail(&b.block, out),
        Expr::Unsafe(b) => block_tail(&b.block, out),
        Expr::If(i) => {
            block_tail(&i.then_branch, out);
            if let Some((_, e)) = &i.else_branch {
                ret_places(e, out);
            }
        }
        Expr::Match(m) => {
            for a in &m.arms {
                ret_places(&a.body, out);
            }
        }
        // What that method returns: `.name`.
        Expr::MethodCall(m) => {
            let at = m.method.span().start();
            out.push((format!(".{}", m.method), at.line, at.column));
        }
        Expr::Return(_) | Expr::Break(_) | Expr::Continue(_) => {}
        Expr::Macro(m) if ["panic", "unreachable", "todo", "unimplemented"].iter().any(|n| m.mac.path.is_ident(n)) => {}
        _ => out.push(("?".into(), 0, 0)),
    }
}

fn recv_head(e: &syn::Expr) -> Option<(String, usize, usize)> {
    use syn::Expr;
    match e {
        Expr::MethodCall(m) => recv_head(&m.receiver),
        Expr::Field(f) => match &f.member {
            syn::Member::Named(i) => {
                let at = i.span().start();
                Some((i.to_string(), at.line, at.column))
            }
            syn::Member::Unnamed(_) => recv_head(&f.base),
        },
        Expr::Path(p) => p.path.get_ident().map(|i| {
            let at = i.span().start();
            (i.to_string(), at.line, at.column)
        }),
        Expr::Try(t) => recv_head(&t.expr),
        Expr::Await(a) => recv_head(&a.base),
        Expr::Paren(p) => recv_head(&p.expr),
        Expr::Group(g) => recv_head(&g.expr),
        Expr::Unary(u) => recv_head(&u.expr),
        Expr::Reference(r) => recv_head(&r.expr),
        Expr::Index(i) => recv_head(&i.expr),
        _ => None,
    }
}

/// Type parameters in scope: name -> its first trait bound (a `DTy::Dyn`), if any.
type Generics = BTreeMap<String, Option<DTy>>;

fn path_segs(p: &syn::Path) -> Segs {
    p.segments.iter().map(|s| s.ident.to_string()).collect()
}

/// The first trait in `bounds` as a `DTy::Dyn`, with its `Item = T` binding (iterators).
fn first_trait<'a>(bounds: impl IntoIterator<Item = &'a syn::TypeParamBound>, g: &Generics) -> Option<DTy> {
    bounds.into_iter().find_map(|b| match b {
        // `?Sized` says nothing of the methods.
        syn::TypeParamBound::Trait(t) if !matches!(t.modifier, syn::TraitBoundModifier::Maybe(_)) => {
            let item = t.path.segments.last().and_then(|s| match &s.arguments {
                syn::PathArguments::AngleBracketed(a) => a.args.iter().find_map(|x| match x {
                    syn::GenericArgument::AssocType(at) if at.ident == "Item" => dty(&at.ty, g),
                    _ => None,
                }),
                _ => None,
            });
            Some(DTy::Dyn { segs: path_segs(&t.path), item: item.map(Box::new) })
        }
        _ => None,
    })
}

fn generics_of(g: &syn::Generics, out: &mut Generics) {
    for p in g.type_params() {
        let b = first_trait(&p.bounds, out);
        out.insert(p.ident.to_string(), b);
    }
    for pred in g.where_clause.iter().flat_map(|w| &w.predicates) {
        if let syn::WherePredicate::Type(pt) = pred {
            if let syn::Type::Path(tp) = &pt.bounded_ty {
                if let Some(name) = tp.path.get_ident().map(|i| i.to_string()) {
                    if matches!(out.get(&name), Some(None)) {
                        let b = first_trait(&pt.bounds, out);
                        out.insert(name, b);
                    }
                }
            }
        }
    }
}

/// A written type as a `DTy`. References and smart pointers (`Box`, `Rc`, `Arc`) are looked
/// through, since methods are called through them; slices and arrays are `Vec`s.
fn dty(t: &syn::Type, g: &Generics) -> Option<DTy> {
    use syn::Type;
    match t {
        Type::Reference(r) => dty(&r.elem, g),
        Type::Paren(p) => dty(&p.elem, g),
        Type::Group(p) => dty(&p.elem, g),
        // A raw pointer: its `read`, `write` and the like copy memory (see `Guess::method_ret`).
        Type::Ptr(p) => Some(DTy::Path { segs: ["std", "primitive", "pointer"].map(String::from).to_vec(), args: vec![dty(&p.elem, g)] }),
        Type::Slice(s) => Some(DTy::Path { segs: vec!["Vec".into()], args: vec![dty(&s.elem, g)] }),
        Type::Array(a) => Some(DTy::Path { segs: vec!["Vec".into()], args: vec![dty(&a.elem, g)] }),
        Type::TraitObject(o) => first_trait(&o.bounds, g),
        Type::ImplTrait(o) => first_trait(&o.bounds, g),
        Type::Path(tp) if tp.qself.is_none() => {
            let segs = path_segs(&tp.path);
            if segs.len() == 1 {
                if let Some(b) = g.get(&segs[0]) {
                    return b.clone();
                }
            }
            let last = tp.path.segments.last()?;
            let args: Vec<&syn::Type> = match &last.arguments {
                syn::PathArguments::AngleBracketed(a) => a
                    .args
                    .iter()
                    .filter_map(|x| match x {
                        syn::GenericArgument::Type(t) => Some(t),
                        _ => None,
                    })
                    .collect(),
                _ => vec![],
            };
            let std_like = segs.len() == 1 || matches!(segs[0].as_str(), "std" | "alloc" | "core");
            if std_like && matches!(last.ident.to_string().as_str(), "Box" | "Rc" | "Arc") {
                return dty(args.first()?, g);
            }
            Some(DTy::Path { segs, args: args.iter().map(|t| dty(t, g)).collect() })
        }
        _ => None,
    }
}

/// Methods that call a closure with an element of their receiver: `v.iter().map(|x| ..)`,
/// `opt.map(|x| ..)`.
pub(crate) const ELEM_CLOSURE_METHODS: &[&str] = &[
    "map", "filter", "for_each", "filter_map", "flat_map", "any", "all", "find", "find_map", "position", "inspect",
    "take_while", "skip_while", "map_while", "max_by_key", "min_by_key", "partition", "retain", "sort_by_key",
    "sort_unstable_by_key", "try_for_each", "is_some_and", "is_ok_and", "map_or", "map_or_else", "and_then",
    "sort_by", "sort_unstable_by", "dedup_by", "max_by", "min_by", "binary_search_by", "is_sorted_by",
];

/// A type written out as text (a dependency's alias in its summary), as `dty` reads it.
pub fn dty_str(s: &str) -> Option<DTy> {
    dty(&syn::parse_str::<syn::Type>(s).ok()?, &Generics::new())
}

/// `Some(x)`, `Ok(x)`, `Some(ref x)`, `Some(&x)`: the name bound to what the value holds.
/// Methods that give the value they are called on, or what it holds, and nothing new.
const PASSING_METHODS: &[&str] = &[
    "clone", "as_ref", "as_mut", "as_deref", "as_deref_mut", "take", "borrow", "borrow_mut", "lock", "unwrap", "expect", "iter", "iter_mut", "cloned",
    "copied", "get", "get_mut", "read", "write", "to_owned",
];

/// Every name a pattern binds.
fn pat_idents(p: &syn::Pat, out: &mut Vec<String>) {
    match p {
        syn::Pat::Ident(pi) => {
            out.push(pi.ident.to_string());
            if let Some((_, sub)) = &pi.subpat {
                pat_idents(sub, out);
            }
        }
        syn::Pat::Type(pt) => pat_idents(&pt.pat, out),
        syn::Pat::Reference(r) => pat_idents(&r.pat, out),
        syn::Pat::Paren(pp) => pat_idents(&pp.pat, out),
        syn::Pat::Tuple(t) => t.elems.iter().for_each(|e| pat_idents(e, out)),
        syn::Pat::TupleStruct(t) => t.elems.iter().for_each(|e| pat_idents(e, out)),
        syn::Pat::Slice(t) => t.elems.iter().for_each(|e| pat_idents(e, out)),
        syn::Pat::Or(t) => t.cases.iter().for_each(|e| pat_idents(e, out)),
        syn::Pat::Struct(t) => t.fields.iter().for_each(|f| pat_idents(&f.pat, out)),
        _ => {}
    }
}

/// Is `e` a value with nothing in it: `None`, a literal, `Vec::new()`, `Default::default()`?
fn nothing(e: &syn::Expr) -> bool {
    match e {
        syn::Expr::Lit(_) => true,
        syn::Expr::Path(p) => p.path.is_ident("None"),
        syn::Expr::Call(c) => {
            c.args.iter().all(nothing)
                && matches!(&*c.func, syn::Expr::Path(p) if p.path.segments.len() >= 2
                    && p.path.segments.last().is_some_and(|s| matches!(s.ident.to_string().as_str(), "new" | "default" | "with_capacity")))
        }
        syn::Expr::Macro(m) => m.mac.path.is_ident("vec") && m.mac.tokens.is_empty(),
        syn::Expr::Reference(r) => nothing(&r.expr),
        syn::Expr::Paren(p) => nothing(&p.expr),
        _ => false,
    }
}

/// The struct a field is read from or written in, as far as syntax says: `Self` for
/// `self.f`, else `*` (any).
fn of_self(base: &syn::Expr) -> &'static str {
    if matches!(base, syn::Expr::Path(p) if p.path.is_ident("self")) { "Self" } else { "*" }
}

/// The field a method is called on, through a borrow or a lock: `self.hooks.borrow_mut()` -> `hooks`.
fn direct_field(e: &syn::Expr) -> Option<(&'static str, String)> {
    match e {
        syn::Expr::Field(f) => match &f.member {
            syn::Member::Named(n) => Some((of_self(&f.base), n.to_string())),
            syn::Member::Unnamed(_) => None,
        },
        syn::Expr::Reference(r) => direct_field(&r.expr),
        syn::Expr::Paren(p) => direct_field(&p.expr),
        syn::Expr::Unary(u) => direct_field(&u.expr),
        syn::Expr::MethodCall(m) if matches!(m.method.to_string().as_str(), "borrow_mut" | "lock" | "unwrap" | "expect" | "as_mut" | "write" | "get_mut") => {
            direct_field(&m.receiver)
        }
        _ => None,
    }
}

fn unwrapped_ident(p: &syn::Pat) -> Option<String> {
    let syn::Pat::TupleStruct(ts) = p else { return None };
    let last = ts.path.segments.last()?.ident.to_string();
    if !matches!(last.as_str(), "Some" | "Ok") || ts.elems.len() != 1 {
        return None;
    }
    ident_of(&ts.elems[0])
}

fn ident_of(p: &syn::Pat) -> Option<String> {
    match p {
        syn::Pat::Ident(pi) => Some(pi.ident.to_string()),
        syn::Pat::Type(pt) => ident_of(&pt.pat),
        syn::Pat::Reference(r) => ident_of(&r.pat),
        _ => None,
    }
}

/// What one body (a function's, or a closure's) does, as `Func` keeps it.
/// A path argument (`f`, `&f`, `Self::f`): the position of its last segment, as in `refs`.
fn path_pos(a: &syn::Expr) -> Option<(usize, usize)> {
    match a {
        syn::Expr::Reference(r) => path_pos(&r.expr),
        syn::Expr::Paren(p) => path_pos(&p.expr),
        syn::Expr::Path(p) => p.path.segments.last().map(|s| {
            let at = s.ident.span().start();
            (at.line, at.column)
        }),
        _ => None,
    }
}

#[derive(Default)]
struct Body {
    recv_rtys: BTreeMap<(usize, usize), RTy>,
    /// What syntax says of each value in `rets`, by its position.
    ret_rtys: BTreeMap<(usize, usize), RTy>,
    macro_writes: Vec<(usize, Option<String>, Option<RTy>)>,
    refs: Vec<(Segs, usize, usize)>,
    structs: BTreeSet<String>,
    methods: Vec<(String, usize, usize, bool)>,
    recv_heads: BTreeMap<(usize, usize), (String, usize, usize)>,
    recv_direct: BTreeSet<(usize, usize)>,
    implicit: BTreeSet<(usize, usize)>,
    recv_call: BTreeMap<(usize, usize), (String, usize, usize)>,
    tried: Vec<(String, usize)>,
    args: Vec<(String, usize, String)>,
    rets: Vec<(String, usize, usize)>,
    direct: Vec<(String, String, usize)>,
    guards: BTreeMap<(usize, usize), Guard>,
    conds: BTreeMap<(usize, usize), String>,
    const_args: BTreeMap<(usize, usize), CallArgs>,
    fn_calls: Vec<(RTy, usize, usize)>,
    struct_fns: Vec<(Segs, Segs)>,
    value_calls: Vec<(String, usize)>,
    /// Positions of paths that are the called function of a call, and of paths passed as an
    /// argument to a call that runs them (`map(f)`, not `Some(f)`): the other paths are values.
    callee_pos: BTreeSet<(usize, usize)>,
    arg_pos: BTreeSet<(usize, usize)>,
    ptr_calls: Vec<(usize, usize)>,
    exits: Vec<(usize, String, String, String)>,
    field_calls: Vec<(String, String, usize)>,
    field_stores: Vec<(String, String, u8)>,
    param_stores: Vec<(String, String, String)>,
    argc: BTreeMap<(usize, usize), usize>,
    /// Closures written directly in this body: (index in `BodyVisitor::closures`, line, column).
    closures: Vec<(usize, usize, usize)>,
}

/// A closure's body, which becomes a function of its own (see `Func::owner`).
struct ClosureBody {
    body: Body,
    line: usize,
    col: usize,
    end_line: usize,
    hash: String,
    sink: Option<Sink>,
}

#[derive(Default)]
struct BodyVisitor {
    /// Where the values the function returns are (see `ret_places`): their types are noted
    /// when the visit gets there, with the names bound in scope.
    ret_at: BTreeSet<(usize, usize)>,
    /// Local variables and parameters in scope -> what is known of their type (None: nothing).
    env: BTreeMap<String, Option<RTy>>,
    /// `fn`s declared inside the body, with what they return.
    local_fns: BTreeMap<String, Option<DTy>>,
    /// `use` items inside the body: name -> path (`use std::fs::remove_file;` in a function).
    local_uses: BTreeMap<String, Segs>,
    /// Parameters of the function and of the closures in it: values the caller gives.
    given: BTreeSet<String>,
    /// The function's own parameters.
    fn_params: BTreeSet<String>,
    /// Locals taken out of a field (`if let Some(f) = &self.filter`, `let f = self.filter.clone()`):
    /// name -> the struct (`Self` or `*`) and the field.
    from_field: BTreeMap<String, (String, String)>,
    /// Variables bound to a closure written here (`let f = |x| ..;`).
    closure_vars: BTreeSet<String>,
    /// Method calls that are part of a call counted as a whole (the mode setters and the
    /// `open` of an `OpenOptions` chain): by position.
    skip: BTreeSet<(usize, usize)>,
    /// What is pushed into a variable made empty (`let mut v = Vec::new()`), by name: the
    /// first value pushed. Not scoped: the push is often in a loop's block.
    pushed: BTreeMap<String, RTy>,
    /// What the block visited last ends with, as a value: `let x = { ..; cfg.get()? };`.
    tail: Option<RTy>,
    generics: Generics,
    /// The body being visited: the function's, or the innermost closure's.
    body: Body,
    closures: Vec<ClosureBody>,
    /// Closures (by the position of their first `|`) -> where they go.
    sinks: BTreeMap<(usize, usize), Sink>,
    todo: bool,
    bool_params: Vec<String>,
    /// The type of the `impl` the function is in, by its name alone.
    self_name: Option<String>,
    /// The parameter values the code being visited runs under.
    guard: Guard,
    /// The conditions (branches, arms, loops) the code being visited runs under, innermost last.
    cond: Vec<String>,
}

/// The source text of `x` on one line, shortened to about 60 characters.
fn cond_text(x: &impl ToTokens) -> String {
    let t = x.span().source_text().unwrap_or_else(|| x.to_token_stream().to_string());
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > 60 {
        format!("{}..", t.chars().take(58).collect::<String>().trim_end())
    } else {
        t
    }
}

/// A message: the first string literal in `t`, on one line and clipped, in quotes; without
/// one, `t` as written.
fn message(t: &proc_macro2::TokenStream) -> String {
    fn lit(t: proc_macro2::TokenStream) -> Option<String> {
        for tt in t {
            match tt {
                proc_macro2::TokenTree::Literal(l) => {
                    if let Ok(s) = syn::parse2::<syn::LitStr>(proc_macro2::TokenTree::Literal(l).into()) {
                        return Some(s.value());
                    }
                }
                proc_macro2::TokenTree::Group(g) => {
                    if let Some(s) = lit(g.stream()) {
                        return Some(s);
                    }
                }
                _ => {}
            }
        }
        None
    }
    match lit(t.clone()) {
        Some(s) => {
            let s = s.replace('\n', "\\n").split_whitespace().collect::<Vec<_>>().join(" ");
            if s.chars().count() > 120 {
                format!("\"{}..\"", s.chars().take(118).collect::<String>())
            } else {
                format!("\"{s}\"")
            }
        }
        None => cond_text(t),
    }
}

/// The closure `e` is, through wrappers that keep it as it is (`Box::new(|..| ..)`,
/// `Arc::new`, `Some`, a block or parentheses).
fn closure_arg(e: &syn::Expr) -> Option<&syn::ExprClosure> {
    match e {
        syn::Expr::Closure(c) => Some(c),
        syn::Expr::Paren(p) => closure_arg(&p.expr),
        syn::Expr::Group(g) => closure_arg(&g.expr),
        syn::Expr::Call(c) if c.args.len() == 1 => {
            let syn::Expr::Path(p) = &*c.func else { return None };
            let segs = path_segs(&p.path);
            let ok = match segs.as_slice() {
                [one] => matches!(one.as_str(), "Some" | "Ok"),
                [.., ty, f] => matches!(ty.as_str(), "Box" | "Arc" | "Rc") && matches!(f.as_str(), "new" | "pin" | "from"),
                _ => false,
            };
            if ok { closure_arg(&c.args[0]) } else { None }
        }
        _ => None,
    }
}

fn closure_at(c: &syn::ExprClosure) -> (usize, usize) {
    let at = c.or1_token.span.start();
    (at.line, at.column)
}

/// A type that says it may hold a closure: `dyn Fn(..)`, `impl FnMut(..)`, a type parameter
/// bounded by one, or something that holds one (`Option<&dyn Fn()>`).
fn holds_closure(t: &RTy) -> bool {
    fn d(t: &DTy) -> bool {
        match t {
            DTy::Dyn { segs, .. } => segs.last().is_some_and(|l| l.starts_with("Fn")),
            DTy::Path { args, .. } => args.iter().flatten().any(d),
        }
    }
    match t {
        RTy::Decl(t) => d(t),
        RTy::Unwrap(t) | RTy::Elem(t) | RTy::Part(t, _) | RTy::Wrap(_, t) => holds_closure(t),
        _ => false,
    }
}

impl BodyVisitor {
    /// Visit closure `c` as a body of its own; `bind` binds its parameters first.
    fn closure(&mut self, c: &syn::ExprClosure, bind: impl FnOnce(&mut Self)) {
        let (line, col) = closure_at(c);
        let saved_env = self.env.clone();
        let outer = std::mem::take(&mut self.body);
        let outer_cond = std::mem::take(&mut self.cond);
        for p in &c.inputs {
            self.visit_pat(p);
            // `|f: Option<&dyn Fn()>|`: the type written for it.
            if let syn::Pat::Type(pt) = p {
                if let syn::Pat::Ident(pi) = &*pt.pat {
                    let t = dty(&pt.ty, &self.generics).map(RTy::Decl);
                    self.env.insert(pi.ident.to_string(), t);
                }
            }
            if let Some(n) = ident_of(p) {
                self.given.insert(n);
            }
        }
        bind(self);
        self.visit_expr(&c.body);
        let body = std::mem::replace(&mut self.body, outer);
        self.cond = outer_cond;
        self.env = saved_env;
        let i = self.closures.len();
        self.closures.push(ClosureBody {
            body,
            line,
            col,
            end_line: c.body.span().end().line,
            hash: hash_str(&c.to_token_stream().to_string().replace("\r\n", "\n")),
            sink: self.sinks.remove(&(line, col)),
        });
        self.body.closures.push((i, line, col));
        // Code here that the closure's effects come from runs under the current guard.
        self.at(line, col);
    }

    /// Note where closure `arg` goes. The outermost place wins: in `v.push(Box::new(|| ..))`,
    /// `push`, not `Box::new`.
    fn sink(&mut self, arg: &syn::Expr, s: Sink) {
        if let Some(c) = closure_arg(arg) {
            self.sinks.entry(closure_at(c)).or_insert(s);
        }
    }

    /// What the returned value at `at` is, if one is there.
    fn note_ret(&mut self, at: (usize, usize), e: &syn::Expr) {
        if self.ret_at.contains(&at) {
            if let Some(t) = self.rty(e) {
                self.body.ret_rtys.insert(at, t);
            }
        }
    }

    /// Bind the names in pattern `p` to what is known of a value of type `t`: a name, or the
    /// names in a tuple (`(k, v)`, `&(k, v)`).
    fn bind(&mut self, p: &syn::Pat, t: RTy) {
        if let Some(n) = ident_of(p) {
            self.env.insert(n, Some(t));
            return;
        }
        match p {
            syn::Pat::Tuple(tp) => {
                for (i, e) in tp.elems.iter().enumerate() {
                    self.bind(e, RTy::Part(Box::new(t.clone()), i));
                }
            }
            syn::Pat::Reference(r) => self.bind(&r.pat, t),
            syn::Pat::Paren(pp) => self.bind(&pp.pat, t),
            // `ShellOut::Write(w)`: the variant's field `Write.0` (see `add_enum`).
            syn::Pat::TupleStruct(ts) if ts.qself.is_none() => {
                let Some(v) = ts.path.segments.last().map(|s| s.ident.to_string()) else { return };
                if ["Some", "Ok", "Err"].contains(&v.as_str()) {
                    return;
                }
                for (i, e) in ts.elems.iter().enumerate() {
                    self.bind(e, RTy::Field(Box::new(t.clone()), format!("{v}.{i}")));
                }
            }
            // `let NamedTempFile { path, .. } = self`: `path` is that field of the value.
            syn::Pat::Struct(ps) if ps.qself.is_none() => {
                for f in &ps.fields {
                    let name = match &f.member {
                        syn::Member::Named(n) => n.to_string(),
                        syn::Member::Unnamed(i) => i.index.to_string(),
                    };
                    self.bind(&f.pat, RTy::Field(Box::new(t.clone()), name));
                }
            }
            _ => {}
        }
    }

    /// The field a value is read from, through `&`, `.clone()`, `.as_ref()` and the like, or
    /// through a local taken out of one: `&self.filter` and `filter.clone()` -> `filter`.
    fn field_of(&self, e: &syn::Expr) -> Option<(String, String)> {
        match e {
            syn::Expr::Path(p) => p.path.get_ident().and_then(|i| self.from_field.get(&i.to_string()).cloned()),
            syn::Expr::Field(f) => match &f.member {
                syn::Member::Named(n) => Some((of_self(&f.base).to_string(), n.to_string())),
                syn::Member::Unnamed(_) => self.field_of(&f.base),
            },
            syn::Expr::Reference(r) => self.field_of(&r.expr),
            syn::Expr::Paren(p) => self.field_of(&p.expr),
            syn::Expr::Unary(u) => self.field_of(&u.expr),
            syn::Expr::Try(t) => self.field_of(&t.expr),
            syn::Expr::MethodCall(m) if PASSING_METHODS.contains(&m.method.to_string().as_str()) => self.field_of(&m.receiver),
            _ => None,
        }
    }

    /// The names `pat` binds hold what was taken out of the field `from`.
    fn took(&mut self, from: Option<(String, String)>, pat: &syn::Pat) {
        let Some(f) = from else { return };
        let mut names = vec![];
        pat_idents(pat, &mut names);
        for n in names {
            self.from_field.insert(n, f.clone());
        }
    }

    /// What `e`, put in the field `field`, is: see `Func::field_stores`.
    fn store_kind(&self, e: &syn::Expr, field: &str) -> u8 {
        #[derive(Default)]
        struct Parts {
            idents: Vec<String>,
            fields: Vec<String>,
            /// A closure written here: followed where it is written.
            closure: bool,
            /// A call that is not a constructor or a conversion, or a macro: what is stored
            /// is not what the expression names.
            made: bool,
        }
        impl<'ast> Visit<'ast> for Parts {
            fn visit_expr_closure(&mut self, _: &'ast syn::ExprClosure) {
                self.closure = true;
            }
            fn visit_expr_path(&mut self, p: &'ast syn::ExprPath) {
                if let Some(i) = p.path.get_ident() {
                    self.idents.push(i.to_string());
                }
            }
            fn visit_expr_field(&mut self, f: &'ast syn::ExprField) {
                if let syn::Member::Named(n) = &f.member {
                    self.fields.push(n.to_string());
                }
                visit::visit_expr_field(self, f);
            }
            fn visit_expr_call(&mut self, c: &'ast syn::ExprCall) {
                // `Some(x)`, `Filter(x)`, `Arc::new(x)`, `Box::new(x)`: `x`, wrapped.
                let wraps = matches!(&*c.func, syn::Expr::Path(p) if p.path.segments.last().is_some_and(|s| {
                    let n = s.ident.to_string();
                    n == "new" || n == "from" || n == "pin" || n.starts_with(|ch: char| ch.is_ascii_uppercase())
                }));
                if !wraps {
                    self.made = true;
                }
                for a in &c.args {
                    self.visit_expr(a);
                }
            }
            fn visit_expr_method_call(&mut self, m: &'ast syn::ExprMethodCall) {
                if !PASSING_METHODS.contains(&m.method.to_string().as_str()) && m.method != "into" {
                    self.made = true;
                }
                visit::visit_expr_method_call(self, m);
            }
            fn visit_macro(&mut self, _: &'ast syn::Macro) {
                self.made = true;
            }
        }
        if nothing(e) {
            return 0;
        }
        let mut p = Parts::default();
        p.visit_expr(e);
        if p.made {
            return 4;
        }
        if p.closure || p.idents.iter().any(|i| self.closure_vars.contains(i)) {
            return 3;
        }
        if p.idents.iter().any(|i| self.fn_params.contains(i)) {
            return 1;
        }
        if p.fields.iter().any(|f| f == field) || p.idents.iter().any(|i| self.from_field.get(i).is_some_and(|(_, f)| f == field)) {
            return 2;
        }
        // A local or another field: what it holds is not known here. A path that is neither
        // (`default_hook`) names a function.
        if !p.fields.is_empty() || p.idents.iter().any(|i| self.env.contains_key(i)) {
            return 4;
        }
        3
    }

    /// What syntax says about the type of `e`.
    fn rty(&self, e: &syn::Expr) -> Option<RTy> {
        use syn::Expr;
        match e {
            Expr::Path(p) if p.qself.is_none() => {
                let id = p.path.get_ident()?.to_string();
                if id == "self" {
                    return Some(RTy::SelfTy);
                }
                let t = self.env.get(&id).cloned().flatten();
                // `Vec::new()` that values are pushed into: a `Vec` of them.
                if let Some(RTy::Ret(segs)) = &t {
                    if let [.., c, n] = &segs[..] {
                        if ["Vec", "VecDeque"].contains(&c.as_str()) && ["new", "with_capacity"].contains(&n.as_str()) {
                            if let Some(e) = self.pushed.get(&id) {
                                return Some(RTy::Wrap(c.clone(), Box::new(e.clone())));
                            }
                        }
                    }
                }
                t
            }
            Expr::Field(f) => {
                let name = match &f.member {
                    syn::Member::Named(n) => n.to_string(),
                    syn::Member::Unnamed(i) => i.index.to_string(),
                };
                Some(RTy::Field(Box::new(self.rty(&f.base)?), name))
            }
            Expr::Paren(p) => self.rty(&p.expr),
            Expr::Group(g) => self.rty(&g.expr),
            Expr::Reference(r) => self.rty(&r.expr),
            Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => self.rty(&u.expr),
            Expr::Try(t) => Some(RTy::Unwrap(Box::new(self.rty(&t.expr)?))),
            Expr::Call(c) => match &*c.func {
                Expr::Path(p) if p.qself.is_none() => match p.path.get_ident().and_then(|i| self.local_fns.get(&i.to_string())) {
                    Some(ret) => ret.clone().map(RTy::Decl),
                    None => {
                        // `use std::str;` written in this body.
                        let segs = path_segs(&p.path);
                        Some(RTy::Ret(match segs.first().and_then(|s| self.local_uses.get(s)) {
                            Some(full) => full.iter().cloned().chain(segs.iter().skip(1).cloned()).collect(),
                            None => segs,
                        }))
                    }
                },
                _ => None,
            },
            Expr::MethodCall(m) => {
                let b = Box::new(self.rty(&m.receiver)?);
                Some(match m.method.to_string().as_str() {
                    "unwrap" | "expect" => RTy::Unwrap(b),
                    name => RTy::MRet(b, name.to_string()),
                })
            }
            Expr::Struct(s) if s.qself.is_none() => Some(RTy::Decl(DTy::Path { segs: path_segs(&s.path), args: vec![] })),
            Expr::Cast(c) => dty(&c.ty, &self.generics).map(RTy::Decl),
            // `match r { Ok(v) => v, Err(e) => return .. }`: what `r` holds.
            Expr::Match(m) => {
                let unwraps = m.arms.iter().any(|a| {
                    let syn::Pat::TupleStruct(ts) = &a.pat else { return false };
                    let ok = ts.path.segments.last().is_some_and(|s| s.ident == "Ok" || s.ident == "Some");
                    let bound = match ts.elems.first() {
                        Some(syn::Pat::Ident(pi)) if ts.elems.len() == 1 => Some(pi.ident.to_string()),
                        _ => None,
                    };
                    let body = match &*a.body {
                        Expr::Path(p) => p.path.get_ident().map(|i| i.to_string()),
                        _ => None,
                    };
                    ok && bound.is_some() && bound == body
                });
                if unwraps { self.rty(&m.expr).map(|t| RTy::Unwrap(Box::new(t))) } else { None }
            }
            _ => None,
        }
    }

    /// A place the function stops with an error, panics or warns (see `Func::exits`), under
    /// the conditions in scope and `extra`.
    fn exit(&mut self, line: usize, what: String, extra: Option<String>, msg: String) {
        let mut c: Vec<String> = self.cond[self.cond.len().saturating_sub(3)..].to_vec();
        c.extend(extra);
        self.body.exits.push((line, what, c.join("` and `"), msg));
    }

    fn at(&mut self, line: usize, col: usize) {
        if !self.guard.is_empty() {
            self.body.guards.insert((line, col), self.guard.clone());
        }
        // Every enclosing condition, outermost first (the last three): the inner `if` alone
        // can hide the one that matters.
        if !self.cond.is_empty() {
            let from = self.cond.len().saturating_sub(3);
            self.body.conds.insert((line, col), self.cond[from..].join("` and `"));
        }
    }

    /// `e` is a parameter of the function as the caller passed it, not a local of the same
    /// name: `action`, `&action`, `*action`, `action.clone()`, `opt.as_ref()`.
    fn intact_param(&self, e: &syn::Expr) -> Option<String> {
        match e {
            syn::Expr::Paren(p) => self.intact_param(&p.expr),
            syn::Expr::Group(g) => self.intact_param(&g.expr),
            syn::Expr::Reference(r) => self.intact_param(&r.expr),
            syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => self.intact_param(&u.expr),
            syn::Expr::MethodCall(m)
                if m.args.is_empty() && ["as_ref", "as_deref", "clone"].contains(&m.method.to_string().as_str()) =>
            {
                self.intact_param(&m.receiver)
            }
            syn::Expr::Path(p) => {
                let n = p.path.get_ident()?.to_string();
                self.env.contains_key(&format!("#{n}")).then_some(n)
            }
            _ => None,
        }
    }

    /// `e` is a parameter, the same value the caller passed though perhaps changed through
    /// `&mut`: its name.
    fn given_param(&self, e: &syn::Expr) -> Option<String> {
        match e {
            syn::Expr::Paren(p) => self.given_param(&p.expr),
            syn::Expr::Group(g) => self.given_param(&g.expr),
            syn::Expr::Reference(r) => self.given_param(&r.expr),
            syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Deref(_)) => self.given_param(&u.expr),
            syn::Expr::MethodCall(m) if m.args.is_empty() && ["as_mut", "by_ref"].contains(&m.method.to_string().as_str()) => {
                self.given_param(&m.receiver)
            }
            syn::Expr::Path(p) => {
                let n = p.path.get_ident()?.to_string();
                self.env.contains_key(&format!("%{n}")).then_some(n)
            }
            _ => None,
        }
    }

    /// What the arguments of a call say: see `CallArgs`.
    fn call_args<'a>(&self, args: impl Iterator<Item = &'a syn::Expr>, path_call: bool) -> Option<CallArgs> {
        let mut c = CallArgs { path_call, ..Default::default() };
        for (i, a) in args.enumerate() {
            if let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Bool(b), .. }) = a {
                c.lits.push((i, ArgLit::Bool(b.value)));
            } else if let Some(v) = variant_lit(a, self.self_name.as_deref()) {
                c.lits.push((i, ArgLit::Variant(v)));
            } else {
                if let Some(p) = self.intact_param(a) {
                    c.fwd.push((i, p));
                } else if let Some(p) = self.given_param(a) {
                    c.given.push((i, p));
                }
                if let Some(t) = self.rty(a) {
                    c.tys.push((i, t));
                }
            }
        }
        (!c.lits.is_empty() || !c.fwd.is_empty() || !c.given.is_empty() || !c.tys.is_empty()).then_some(c)
    }

    /// What `if let PAT = param` matching, and not matching, says about the parameter. Of
    /// `a && b`, the first only: a later one may test a name the first has bound.
    fn let_guard(&self, cond: &syn::Expr) -> (Guard, Guard) {
        match cond {
            syn::Expr::Paren(p) => self.let_guard(&p.expr),
            syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::And(_)) => (self.let_guard(&b.left).0, vec![]),
            syn::Expr::Let(l) => match (self.intact_param(&l.expr), pat_kind(&l.pat, self.self_name.as_deref())) {
                (Some(n), PatKind::Variants(vs, total)) => {
                    let no = if total { vec![(n.clone(), Want::NotIn(vs.clone()))] } else { vec![] };
                    (vec![(n, Want::In(vs))], no)
                }
                _ => (vec![], vec![]),
            },
            _ => (vec![], vec![]),
        }
    }

    /// What `cond` being true, and being false, says about parameters.
    fn cond_guard(&self, cond: &syn::Expr) -> (Guard, Guard) {
        match cond {
            syn::Expr::Path(p) => match p.path.get_ident().map(|i| i.to_string()) {
                Some(n) if self.bool_params.contains(&n) => (vec![(n.clone(), Want::Is(true))], vec![(n, Want::Is(false))]),
                _ => (vec![], vec![]),
            },
            // `opt.is_some()`, `res.is_err()` on a parameter.
            syn::Expr::MethodCall(m) if m.args.is_empty() => {
                let (yes, no) = match m.method.to_string().as_str() {
                    "is_some" => ("Some", "None"),
                    "is_none" => ("None", "Some"),
                    "is_ok" => ("Ok", "Err"),
                    "is_err" => ("Err", "Ok"),
                    _ => return (vec![], vec![]),
                };
                match self.intact_param(&m.receiver) {
                    Some(n) => (vec![(n.clone(), Want::In(vec![yes.to_string()]))], vec![(n, Want::In(vec![no.to_string()]))]),
                    None => (vec![], vec![]),
                }
            }
            syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Not(_)) => {
                let (t, f) = self.cond_guard(&u.expr);
                (f, t)
            }
            syn::Expr::Paren(p) => self.cond_guard(&p.expr),
            syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::And(_)) => {
                let (mut t, _) = self.cond_guard(&b.left);
                t.extend(self.cond_guard(&b.right).0);
                (t, vec![])
            }
            syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::Or(_)) => {
                let (_, mut f) = self.cond_guard(&b.left);
                f.extend(self.cond_guard(&b.right).1);
                (vec![], f)
            }
            _ => (vec![], vec![]),
        }
    }
}

/// A name that reads as an enum variant: `Login`, `Some`. Not a constant (`MAX`, `A`), which
/// a pattern compares by value.
fn is_variant_name(n: &str) -> bool {
    n.chars().next().is_some_and(|c| c.is_uppercase()) && n.chars().any(|c| c.is_lowercase())
}

/// `Action::Login` for a path that reads as an enum variant, with `Self` named when the
/// `impl`'s type is known; `Some`, `None`, `Ok` and `Err` without their enum; the name alone
/// when no enum is written (`Login`, `module::Unit`).
fn variant_path(p: &syn::Path, self_name: Option<&str>) -> Option<String> {
    let mut it = p.segments.iter().rev();
    let last = it.next()?.ident.to_string();
    if !is_variant_name(&last) {
        return None;
    }
    if ["Some", "None", "Ok", "Err"].contains(&last.as_str()) {
        return Some(last);
    }
    Some(match (it.next().map(|s| s.ident.to_string()), self_name) {
        (Some(e), Some(n)) if e == "Self" => format!("{n}::{last}"),
        (Some(e), _) if e != "Self" && is_variant_name(&e) => format!("{e}::{last}"),
        _ => last,
    })
}

/// The variant an argument is, when it is written out: `Action::Get(op)`, `None`,
/// `Mode::Edit { path }`, behind `&` or not.
fn variant_lit(e: &syn::Expr, self_name: Option<&str>) -> Option<String> {
    match e {
        syn::Expr::Paren(p) => variant_lit(&p.expr, self_name),
        syn::Expr::Group(g) => variant_lit(&g.expr, self_name),
        syn::Expr::Reference(r) => variant_lit(&r.expr, self_name),
        syn::Expr::Path(p) if p.qself.is_none() => variant_path(&p.path, self_name),
        syn::Expr::Call(c) => match &*c.func {
            syn::Expr::Path(p) if p.qself.is_none() => variant_path(&p.path, self_name),
            _ => None,
        },
        syn::Expr::Struct(s) if s.qself.is_none() => variant_path(&s.path, self_name),
        _ => None,
    }
}

/// What a pattern says of the value it is matched against.
enum PatKind {
    /// It is one of these variants; `true` when every value of those variants matches.
    Variants(Vec<String>, bool),
    /// Anything matches: `_`, a name.
    Any,
    /// Nothing that can be told by a variant's name.
    Other,
}

fn pat_kind(p: &syn::Pat, self_name: Option<&str>) -> PatKind {
    let named = |path: &syn::Path, total: bool| match variant_path(path, self_name) {
        Some(n) => PatKind::Variants(vec![n], total),
        None => PatKind::Other,
    };
    match p {
        syn::Pat::Wild(_) => PatKind::Any,
        syn::Pat::Paren(p) => pat_kind(&p.pat, self_name),
        syn::Pat::Reference(r) => pat_kind(&r.pat, self_name),
        syn::Pat::Ident(i) => match &i.subpat {
            Some((_, sub)) => pat_kind(sub, self_name),
            None => {
                let n = i.ident.to_string();
                if is_variant_name(&n) {
                    PatKind::Variants(vec![n], true)
                } else if n.chars().next().is_some_and(|c| c.is_lowercase() || c == '_') {
                    PatKind::Any
                } else {
                    PatKind::Other
                }
            }
        },
        syn::Pat::Path(p) if p.qself.is_none() => named(&p.path, true),
        syn::Pat::TupleStruct(t) if t.qself.is_none() => named(&t.path, t.elems.iter().all(irrefutable)),
        syn::Pat::Struct(st) if st.qself.is_none() => named(&st.path, st.fields.iter().all(|f| irrefutable(&f.pat))),
        syn::Pat::Or(o) => {
            let mut all = vec![];
            let mut total = true;
            for c in &o.cases {
                match pat_kind(c, self_name) {
                    PatKind::Variants(vs, t) => {
                        all.extend(vs);
                        total &= t;
                    }
                    PatKind::Any => return PatKind::Any,
                    PatKind::Other => return PatKind::Other,
                }
            }
            PatKind::Variants(all, total)
        }
        _ => PatKind::Other,
    }
}

/// A pattern every value matches: `_`, `..`, a name, a tuple of those.
fn irrefutable(p: &syn::Pat) -> bool {
    match p {
        syn::Pat::Wild(_) | syn::Pat::Rest(_) => true,
        syn::Pat::Ident(i) => {
            let n = i.ident.to_string();
            n.chars().next().is_some_and(|c| c.is_lowercase() || c == '_') && i.subpat.as_ref().is_none_or(|(_, s)| irrefutable(s))
        }
        syn::Pat::Reference(r) => irrefutable(&r.pat),
        syn::Pat::Paren(p) => irrefutable(&p.pat),
        syn::Pat::Type(t) => irrefutable(&t.pat),
        syn::Pat::Tuple(t) => t.elems.iter().all(irrefutable),
        _ => false,
    }
}

impl<'ast> Visit<'ast> for BodyVisitor {
    // Variables: a block's bindings end with it; a binding the code below cannot type (a
    // pattern in a `match`, `for`, closure) hides an outer one of the same name.
    fn visit_block(&mut self, b: &'ast syn::Block) {
        let saved = self.env.clone();
        // What a `let .. else` in the block says of a parameter ends with the block.
        let n_guard = self.guard.len();
        // A `fn` declared in the block is callable anywhere in it (`fn open(..) -> io::Result<File>`).
        let saved_fns = self.local_fns.clone();
        let saved_uses = self.local_uses.clone();
        for s in &b.stmts {
            if let syn::Stmt::Item(syn::Item::Use(u)) = s {
                flatten_use(&u.tree, vec![], &mut self.local_uses, &mut vec![]);
            }
            if let syn::Stmt::Item(syn::Item::Fn(f)) = s {
                let ret = match &f.sig.output {
                    syn::ReturnType::Type(_, t) => dty(t, &self.generics),
                    syn::ReturnType::Default => None,
                };
                self.local_fns.insert(f.sig.ident.to_string(), ret);
            }
        }
        visit::visit_block(self, b);
        self.tail = match b.stmts.last() {
            Some(syn::Stmt::Expr(e, None)) => self.rty(e),
            _ => None,
        };
        self.guard.truncate(n_guard);
        self.env = saved;
        self.local_fns = saved_fns;
        self.local_uses = saved_uses;
    }

    // A `fn` inside a body is read as part of it: its parameters are typed from its signature,
    // and none of the body's variables are in scope.
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        let saved = std::mem::take(&mut self.env);
        for a in &f.sig.inputs {
            if let syn::FnArg::Typed(pt) = a {
                if let syn::Pat::Ident(pi) = &*pt.pat {
                    self.env.insert(pi.ident.to_string(), dty(&pt.ty, &self.generics).map(RTy::Decl));
                }
            }
        }
        // The body only: a parameter's pattern would read as an untyped binding.
        self.visit_block(&f.block);
        self.env = saved;
    }

    fn visit_expr_closure(&mut self, c: &'ast syn::ExprClosure) {
        for a in &c.attrs {
            self.visit_attribute(a);
        }
        self.closure(c, |_| {});
    }

    fn visit_expr_struct(&mut self, e: &'ast syn::ExprStruct) {
        if let Some(s) = e.path.segments.last() {
            self.body.structs.insert(s.ident.to_string());
        }
        if e.qself.is_none() {
            for f in &e.fields {
                if let (syn::Member::Named(n), Some(st)) = (&f.member, e.path.segments.last()) {
                    let kind = self.store_kind(&f.expr, &n.to_string());
                    self.body.field_stores.push((st.ident.to_string(), n.to_string(), kind));
                    if let Some(p) = self.given_param(&f.expr) {
                        self.body.param_stores.push((st.ident.to_string(), n.to_string(), p));
                    }
                }
                self.sink(&f.expr, Sink::Struct(path_segs(&e.path)));
                // A function (not a local) as the value: `drop: object_drop::<E> as unsafe fn(..)`.
                let mut v = &f.expr;
                while let syn::Expr::Cast(c) = v {
                    v = &c.expr;
                }
                if let syn::Expr::Path(p) = v {
                    let local = p.path.get_ident().is_some_and(|i| self.env.contains_key(&i.to_string()));
                    if p.qself.is_none() && !local {
                        self.body.struct_fns.push((path_segs(&e.path), path_segs(&p.path)));
                    }
                }
            }
        }
        visit::visit_expr_struct(self, e);
    }

    fn visit_expr_assign(&mut self, e: &'ast syn::ExprAssign) {
        if let Some(t) = self.rty(&e.left) {
            self.sink(&e.right, Sink::Assign(t));
        }
        if let syn::Expr::Field(syn::ExprField { member: syn::Member::Named(n), base, .. }) = &*e.left {
            let kind = self.store_kind(&e.right, &n.to_string());
            self.body.field_stores.push((of_self(base).to_string(), n.to_string(), kind));
            if let (true, Some(p)) = (matches!(&**base, syn::Expr::Path(b) if b.path.is_ident("self")), self.given_param(&e.right)) {
                self.body.param_stores.push(("Self".into(), n.to_string(), p));
            }
        }
        visit::visit_expr_assign(self, e);
    }

    fn visit_expr_for_loop(&mut self, e: &'ast syn::ExprForLoop) {
        let elem = self.rty(&e.expr).map(|t| RTy::Elem(Box::new(t)));
        self.visit_expr(&e.expr);
        // The loop calls `IntoIterator::into_iter` on the value, then `Iterator::next` on what
        // that returns: a walk of a directory happens there.
        let (at_for, at_in) = (e.for_token.span.start(), e.in_token.span.start());
        if let Some(t) = self.rty(&e.expr) {
            self.body.recv_rtys.insert((at_in.line, at_in.column), RTy::MRet(Box::new(t.clone()), "into_iter".into()));
            self.body.recv_rtys.insert((at_for.line, at_for.column), t);
        }
        if let Some(h) = recv_head(&e.expr) {
            self.body.recv_heads.insert((at_for.line, at_for.column), h.clone());
            self.body.recv_heads.insert((at_in.line, at_in.column), h);
            if is_place(&e.expr) {
                self.body.recv_direct.insert((at_for.line, at_for.column));
                self.body.recv_direct.insert((at_in.line, at_in.column));
            }
        }
        if let Some(c) = inner_call(&e.expr) {
            self.body.recv_call.insert((at_for.line, at_for.column), c.clone());
            self.body.recv_call.insert((at_in.line, at_in.column), c);
        }
        // A loop over an array, a range or a `vec![..]` written here runs std's iterator.
        let plain = plain_iter(&e.expr);
        for (m, at) in [("into_iter", at_for), ("next", at_in)] {
            if plain {
                break;
            }
            self.body.methods.push((m.to_string(), at.line, at.column, false));
            self.body.implicit.insert((at.line, at.column));
            self.at(at.line, at.column);
        }
        let saved = self.env.clone();
        self.visit_pat(&e.pat);
        if let Some(t) = elem {
            self.bind(&e.pat, t);
        }
        self.cond.push(format!("for {} in {}", cond_text(&e.pat), cond_text(&e.expr)));
        self.visit_block(&e.body);
        self.cond.pop();
        self.env = saved;
    }

    fn visit_arm(&mut self, a: &'ast syn::Arm) {
        let saved = self.env.clone();
        visit::visit_arm(self, a);
        self.env = saved;
    }

    // `match opt { Some(x) => .. }`: `x` is what `opt` holds.
    fn visit_expr_match(&mut self, e: &'ast syn::ExprMatch) {
        let held = self.rty(&e.expr).map(|t| RTy::Unwrap(Box::new(t)));
        for a in &e.attrs {
            self.visit_attribute(a);
        }
        let from = self.field_of(&e.expr);
        // `match action { Action::Login(..) => .. }` on a parameter: what each arm says of it.
        // `_` after arms that take every `Get` and every `Login` is neither.
        let param = self.intact_param(&e.expr);
        let mut covered: Vec<String> = vec![];
        self.visit_expr(&e.expr);
        for arm in &e.arms {
            let saved = self.env.clone();
            let n_guard = self.guard.len();
            if let Some(p) = &param {
                match pat_kind(&arm.pat, self.self_name.as_deref()) {
                    PatKind::Variants(vs, total) => {
                        self.guard.push((p.clone(), Want::In(vs.clone())));
                        if total && arm.guard.is_none() {
                            covered.extend(vs);
                        }
                    }
                    PatKind::Any if !covered.is_empty() => self.guard.push((p.clone(), Want::NotIn(covered.clone()))),
                    _ => {}
                }
            }
            for a in &arm.attrs {
                self.visit_attribute(a);
            }
            self.visit_pat(&arm.pat);
            self.took(from.clone(), &arm.pat);
            if let (Some(n), Some(t)) = (unwrapped_ident(&arm.pat), &held) {
                self.env.insert(n, Some(t.clone()));
            } else if let (syn::Pat::Struct(_) | syn::Pat::TupleStruct(_), Some(t)) = (&arm.pat, self.rty(&e.expr)) {
                self.bind(&arm.pat, t);
            }
            let mut c = format!("match {}: {}", cond_text(&e.expr), cond_text(&arm.pat));
            if let Some((_, g)) = &arm.guard {
                self.visit_expr(g);
                c = format!("{c} if {}", cond_text(g));
            }
            self.cond.push(c);
            self.visit_expr(&arm.body);
            self.cond.pop();
            self.guard.truncate(n_guard);
            self.env = saved;
        }
    }

    // `if let Some(x) = opt`, `while let Ok(x) = r`: `x` is what the value holds. The
    // binding lasts until the end of the `if` or `while` (see `visit_expr_if`).
    fn visit_expr_let(&mut self, e: &'ast syn::ExprLet) {
        let held = self.rty(&e.expr).map(|t| RTy::Unwrap(Box::new(t)));
        let from = self.field_of(&e.expr);
        self.visit_expr(&e.expr);
        self.visit_pat(&e.pat);
        self.took(from, &e.pat);
        if let (Some(n), Some(t)) = (unwrapped_ident(&e.pat), held) {
            self.env.insert(n, Some(t));
        }
    }

    fn visit_expr_while(&mut self, e: &'ast syn::ExprWhile) {
        let saved = self.env.clone();
        for a in &e.attrs {
            self.visit_attribute(a);
        }
        self.visit_expr(&e.cond);
        self.cond.push(format!("while {}", cond_text(&e.cond)));
        self.visit_block(&e.body);
        self.cond.pop();
        self.env = saved;
    }

    fn visit_pat_ident(&mut self, p: &'ast syn::PatIdent) {
        self.env.insert(p.ident.to_string(), None);
        // A new value under a parameter's name: the name no longer says what the caller passed.
        self.env.remove(&format!("#{}", p.ident));
        self.env.remove(&format!("%{}", p.ident));
        self.from_field.remove(&p.ident.to_string());
        visit::visit_pat_ident(self, p);
    }

    fn visit_local(&mut self, l: &'ast syn::Local) {
        // `let Some(x) = opt else { return };` on a parameter: the rest of the block runs for
        // that variant only.
        let after = l.init.as_ref().filter(|i| i.diverge.is_some()).and_then(|i| match (self.intact_param(&i.expr), pat_kind(&l.pat, self.self_name.as_deref())) {
            (Some(n), PatKind::Variants(vs, _)) => Some((n, Want::In(vs))),
            _ => None,
        });
        // `let Some(x) = opt else { .. }`: `x` is what `opt` holds.
        if let (Some(n), Some(init)) = (unwrapped_ident(&l.pat), &l.init) {
            let held = self.rty(&init.expr).map(|t| RTy::Unwrap(Box::new(t)));
            // The right side first: `let Some(v) = v() else ..` calls the function `v`.
            for a in &l.attrs {
                self.visit_attribute(a);
            }
            self.visit_expr(&init.expr);
            if let Some((_, d)) = &init.diverge {
                self.visit_expr(d);
            }
            self.visit_pat(&l.pat);
            self.env.insert(n, held);
            self.guard.extend(after);
            return;
        }
        let (name, declared) = match &l.pat {
            syn::Pat::Ident(pi) => (Some(pi.ident.to_string()), None),
            syn::Pat::Type(pt) => match &*pt.pat {
                syn::Pat::Ident(pi) => (Some(pi.ident.to_string()), dty(&pt.ty, &self.generics).map(RTy::Decl)),
                _ => (None, None),
            },
            _ => (None, None),
        };
        // `let x = x.foo();`: the right side sees the old `x`.
        let mut inferred = l.init.as_ref().and_then(|i| self.rty(&i.expr));
        for a in &l.attrs {
            self.visit_attribute(a);
        }
        if let Some(init) = &l.init {
            self.visit_expr(&init.expr);
            if inferred.is_none() && matches!(&*init.expr, syn::Expr::Block(_) | syn::Expr::Unsafe(_)) {
                inferred = self.tail.take();
            }
            if let Some((_, d)) = &init.diverge {
                self.visit_expr(d);
            }
        }
        let from = l.init.as_ref().and_then(|i| self.field_of(&i.expr));
        self.visit_pat(&l.pat);
        self.took(from, &l.pat);
        if let Some(n) = name {
            if l.init.as_ref().is_some_and(|i| closure_arg(&i.expr).is_some()) {
                self.closure_vars.insert(n.clone());
            }
            // `let conv = StateID::from_u32;`: the function is named here, and counted here.
            // `let f = callback;`: as much the caller's as `callback` is.
            if let Some(syn::Expr::Path(p)) = l.init.as_ref().map(|i| &*i.expr) {
                match p.path.get_ident().map(|i| i.to_string()).filter(|s| self.env.contains_key(s)) {
                    Some(src) => {
                        if self.given.contains(&src) {
                            self.given.insert(n.clone());
                        }
                        if self.closure_vars.contains(&src) {
                            self.closure_vars.insert(n.clone());
                        }
                    }
                    None if p.qself.is_none() => {
                        self.closure_vars.insert(n.clone());
                    }
                    None => {}
                }
            }
            self.env.insert(n, declared.or(inferred));
        } else if let (syn::Pat::Struct(_) | syn::Pat::Tuple(_), Some(t)) = (&l.pat, inferred) {
            self.bind(&l.pat, t);
        }
        self.guard.extend(after);
    }

    fn visit_expr_field(&mut self, e: &'ast syn::ExprField) {
        if let syn::Member::Named(i) = &e.member {
            let at = i.span().start();
            self.note_ret((at.line, at.column), &syn::Expr::Field(e.clone()));
        }
        visit::visit_expr_field(self, e);
    }

    fn visit_expr_path(&mut self, e: &'ast syn::ExprPath) {
        if let Some(i) = e.path.get_ident() {
            let at = i.span().start();
            self.note_ret((at.line, at.column), &syn::Expr::Path(e.clone()));
        }
        // Covers both calls `f(x)` and function references `map(f)`.
        // A bare `self` is the receiver, not a path to the enclosing module.
        // A local variable or parameter is not the function of the same name (`config` passed
        // on is not `fn config`).
        let local = e.path.get_ident().is_some_and(|i| self.env.contains_key(&i.to_string()));
        if e.qself.is_none() && !e.path.is_ident("self") && !local {
            let mut segs: Segs = e.path.segments.iter().map(|s| s.ident.to_string()).collect();
            // `use std::fs::remove_file;` written in this body.
            if let Some(full) = segs.first().and_then(|s| self.local_uses.get(s)) {
                segs = full.iter().cloned().chain(segs.iter().skip(1).cloned()).collect();
            }
            let at = e.path.segments.last().map_or(e.span().start(), |s| s.ident.span().start());
            self.body.refs.push((segs, at.line, at.column));
            self.at(at.line, at.column);
        }
        visit::visit_expr_path(self, e);
    }

    fn visit_expr_call(&mut self, e: &'ast syn::ExprCall) {
        if let syn::Expr::Path(p) = &*e.func {
            if p.path.is_ident("Err") {
                let line = p.path.span().start().line;
                self.exit(line, "Err(..)".into(), None, message(&e.args.to_token_stream()));
            }
        }
        // `Wrapper(w)`, `Self(w)`: a parameter into a tuple struct's field.
        if let syn::Expr::Path(p) = &*e.func {
            if let Some(last) = p.path.segments.last().map(|s| s.ident.to_string()) {
                if last.starts_with(|c: char| c.is_ascii_uppercase()) && !["Some", "Ok", "Err"].contains(&last.as_str()) {
                    for (i, a) in e.args.iter().enumerate() {
                        if let Some(q) = self.given_param(a) {
                            self.body.param_stores.push((last.clone(), i.to_string(), q));
                        }
                    }
                }
            }
        }
        let named = match &*e.func {
            syn::Expr::Path(p) => p.path.segments.last().map(|s| s.ident.span().start()),
            _ => None,
        };
        // What is a value and what is called: see `Func::value_refs`. A path passed to a call
        // that makes a value of it (`Some(f)`, `Box::new(f)`, `Exec::Builtin(f)`) is kept, not run.
        let local_callee = matches!(&*e.func, syn::Expr::Path(p) if p.path.get_ident().is_some_and(|i| self.env.contains_key(&i.to_string())));
        match named {
            Some(at) if !local_callee => {
                self.body.callee_pos.insert((at.line, at.column));
            }
            // Not a local declared as a closure (`f: &dyn Fn()`, `F: FnMut`): a function kept as
            // a value is not what it runs.
            _ if matches!(&*e.func, syn::Expr::Path(p) if p.path.get_ident().is_some_and(|i| self.env.get(&i.to_string()).is_some_and(|t| t.as_ref().is_some_and(holds_closure)))) => {}
            _ => self.body.ptr_calls.push((e.func.span().start().line, e.args.len())),
        }
        let keeps = matches!(&*e.func, syn::Expr::Path(p) if p.path.segments.last().is_some_and(|s| {
            let n = s.ident.to_string();
            n == "new" || n == "from" || n == "pin" || n.starts_with(|ch: char| ch.is_ascii_uppercase())
        }));
        if !keeps {
            for a in &e.args {
                if let Some(at) = path_pos(a) {
                    self.body.arg_pos.insert(at);
                }
            }
        }
        if let (Some(at), Some(a), syn::Expr::Path(p)) = (named, e.args.first(), &*e.func) {
            let name = p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join("::");
            self.body.args.push((name, at.line, cond_text(a)));
        }
        if let Some(at) = named {
            if let Some(c) = self.call_args(e.args.iter(), true) {
                self.body.const_args.insert((at.line, at.column), c);
            }
            for a in &e.args {
                self.sink(a, Sink::Call { at: (at.line, at.column), recv: None });
            }
        }
        // `io::copy(&mut reader, &mut writer)` reads the one and writes the other: as calls of
        // `read` and `write_all` on them (a `File`'s write is a write to the file).
        if let syn::Expr::Path(p) = &*e.func {
            let segs: Vec<String> = p.path.segments.iter().map(|s| s.ident.to_string()).collect();
            if segs.ends_with(&["io".to_string(), "copy".to_string()]) && e.args.len() == 2 {
                for (a, m) in e.args.iter().zip(["read", "write_all"]) {
                    let mut a = a;
                    while let syn::Expr::Reference(r) = a {
                        a = &r.expr;
                    }
                    let at = a.span().start();
                    if let Some(t) = self.rty(a) {
                        self.body.recv_rtys.insert((at.line, at.column), t);
                    }
                    if let Some(h) = recv_head(a) {
                        self.body.recv_heads.insert((at.line, at.column), h);
                    }
                    self.body.methods.push((m.to_string(), at.line, at.column, false));
                    self.at(at.line, at.column);
                }
            }
        }
        // A call of a local value that is not the caller's (a parameter) and not a closure
        // written here: what a call returned or a pattern took out of one.
        if let syn::Expr::Path(p) = &*e.func {
            if let Some(n) = p.path.get_ident().map(|i| i.to_string()) {
                let local = self.env.contains_key(&n) && !self.given.contains(&n) && !self.closure_vars.contains(&n) && !self.local_fns.contains_key(&n);
                let untraced = match self.rty(&e.func) {
                    None => true,
                    Some(t) => from_call(&t),
                };
                if local && untraced {
                    let line = e.func.span().start().line;
                    match self.from_field.get(&n) {
                        Some((st, f)) => self.body.field_calls.push((st.clone(), f.clone(), line)),
                        None => self.body.value_calls.push((n, line)),
                    }
                }
            }
        }
        // A call of a value: a variable or a field holding a closure (`(self.work)(state)`).
        if let Some(t) = self.rty(&e.func) {
            let at = named.unwrap_or_else(|| e.func.span().start());
            self.body.fn_calls.push((t, at.line, at.column));
            self.at(at.line, at.column);
        }
        visit::visit_expr_call(self, e);
    }

    fn visit_expr_try(&mut self, t: &'ast syn::ExprTry) {
        // The call whose error `?` returns: through `.map_err(..)`, `.context(..)` and the like.
        let mut e = &*t.expr;
        loop {
            match e {
                syn::Expr::MethodCall(m)
                    if matches!(m.method.to_string().as_str(), "map_err" | "context" | "with_context" | "ok_or" | "ok_or_else" | "into") =>
                {
                    e = &m.receiver
                }
                syn::Expr::Paren(p) => e = &p.expr,
                syn::Expr::Await(a) => e = &a.base,
                _ => break,
            }
        }
        let called = match e {
            syn::Expr::Call(c) => match &*c.func {
                // `Type::new`, not a bare `new`.
                syn::Expr::Path(p) => p.path.segments.last().map(|s| {
                    let n = p.path.segments.len();
                    let name = if n > 1 { format!("{}::{}", p.path.segments[n - 2].ident, s.ident) } else { s.ident.to_string() };
                    (name, s.ident.span().start().line)
                }),
                _ => None,
            },
            syn::Expr::MethodCall(m) => Some((m.method.to_string(), m.method.span().start().line)),
            _ => None,
        };
        if let Some(c) = called {
            self.body.tried.push(c);
        }
        visit::visit_expr_try(self, t);
    }

    fn visit_expr_return(&mut self, r: &'ast syn::ExprReturn) {
        if let Some(e) = &r.expr {
            let from = self.body.rets.len();
            ret_places(e, &mut self.body.rets);
            let at: Vec<(usize, usize)> = self.body.rets[from..].iter().map(|(_, l, c)| (*l, *c)).collect();
            self.ret_at.extend(at);
        }
        visit::visit_expr_return(self, r);
    }

    fn visit_expr_method_call(&mut self, e: &'ast syn::ExprMethodCall) {
        let on_self = matches!(&*e.receiver, syn::Expr::Path(p) if p.path.is_ident("self"));
        let at = e.method.span().start();
        let mname = e.method.to_string();
        // A warning or an error printed for the user (`shell.warn(..)`, `diag.error("..")`), a
        // context added to an error (`.with_context(|| format!(..))`). `.error(..)` and `.note(..)`
        // also name other things (a builder's setter): those count with a message written out.
        let shown = match mname.as_str() {
            "warn" | "error" | "note" => !e.args.is_empty(),
            "context" | "with_context" => true,
            _ => false,
        };
        if shown {
            let msg = message(&e.args.to_token_stream());
            if mname == "warn" || msg.starts_with('"') {
                self.exit(at.line, format!(".{mname}(..)"), None, msg);
            }
        }
        self.note_ret((at.line, at.column), &syn::Expr::MethodCall(e.clone()));
        self.body.argc.insert((at.line, at.column), e.args.len());
        for a in &e.args {
            if let Some(p) = path_pos(a) {
                self.body.arg_pos.insert(p);
            }
        }
        // `self.hooks.push(hook)`: into the field.
        if matches!(
            e.method.to_string().as_str(),
            "push" | "push_back" | "push_front" | "insert" | "or_insert" | "or_insert_with" | "set" | "replace" | "get_or_insert" | "get_or_insert_with" | "extend" | "append"
        ) {
            if let Some((st, fld)) = direct_field(&e.receiver) {
                let kind = e.args.iter().map(|a| self.store_kind(a, &fld)).max().unwrap_or(0);
                self.body.field_stores.push((st.to_string(), fld, kind));
            }
        }
        if let Some(a) = e.args.first() {
            self.body.args.push((e.method.to_string(), at.line, cond_text(a)));
        }
        // `OpenOptions::new().create_new(true).write(true).open(p)`: one place, the `open`,
        // with what the file is opened for. (Modes set in statements of their own are seen
        // one by one: see `STD_BUILDERS`.)
        if e.method == "open" {
            if let Some(modes) = open_modes(&e.receiver) {
                let write: Vec<&str> =
                    modes.iter().map(|(m, _)| m.as_str()).filter(|m| matches!(*m, "write" | "append" | "create" | "create_new" | "truncate")).collect();
                if !write.is_empty() {
                    let arg = e.args.first().map(cond_text).unwrap_or_default();
                    let what = format!("std::fs::OpenOptions::open({arg}) with {}", write.join(", "));
                    if modes.iter().any(|(m, _)| m == "read") {
                        self.body.direct.push(("fs.read".into(), what.clone(), at.line));
                    }
                    self.body.direct.push(("fs.write".into(), what, at.line));
                    self.skip.insert((at.line, at.column));
                    self.skip.extend(modes.iter().map(|(_, p)| *p));
                }
            }
        }
        let skipped = self.skip.contains(&(at.line, at.column));
        // `.unwrap()` and its like: each is a place the function can panic at, and a nearer
        // witness than any call.
        if matches!(e.method.to_string().as_str(), "unwrap" | "expect" | "unwrap_err" | "expect_err") {
            self.body.direct.push(("panic".into(), format!(".{}()", e.method), at.line));
        }
        if matches!(e.method.to_string().as_str(), "push" | "push_back" | "push_front") && e.args.len() == 1 {
            if let syn::Expr::Path(p) = &*e.receiver {
                if let Some(id) = p.path.get_ident() {
                    if let Some(t) = self.rty(&e.args[0]) {
                        self.pushed.entry(id.to_string()).or_insert(t);
                    }
                }
            }
        }
        if let Some(t) = self.rty(&e.receiver) {
            self.body.recv_rtys.insert((at.line, at.column), t);
        }
        if !skipped {
            self.body.methods.push((e.method.to_string(), at.line, at.column, on_self));
        }
        if let Some(h) = recv_head(&e.receiver) {
            self.body.recv_heads.insert((at.line, at.column), h);
            if is_place(&e.receiver) {
                self.body.recv_direct.insert((at.line, at.column));
            }
        }
        if let Some(c) = inner_call(&e.receiver) {
            self.body.recv_call.insert((at.line, at.column), c);
        }
        self.at(at.line, at.column);
        if let Some(c) = self.call_args(e.args.iter(), false) {
            self.body.const_args.insert((at.line, at.column), c);
        }
        self.visit_expr(&e.receiver);
        let elem = if ELEM_CLOSURE_METHODS.contains(&e.method.to_string().as_str()) {
            self.rty(&e.receiver).map(|t| RTy::Elem(Box::new(t)))
        } else if matches!(e.method.to_string().as_str(), "unwrap_or_else" | "map_err" | "or_else" | "inspect_err") {
            // A `Result`'s error (an `Option`'s closures here take nothing).
            self.rty(&e.receiver).map(|t| RTy::Part(Box::new(t), 1))
        } else {
            None
        };
        let recv = self.rty(&e.receiver);
        for a in &e.args {
            self.sink(a, Sink::Call { at: (at.line, at.column), recv: recv.clone() });
            match (a, &elem) {
                (syn::Expr::Closure(c), Some(t)) => {
                    // Comparators (`sort_by(|a, b| ..)`) take two elements.
                    let two = e.method.to_string().ends_with("_by") && !e.method.to_string().ends_with("_by_key");
                    self.closure(c, |v| {
                        for p in c.inputs.iter().take(if two { 2 } else { 1 }) {
                            v.bind(p, t.clone());
                        }
                    });
                }
                _ => self.visit_expr(a),
            }
        }
    }

    fn visit_expr_if(&mut self, e: &'ast syn::ExprIf) {
        // Names bound in the condition (`if let`) are in scope in the first branch only.
        let saved = self.env.clone();
        // `if let Some(x) = opt` on a parameter, read before the pattern's names hide it.
        let (let_true, let_false) = self.let_guard(&e.cond);
        self.visit_expr(&e.cond);
        let (mut on_true, mut on_false) = self.cond_guard(&e.cond);
        on_true.extend(let_true);
        on_false.extend(let_false);
        let n = self.guard.len();
        let text = cond_text(&e.cond);
        // `--assume NAME=VALUE`: a branch the assumed values rule out is not read.
        let decided = assumed(&e.cond);
        if decided.is_some() {
            SKIPPED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        self.guard.extend(on_true);
        self.cond.push(format!("if {text}"));
        if decided != Some(false) {
            self.visit_block(&e.then_branch);
        }
        self.cond.pop();
        self.guard.truncate(n);
        self.env = saved;
        if let (Some((_, el)), false) = (&e.else_branch, decided == Some(true)) {
            self.guard.extend(on_false);
            // `else if`: its own condition is pushed inside.
            let chained = matches!(&**el, syn::Expr::If(_));
            if !chained {
                self.cond.push(format!("else of if {text}"));
            }
            self.visit_expr(el);
            if !chained {
                self.cond.pop();
            }
            self.guard.truncate(n);
        }
    }

    // `#[cfg(unix)] sys::chown(..);`, `#[cfg(windows)] { .. }`: code of one platform.
    fn visit_stmt(&mut self, s: &'ast syn::Stmt) {
        let label = match s {
            syn::Stmt::Local(l) => cfg_label(&l.attrs),
            syn::Stmt::Expr(e, _) => cfg_label(expr_attrs(e)),
            syn::Stmt::Macro(m) => cfg_label(&m.attrs),
            syn::Stmt::Item(_) => String::new(),
        };
        if label.is_empty() {
            return visit::visit_stmt(self, s);
        }
        self.cond.push(format!("#[{label}]"));
        visit::visit_stmt(self, s);
        self.cond.pop();
    }

    fn visit_expr_unsafe(&mut self, e: &'ast syn::ExprUnsafe) {
        self.body.direct.push(("unsafe".into(), "unsafe block".into(), e.span().start().line));
        visit::visit_expr_unsafe(self, e);
    }

    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        let name = m.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default();
        let line = m.path.span().start().line;
        let effect = match name.as_str() {
            "println" | "print" => Some("stdout"),
            "eprintln" | "eprint" | "dbg" => Some("stderr"),
            "panic" | "unreachable" | "assert" | "assert_eq" | "assert_ne" => Some("panic"),
            // A stub is "not built yet", not "may panic": its effects are
            // unknown until it is implemented, and that is tracked as todo.
            "todo" | "unimplemented" => {
                self.todo = true;
                None
            }
            _ => None,
        };
        if let Some(e) = effect {
            self.body.direct.push((e.into(), format!("{name}!"), line));
        }
        match name.as_str() {
            "bail" | "panic" | "unreachable" | "anyhow" | "format_err" | "todo" | "unimplemented" => {
                self.exit(line, format!("{name}!"), None, message(&m.tokens))
            }
            // `log` and `tracing`: a warning or an error reported, not returned.
            "warn" | "error" => self.exit(line, format!("{name}!"), None, message(&m.tokens)),
            "ensure" | "assert" => {
                if let Ok(args) = m.parse_body_with(Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated) {
                    if let Some(c) = args.first() {
                        let rest: proc_macro2::TokenStream = args.iter().skip(1).map(|a| a.to_token_stream()).collect();
                        let msg = if rest.is_empty() { String::new() } else { message(&rest) };
                        self.exit(line, format!("{name}!"), Some(format!("unless {}", cond_text(c))), msg);
                    }
                }
            }
            _ => {}
        }
        // `write!(w, ..)`: a write to `w`.
        if name == "write" || name == "writeln" {
            if let Ok(args) = m.parse_body_with(Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated) {
                if let Some(w) = args.first() {
                    let p = self.given_param(w);
                    let t = self.rty(w);
                    self.body.macro_writes.push((line, p, t));
                }
            }
        }
        // Macro arguments are opaque tokens to syn; most macros take
        // comma-separated expressions, so try that and look inside.
        if let Ok(args) = m.parse_body_with(Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated) {
            for a in &args {
                self.visit_expr(a);
            }
        }
        visit::visit_macro(self, m);
    }
}

fn flatten_use(tree: &syn::UseTree, prefix: Segs, out: &mut BTreeMap<String, Segs>, globs: &mut Vec<Segs>) {
    match tree {
        syn::UseTree::Path(p) => {
            let mut pre = prefix;
            pre.push(p.ident.to_string());
            flatten_use(&p.tree, pre, out, globs);
        }
        syn::UseTree::Name(n) => {
            let name = n.ident.to_string();
            if name == "self" {
                if let Some(last) = prefix.last() {
                    out.insert(last.clone(), prefix.clone());
                }
            } else {
                let mut full = prefix;
                full.push(name.clone());
                out.insert(name, full);
            }
        }
        syn::UseTree::Rename(r) => {
            let mut full = prefix;
            let n = r.ident.to_string();
            if n != "self" {
                full.push(n);
            }
            RENAMED.with(|s| {
                let mut s = s.borrow_mut();
                s.insert(r.rename.to_string());
                s.extend(full.last().cloned());
            });
            out.insert(r.rename.to_string(), full);
        }
        syn::UseTree::Glob(_) => globs.push(prefix),
        syn::UseTree::Group(g) => {
            for t in &g.items {
                flatten_use(t, prefix.clone(), out, globs);
            }
        }
    }
}

pub fn pretty_sig(sig: &syn::Signature) -> String {
    let f = syn::ItemFn {
        attrs: vec![],
        vis: syn::Visibility::Inherited,
        sig: sig.clone(),
        block: Box::new(syn::parse_quote!({})),
    };
    let file = syn::File { shebang: None, attrs: vec![], items: vec![syn::Item::Fn(f)] };
    let s = prettyplease::unparse(&file);
    let joined = s.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ");
    joined.trim_end().trim_end_matches("{}").trim_end().replace("( ", "(").replace(", )", ")")
}

/// The types a function returns by value: `CargoResult<Option<Cache>>` gives `CargoResult`,
/// `Option` and `Cache`. Borrows (`&T`, `Ref<T>`, guards) are skipped: the caller does not
/// own a `T` through them, so dropping them does not drop a `T`.
fn ret_types(sig: &syn::Signature, self_ty: Option<&str>) -> Vec<String> {
    fn walk(ty: &syn::Type, self_ty: Option<&str>, out: &mut Vec<String>) {
        match ty {
            syn::Type::Path(tp) => {
                let Some(last) = tp.path.segments.last() else { return };
                let name = last.ident.to_string();
                if ["Ref", "RefMut", "MutexGuard", "RwLockReadGuard", "RwLockWriteGuard", "Cow", "PhantomData"]
                    .contains(&name.as_str())
                {
                    return;
                }
                out.push(if name == "Self" { self_ty.unwrap_or("Self").to_string() } else { name });
                if let syn::PathArguments::AngleBracketed(ab) = &last.arguments {
                    for a in &ab.args {
                        if let syn::GenericArgument::Type(t) = a {
                            walk(t, self_ty, out);
                        }
                    }
                }
            }
            syn::Type::Tuple(t) => t.elems.iter().for_each(|e| walk(e, self_ty, out)),
            syn::Type::Paren(p) => walk(&p.elem, self_ty, out),
            syn::Type::Group(g) => walk(&g.elem, self_ty, out),
            _ => {}
        }
    }
    let mut out = vec![];
    if let syn::ReturnType::Type(_, ty) = &sig.output {
        walk(ty, self_ty, &mut out);
    }
    out.sort();
    out.dedup();
    out
}

fn error_types(sig: &syn::Signature) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let syn::ReturnType::Type(_, ty) = &sig.output else { return out };
    let syn::Type::Path(tp) = &**ty else { return out };
    let segs: Vec<_> = tp.path.segments.iter().collect();
    let Some(last) = segs.last() else { return out };
    if last.ident != "Result" {
        return out;
    }
    if let syn::PathArguments::AngleBracketed(ab) = &last.arguments {
        let tys: Vec<_> = ab
            .args
            .iter()
            .filter_map(|a| if let syn::GenericArgument::Type(t) = a { Some(t) } else { None })
            .collect();
        if tys.len() == 2 {
            out.insert(compact(&tys[1].to_token_stream().to_string()));
        } else if segs.len() >= 2 {
            // `io::Result<T>` and friends.
            out.insert(format!("{}::Error", segs[segs.len() - 2].ident));
        }
    }
    out
}

/// Tidy a token string: `io :: Error` -> `io::Error`, `Box < dyn E >` -> `Box<dyn E>`.
pub fn compact(s: &str) -> String {
    s.replace(" :: ", "::")
        .replace(":: ", "::")
        .replace(" < ", "<")
        .replace("< ", "<")
        .replace(" >", ">")
        .replace(" ,", ",")
        .replace("& ", "&")
}

fn type_name(t: &syn::Type) -> String {
    match t {
        syn::Type::Path(tp) => tp.path.segments.last().map(|s| s.ident.to_string()).unwrap_or_default(),
        other => compact(&other.to_token_stream().to_string()),
    }
}

fn doc_of(attrs: &[syn::Attribute]) -> String {
    let mut lines = vec![];
    for a in attrs {
        if !a.path().is_ident("doc") {
            continue;
        }
        if let syn::Meta::NameValue(nv) = &a.meta {
            if let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) = &nv.value {
                let l = s.value().trim().to_string();
                if !l.is_empty() {
                    lines.push(l);
                }
            }
        }
    }
    lines.join(" ")
}

fn path_attr(attrs: &[syn::Attribute]) -> Option<String> {
    attrs.iter().find(|a| a.path().is_ident("path")).and_then(|a| match &a.meta {
        syn::Meta::NameValue(nv) => match &nv.value {
            syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(s.value()),
            _ => None,
        },
        _ => None,
    })
}

/// The files a module is read from on one platform or another:
/// `#[cfg_attr(unix, path = "unix.rs")] #[cfg_attr(windows, path = "windows.rs")] mod platform;`.
fn cfg_paths(attrs: &[syn::Attribute]) -> Vec<String> {
    let mut out = vec![];
    for a in attrs.iter().filter(|a| a.path().is_ident("cfg_attr")) {
        let Ok(args) = a.parse_args_with(Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated) else { continue };
        for m in args.iter().skip(1) {
            if let syn::Meta::NameValue(nv) = m {
                if let (true, syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. })) = (nv.path.is_ident("path"), &nv.value) {
                    out.push(s.value());
                }
            }
        }
    }
    out
}

fn is_pub_vis(v: &syn::Visibility) -> bool {
    !matches!(v, syn::Visibility::Inherited)
}

/// What a `cfg` predicate is, knowing only the enabled features (and that tests are not
/// built): None when it depends on anything else (`unix`, `debug_assertions`, ...).
fn cfg_value(m: &syn::Meta, feats: &BTreeSet<String>) -> Option<bool> {
    match m {
        syn::Meta::NameValue(nv) if nv.path.is_ident("feature") => match &nv.value {
            syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(s), .. }) => Some(feats.contains(&s.value())),
            _ => None,
        },
        syn::Meta::Path(p) if p.is_ident("test") => Some(false),
        syn::Meta::List(l) => {
            let args = l.parse_args_with(Punctuated::<syn::Meta, syn::Token![,]>::parse_terminated).ok()?;
            let vals: Vec<Option<bool>> = args.iter().map(|a| cfg_value(a, feats)).collect();
            if l.path.is_ident("not") {
                match vals[..] {
                    [v] => v.map(|b| !b),
                    _ => None,
                }
            } else if l.path.is_ident("all") {
                if vals.contains(&Some(false)) {
                    Some(false)
                } else if vals.iter().all(|v| *v == Some(true)) {
                    Some(true)
                } else {
                    None
                }
            } else if l.path.is_ident("any") {
                if vals.contains(&Some(true)) {
                    Some(true)
                } else if vals.iter().all(|v| *v == Some(false)) {
                    Some(false)
                } else {
                    None
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Whether a `#[cfg(..)]` among `attrs` is known to be false.
fn cfg_off(attrs: &[syn::Attribute], feats: &BTreeSet<String>) -> bool {
    attrs
        .iter()
        .any(|a| a.path().is_ident("cfg") && a.parse_args::<syn::Meta>().ok().and_then(|m| cfg_value(&m, feats)) == Some(false))
}

fn item_attrs(i: &syn::Item) -> &[syn::Attribute] {
    use syn::Item::*;
    match i {
        Const(x) => &x.attrs,
        Enum(x) => &x.attrs,
        ExternCrate(x) => &x.attrs,
        Fn(x) => &x.attrs,
        ForeignMod(x) => &x.attrs,
        Impl(x) => &x.attrs,
        Macro(x) => &x.attrs,
        Mod(x) => &x.attrs,
        Static(x) => &x.attrs,
        Struct(x) => &x.attrs,
        Trait(x) => &x.attrs,
        TraitAlias(x) => &x.attrs,
        Type(x) => &x.attrs,
        Union(x) => &x.attrs,
        Use(x) => &x.attrs,
        _ => &[],
    }
}

fn expr_attrs(e: &syn::Expr) -> &[syn::Attribute] {
    use syn::Expr::*;
    match e {
        Assign(x) => &x.attrs,
        Block(x) => &x.attrs,
        Call(x) => &x.attrs,
        ForLoop(x) => &x.attrs,
        If(x) => &x.attrs,
        Loop(x) => &x.attrs,
        Macro(x) => &x.attrs,
        Match(x) => &x.attrs,
        MethodCall(x) => &x.attrs,
        Path(x) => &x.attrs,
        Return(x) => &x.attrs,
        Try(x) => &x.attrs,
        Unsafe(x) => &x.attrs,
        While(x) => &x.attrs,
        _ => &[],
    }
}

/// Removes what `#[cfg(feature = "..")]` turns off: items, impl and trait members, statements,
/// `match` arms.
struct CfgFilter<'a>(&'a BTreeSet<String>);

impl syn::visit_mut::VisitMut for CfgFilter<'_> {
    fn visit_file_mut(&mut self, f: &mut syn::File) {
        f.items.retain(|i| !cfg_off(item_attrs(i), self.0));
        syn::visit_mut::visit_file_mut(self, f);
    }

    fn visit_item_mod_mut(&mut self, m: &mut syn::ItemMod) {
        if let Some((_, items)) = &mut m.content {
            items.retain(|i| !cfg_off(item_attrs(i), self.0));
        }
        syn::visit_mut::visit_item_mod_mut(self, m);
    }

    fn visit_item_impl_mut(&mut self, i: &mut syn::ItemImpl) {
        i.items.retain(|ii| {
            let attrs: &[syn::Attribute] = match ii {
                syn::ImplItem::Const(x) => &x.attrs,
                syn::ImplItem::Fn(x) => &x.attrs,
                syn::ImplItem::Type(x) => &x.attrs,
                syn::ImplItem::Macro(x) => &x.attrs,
                _ => &[],
            };
            !cfg_off(attrs, self.0)
        });
        syn::visit_mut::visit_item_impl_mut(self, i);
    }

    fn visit_item_trait_mut(&mut self, t: &mut syn::ItemTrait) {
        t.items.retain(|ti| {
            let attrs: &[syn::Attribute] = match ti {
                syn::TraitItem::Const(x) => &x.attrs,
                syn::TraitItem::Fn(x) => &x.attrs,
                syn::TraitItem::Type(x) => &x.attrs,
                syn::TraitItem::Macro(x) => &x.attrs,
                _ => &[],
            };
            !cfg_off(attrs, self.0)
        });
        syn::visit_mut::visit_item_trait_mut(self, t);
    }

    fn visit_block_mut(&mut self, b: &mut syn::Block) {
        b.stmts.retain(|s| {
            let attrs: &[syn::Attribute] = match s {
                syn::Stmt::Local(l) => &l.attrs,
                syn::Stmt::Item(i) => item_attrs(i),
                syn::Stmt::Expr(e, _) => expr_attrs(e),
                syn::Stmt::Macro(m) => &m.attrs,
            };
            !cfg_off(attrs, self.0)
        });
        syn::visit_mut::visit_block_mut(self, b);
    }

    fn visit_expr_match_mut(&mut self, m: &mut syn::ExprMatch) {
        m.arms.retain(|a| !cfg_off(&a.attrs, self.0));
        syn::visit_mut::visit_expr_match_mut(self, m);
    }
}

fn is_cfg_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("cfg") && a.meta.to_token_stream().to_string().contains("test"))
}

fn is_test(attrs: &[syn::Attribute]) -> bool {
    attrs.iter().any(|a| a.path().is_ident("test"))
}

/// `--assume NAME=VALUE`: while the crate is read, a condition that tests a variable, a field
/// or a method without arguments named NAME (`dry_run`, `self.dry_run`, `opts.dry_run()`) has
/// that value, and the branch it rules out is left out. Dependencies are read without it.
pub static ASSUME: std::sync::Mutex<Vec<(String, bool)>> = std::sync::Mutex::new(Vec::new());
/// How many `if`s the assumed values decided.
pub static SKIPPED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The value of `cond` under `ASSUME`, if it decides it.
fn assumed(cond: &syn::Expr) -> Option<bool> {
    // NAME matches the expression's last part, or more of it (`spec.is_empty` for
    // `opts.spec.is_empty()`, not every `is_empty()`).
    let named = |e: &syn::Expr| {
        let text = dotted(e)?;
        ASSUME.lock().ok()?.iter().find(|(n, _)| text == *n || text.ends_with(&format!(".{n}"))).map(|(_, v)| *v)
    };
    match cond {
        syn::Expr::Path(_) | syn::Expr::Field(_) => named(cond),
        syn::Expr::MethodCall(m) if m.args.is_empty() => named(cond),
        syn::Expr::Unary(u) if matches!(u.op, syn::UnOp::Not(_)) => assumed(&u.expr).map(|v| !v),
        syn::Expr::Paren(p) => assumed(&p.expr),
        syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::And(_)) => match (assumed(&b.left), assumed(&b.right)) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        },
        syn::Expr::Binary(b) if matches!(b.op, syn::BinOp::Or(_)) => match (assumed(&b.left), assumed(&b.right)) {
            (Some(true), _) | (_, Some(true)) => Some(true),
            (Some(false), Some(false)) => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// `opts.spec.is_empty()` as `opts.spec.is_empty`: variables, fields and argument-less method
/// calls only.
fn dotted(e: &syn::Expr) -> Option<String> {
    match e {
        syn::Expr::Path(p) if p.qself.is_none() => Some(p.path.segments.iter().map(|s| s.ident.to_string()).collect::<Vec<_>>().join(".")),
        syn::Expr::Field(f) => match &f.member {
            syn::Member::Named(i) => Some(match dotted(&f.base) {
                Some(b) => format!("{b}.{i}"),
                None => i.to_string(),
            }),
            _ => None,
        },
        syn::Expr::MethodCall(m) if m.args.is_empty() => Some(match dotted(&m.receiver) {
            Some(b) => format!("{b}.{}", m.method),
            None => m.method.to_string(),
        }),
        syn::Expr::Paren(p) => dotted(&p.expr),
        syn::Expr::Reference(r) => dotted(&r.expr),
        _ => None,
    }
}

/// `t` is one of the type parameters in `g`, maybe behind `&`, `&mut`, `Box`, `Arc` or `Rc`.
fn param_type(t: &syn::Type, g: &Generics) -> bool {
    match t {
        syn::Type::Reference(r) => param_type(&r.elem, g),
        syn::Type::Paren(p) => param_type(&p.elem, g),
        syn::Type::Path(p) if p.qself.is_none() => {
            if let Some(i) = p.path.get_ident() {
                return g.contains_key(&i.to_string());
            }
            let Some(last) = p.path.segments.last() else { return false };
            if !["Box", "Arc", "Rc"].contains(&last.ident.to_string().as_str()) {
                return false;
            }
            let syn::PathArguments::AngleBracketed(a) = &last.arguments else { return false };
            matches!(a.args.first(), Some(syn::GenericArgument::Type(t)) if param_type(t, g))
        }
        _ => false,
    }
}

/// A type as tokens, without lifetimes: `& 'a str` and `& str` are one type here.
pub fn ty_norm(t: &str) -> String {
    let s = t.split_whitespace().filter(|w| !w.starts_with('\'')).collect::<Vec<_>>().join(" ");
    s.replace("< , ", "< ").replace(" , >", " >").replace(" < >", "")
}

/// For a function pointer type (`fn(Context, &str) -> R`, in an `Option`, a `Box` or behind
/// `&`): the types it takes, as `ty_norm` writes them, joined by ` , `. For a plain named
/// type, `=Name`: it may be an alias of one.
fn fn_ty_shape(t: &syn::Type) -> Option<String> {
    match t {
        syn::Type::BareFn(b) => Some(b.inputs.iter().map(|a| ty_norm(&a.ty.to_token_stream().to_string())).collect::<Vec<_>>().join(" , ")),
        syn::Type::Reference(r) => fn_ty_shape(&r.elem),
        syn::Type::Paren(p) => fn_ty_shape(&p.elem),
        syn::Type::Path(p) if p.qself.is_none() => {
            let last = p.path.segments.last()?;
            match &last.arguments {
                syn::PathArguments::None => last.ident.to_string().starts_with(|c: char| c.is_ascii_uppercase()).then(|| format!("={}", last.ident)),
                syn::PathArguments::AngleBracketed(a) if ["Option", "Box", "Arc", "Rc"].contains(&last.ident.to_string().as_str()) => {
                    a.args.iter().find_map(|x| match x {
                        syn::GenericArgument::Type(t) => fn_ty_shape(t),
                        _ => None,
                    })
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// A struct's name and the types of its fields, into its module.
fn add_struct(s: &syn::ItemStruct, m: &mut Module) {
    m.types.push(ty_item("struct", &s.ident, &s.vis));
    let mut g = Generics::new();
    generics_of(&s.generics, &mut g);
    for (i, fl) in s.fields.iter().enumerate() {
        let name = fl.ident.as_ref().map_or(i.to_string(), |n| n.to_string());
        if param_type(&fl.ty, &g) {
            m.param_fields.insert((s.ident.to_string(), name.clone()));
        }
        if let Some(f) = fn_ty_shape(&fl.ty) {
            m.fn_tys.insert((s.ident.to_string(), name.clone()), f);
        }
        if let Some(t) = dty(&fl.ty, &g) {
            m.fields.insert((s.ident.to_string(), name), t);
        }
        owned_names(&fl.ty, m.owns.entry(s.ident.to_string()).or_default());
    }
}

/// An enum's name and the types of its variants' fields, into its module: a named field
/// by its name (the first variant's, when two have one), a positional one as `Variant.0`.
fn add_enum(e: &syn::ItemEnum, m: &mut Module) {
    m.types.push(ty_item("enum", &e.ident, &e.vis));
    let mut g = Generics::new();
    generics_of(&e.generics, &mut g);
    for v in &e.variants {
        for (i, fl) in v.fields.iter().enumerate() {
            let name = fl.ident.as_ref().map_or(format!("{}.{i}", v.ident), |n| n.to_string());
            if let Some(f) = fn_ty_shape(&fl.ty) {
                m.fn_tys.entry((e.ident.to_string(), name.clone())).or_insert(f);
            }
            if let Some(t) = dty(&fl.ty, &g) {
                m.fields.entry((e.ident.to_string(), name)).or_insert(t);
            }
        }
    }
}

/// The names of the types a value of type `ty` holds by value: what is dropped with it.
fn owned_names(ty: &syn::Type, out: &mut BTreeSet<String>) {
    match ty {
        syn::Type::Path(tp) => {
            let Some(last) = tp.path.segments.last() else { return };
            let name = last.ident.to_string();
            if ["PhantomData", "Weak", "ManuallyDrop", "Ref", "RefMut", "MutexGuard", "Cow"].contains(&name.as_str()) {
                return;
            }
            out.insert(name);
            if let syn::PathArguments::AngleBracketed(ab) = &last.arguments {
                for a in &ab.args {
                    if let syn::GenericArgument::Type(t) = a {
                        owned_names(t, out);
                    }
                }
            }
        }
        syn::Type::Tuple(t) => t.elems.iter().for_each(|e| owned_names(e, out)),
        syn::Type::Paren(p) => owned_names(&p.elem, out),
        syn::Type::Group(g) => owned_names(&g.elem, out),
        syn::Type::Array(a) => owned_names(&a.elem, out),
        syn::Type::Slice(s) => owned_names(&s.elem, out),
        _ => {}
    }
}

/// Structs declared in a function's body (`struct ResetStderr<'a>(&'a mut Command);`): read as
/// the module's, so `cmd.0` has a type.
fn local_structs(b: &syn::Block, m: &mut Module) {
    struct V<'m>(&'m mut Module);
    impl<'ast> Visit<'ast> for V<'_> {
        fn visit_item_struct(&mut self, s: &'ast syn::ItemStruct) {
            if !self.0.types.iter().any(|t| t.name == s.ident.to_string()) {
                add_struct(s, self.0);
            }
        }
    }
    V(m).visit_block(b);
}

/// The items in an item-position macro call, when its body is items: the whole body
/// (`cfg_rt! { pub mod runtime; }`), or else each braced group in it that is
/// (`cfg_if! { if #[cfg(unix)] { mod unix; } else { mod other; } }`: both). Not for
/// `macro_rules!`, `lazy_static!` and `thread_local!`, nor a call under `#[cfg(test)]`.
fn macro_items(m: &syn::ItemMacro) -> Option<Vec<syn::Item>> {
    let name = m.mac.path.segments.last()?.ident.to_string();
    if m.ident.is_some() || ["macro_rules", "lazy_static", "thread_local"].contains(&name.as_str()) || is_cfg_test(&m.attrs) {
        return None;
    }
    let file = |t: proc_macro2::TokenStream| syn::parse2::<syn::File>(t).ok().map(|f| f.items).filter(|i| !i.is_empty());
    if let Some(items) = file(m.mac.tokens.clone()) {
        return Some(items);
    }
    let mut out = vec![];
    for t in m.mac.tokens.clone() {
        if let proc_macro2::TokenTree::Group(g) = t {
            if g.delimiter() == proc_macro2::Delimiter::Brace {
                out.extend(file(g.stream()).unwrap_or_default());
            }
        }
    }
    (!out.is_empty()).then_some(out)
}

/// The items a `macro_rules!` definition's arms write, once, with each `$var` as a name of
/// its own (`impl SearcherT for SlimSSSE3<$len>` -> `.. SlimSSSE3<__len>`) and each `$(..)*`
/// once: the code of impls a macro writes (a private trait's, say) is then read.
fn rules_items(m: &syn::ItemMacro) -> Option<Vec<syn::Item>> {
    if m.ident.is_none() || !m.mac.path.is_ident("macro_rules") || is_cfg_test(&m.attrs) {
        return None;
    }
    let groups: Vec<proc_macro2::Group> = m
        .mac
        .tokens
        .clone()
        .into_iter()
        .filter_map(|t| if let proc_macro2::TokenTree::Group(g) = t { Some(g) } else { None })
        .collect();
    let mut out = vec![];
    // (matcher) => { body }: every second group.
    for body in groups.iter().skip(1).step_by(2) {
        if let Ok(f) = syn::parse2::<syn::File>(unmeta(body.stream())) {
            out.extend(f.items.into_iter().filter(|i| matches!(i, syn::Item::Impl(_) | syn::Item::Fn(_) | syn::Item::Struct(_) | syn::Item::Enum(_))));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// A macro body with its metavariables made names (`$len` -> `__len`, `$crate` -> `crate`)
/// and each repetition written once.
fn unmeta(ts: proc_macro2::TokenStream) -> proc_macro2::TokenStream {
    use proc_macro2::{Delimiter, Group, Ident, TokenTree};
    let mut out: Vec<TokenTree> = vec![];
    let mut it = ts.into_iter().peekable();
    while let Some(t) = it.next() {
        match t {
            TokenTree::Punct(p) if p.as_char() == '$' => match it.peek().cloned() {
                Some(TokenTree::Ident(i)) => {
                    it.next();
                    let name = if i == "crate" { "crate".to_string() } else { format!("__{i}") };
                    out.push(TokenTree::Ident(Ident::new(&name, i.span())));
                }
                Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => {
                    it.next();
                    out.extend(unmeta(g.stream()));
                    // The separator, if any, and `*`, `+` or `?`.
                    let rep = |t: Option<&TokenTree>| matches!(t, Some(TokenTree::Punct(p)) if matches!(p.as_char(), '*' | '+' | '?'));
                    if !rep(it.peek()) && matches!(it.peek(), Some(TokenTree::Punct(_))) {
                        it.next();
                    }
                    if rep(it.peek()) {
                        it.next();
                    }
                }
                _ => out.push(TokenTree::Punct(p)),
            },
            TokenTree::Group(g) => {
                let mut n = Group::new(g.delimiter(), unmeta(g.stream()));
                n.set_span(g.span());
                out.push(TokenTree::Group(n));
            }
            t => out.push(t),
        }
    }
    out.into_iter().collect()
}

/// `items` with each item-position macro call whose body is items replaced by those items,
/// and after each `macro_rules!` definition the items its arms write (`rules_items`).
fn expand_macro_items(items: &[syn::Item], depth: usize) -> Vec<syn::Item> {
    let mut out = vec![];
    for i in items {
        match i {
            syn::Item::Macro(m) if depth < 4 && rules_items(m).is_some() => {
                out.push(i.clone());
                out.extend(expand_macro_items(&rules_items(m).unwrap_or_default(), depth + 1));
            }
            syn::Item::Macro(m) if depth < 4 => match macro_items(m) {
                Some(inner) => out.extend(expand_macro_items(&inner, depth + 1)),
                None => out.push(i.clone()),
            },
            _ => out.push(i.clone()),
        }
    }
    out
}
