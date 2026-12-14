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
    Via { callee: String, line: usize, hop: Hop },
    /// A call into another crate of the workspace whose summary has the effect:
    /// `chain` is its witness there.
    Extern { path: String, line: usize, chain: String },
    /// Rolled up into a module from one of its children.
    Child { node: String },
}

/// How a call edge was found. Effects reached only through `OneOf` (where not every
/// target has them) or `Drop` edges are unproven either way: see `Func::unsure`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hop {
    /// A call with one target.
    Call,
    /// A call that can run any of `n` functions (a trait method, a generic).
    OneOf(usize),
    /// A method call on a value of unknown type, linked to the `n` methods of this crate
    /// with that name. The call may be to none of them (a method of a type from elsewhere),
    /// so effects through it are never certain.
    Name(usize),
    /// A `Drop` impl of a value this function gets from a call and may drop.
    Drop,
    /// A call of a function value fnreach could not trace (`exec(gctx, args)` on what a
    /// `match` took out of an enum): linked to the `n` functions of this crate kept as values
    /// (`Value` edges) of its type: the type of the field it comes from, when that is a
    /// declared `fn(..)`; else, when all of them that take as many arguments have one
    /// signature, those. Possible targets, as `OneOf`.
    Ptr(usize),
    /// A function of this crate taken as a value and kept (`"new" => new::exec`, returned,
    /// put in a field): nothing runs here; it runs where that value is called, which links
    /// it as a `Ptr` target. For `callers` and `path` only: no effects go through it.
    Value,
    /// A call of a method of a trait from another crate (`Hash::hash`, `Write::write_all`) on
    /// a value whose type is not pinned down: linked to the `n` implementations of that trait
    /// in this crate. The value may be of a type from elsewhere, so never certain.
    Impl(usize),
}

/// A call fnreach cannot follow: the reason an effect it does not find is "unknown", not "no".
#[derive(Debug, Clone)]
pub struct Hole {
    pub line: usize,
    /// What the call is, for the reader: "`.load()` on a value whose type is not known".
    pub what: String,
    /// The name of the function or method called, when known: the call can only do what some
    /// function of that name can. None: anything.
    pub name: Option<String>,
    /// The effects it could have (derived).
    pub fx: BTreeSet<String>,
    /// The functions of this crate through a parameter of which the value the call is on
    /// comes in (`Shell::from_write(out)` for a write to the `Box<dyn Write>` it keeps): the
    /// call can do something only once the program calls one of them. Empty: no such
    /// condition, or one of them is called.
    pub via: Vec<String>,
}

pub type EffectMap = BTreeMap<String, Reason>;

/// A call into another crate with an effect: (effect, path called, line, possible only, the
/// chain inside that crate, if its summary has one).
pub type ExtSite = (String, String, usize, bool, String);

/// What a parameter must be for code to run: a `bool` value, or one of (none of) these enum
/// variants, each as `Enum::Variant` (`Action::Login` for `Action::Login(..)`), or the
/// variant's name alone where that is all that is written.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Want {
    Is(bool),
    In(Vec<String>),
    NotIn(Vec<String>),
}

/// An argument written out at a call: `true`, `false`, or an enum variant (`Action::Get(op)`,
/// `None`), named as in `Want`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArgLit {
    Bool(bool),
    Variant(String),
}

impl Want {
    /// Can code under this run when the parameter is `lit`? A variant is told apart only from
    /// others of the same enum, by the enum's name as written on both sides (`Action::Get`
    /// against `Action::Login`), or among `Some`, `None`, `Ok` and `Err`. A name alone could be
    /// another type's: a wrapper that derefs to the enum matched, an `as_ref()` to another one.
    pub fn admits(&self, lit: &ArgLit) -> bool {
        let std = |v: &str| ["Some", "None", "Ok", "Err"].contains(&v);
        let same_enum = |vs: &[String], v: &str| match v.rsplit_once("::") {
            Some((e, _)) => vs.iter().any(|w| w.rsplit_once("::").is_some_and(|(f, _)| f == e)),
            None => std(v) && vs.iter().all(|w| std(w)),
        };
        match (self, lit) {
            (Want::Is(a), ArgLit::Bool(b)) => a == b,
            (Want::In(vs), ArgLit::Variant(v)) => !same_enum(vs, v) || vs.contains(v),
            (Want::NotIn(vs), ArgLit::Variant(v)) => !(vs.contains(v) && (v.contains("::") || std(v))),
            _ => true,
        }
    }
}

/// Values of parameters under which code runs: all of them hold.
pub type Guard = Vec<(String, Want)>;

/// What the arguments of a call say: the ones written out as a literal, the ones that are a
/// parameter of the calling function passed on as it is (`f(&action)`), each by position, and
/// whether it is a path call `T::f(x, ..)`, where a receiver would be the first argument.
#[derive(Debug, Clone, Default)]
pub struct CallArgs {
    pub lits: Vec<(usize, ArgLit)>,
    pub fwd: Vec<(usize, String)>,
    /// The ones that are a parameter passed on, which the body may have changed through
    /// `&mut` but not replaced: the same writer (`render(w)` with `w: &mut W`).
    pub given: Vec<(usize, String)>,
    /// What syntax says of the type of each other argument, by position: for a callee that
    /// reads or writes that parameter (`Func::io_params`).
    pub tys: Vec<(usize, RTy)>,
    pub path_call: bool,
}

#[derive(Debug, Clone)]
pub struct TypeItem {
    pub kind: String,
    pub name: String,
    pub is_pub: bool,
}

/// A type as written (in a signature, a `let`, a field), for telling method receivers apart
/// without an index. `args` are the generic type arguments (None: one that says nothing,
/// such as an unbounded type parameter).
#[derive(Debug, Clone, PartialEq)]
pub enum DTy {
    Path { segs: Segs, args: Vec<Option<DTy>> },
    /// `dyn Trait`, `impl Trait`, or a type parameter bounded by `Trait`: the trait's path, and
    /// its `Item = T` (iterators).
    Dyn { segs: Segs, item: Option<Box<DTy>> },
}

/// What syntax says about the type of a method call's receiver, to be worked out with the
/// crate's names (see `analyze`).
#[derive(Debug, Clone, PartialEq)]
pub enum RTy {
    Decl(DTy),
    SelfTy,
    Field(Box<RTy>, String),
    /// What calling the function at this path returns.
    Ret(Segs),
    /// What calling this method on a receiver returns.
    MRet(Box<RTy>, String),
    /// `x?`, `x.unwrap()`, `x.expect(..)`: the `T` of an `Option<T>` or `Result<T, E>`.
    Unwrap(Box<RTy>),
    /// An element of: `for x in v`, the `x` of `v.iter().map(|x| ..)` or `opt.map(|x| ..)`.
    Elem(Box<RTy>),
    /// Part `i` of a tuple: `for (k, v) in &map` (a map's elements are `(key, value)`).
    Part(Box<RTy>, usize),
    /// A std collection of these: `let mut v = Vec::new(); .. v.push(x)` is a `Vec` of `x`s.
    Wrap(String, Box<RTy>),
}

/// Where a closure goes when it is written as an argument or a value (through `Box::new`,
/// `Arc::new`, `Some(..)`): what may keep it and call it later.
#[derive(Debug, Clone, PartialEq)]
pub enum Sink {
    /// An argument of the call whose name is at (line, column); for a method call, what
    /// syntax says about its receiver.
    Call { at: (usize, usize), recv: Option<RTy> },
    /// A field value in a struct literal of this path.
    Struct(Segs),
    /// Assigned to this place (`self.on_done = Box::new(|..| ..)`).
    Assign(RTy),
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct Module {
    pub path: String,
    /// Declared field types of the structs defined here: (struct, field or tuple index) -> type.
    pub fields: BTreeMap<(String, String), DTy>,
    /// Fields whose type is one of the struct's own type parameters (`writer: W`, through
    /// `&mut` or `Box`): what the user of the struct puts there.
    pub param_fields: BTreeSet<(String, String)>,
    /// Struct -> the names of the types its fields hold by value (and so drop with it): not
    /// what a field only refers to.
    pub owns: BTreeMap<String, BTreeSet<String>>,
    /// `impl Deref for T { type Target = U; }` here: T -> U.
    pub derefs: BTreeMap<String, DTy>,
    /// `type T<A, B> = U;` here: T -> its type parameters and U (with the parameters as
    /// one-segment paths).
    pub aliases: BTreeMap<String, (Vec<String>, DTy)>,
    /// Fields declared as a function pointer (`exec: fn(&mut Ctx, &Args) -> R`, maybe in an
    /// `Option`), and the variants' (`Binary.0`): (struct or enum, field) -> the types it takes
    /// (`parse::fn_ty_shape`), or `=Name` for a type that may be an alias of one.
    pub fn_tys: BTreeMap<(String, String), String>,
    /// `type Exec = fn(..) -> R;` here: the name -> the types it takes.
    pub fn_aliases: BTreeMap<String, String>,
    /// The other paths a name is imported as, each under its `cfg` (`#[cfg(unix)] use unix as
    /// sys; #[cfg(windows)] use windows as sys;`): `uses` has the last one written.
    pub uses_alt: BTreeMap<String, Vec<Segs>>,
    /// The `#[cfg(..)]`s on the module, as written: "" for none.
    pub cfg: String,
    /// The traits declared here -> the names of their methods, with or without a body.
    pub trait_fns: BTreeMap<String, BTreeSet<String>>,
    /// Those of them that are not `pub`: only this crate can implement them.
    pub trait_private: BTreeSet<String>,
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
    /// Effects every witness of which is uncertain (see `Hop`).
    pub unsure: BTreeSet<String>,
    /// Effects not found but not ruled out (see `Func::unknown`).
    pub unknown: EffectMap,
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
    /// Set when the impl's self type is one of its type parameters (`impl<P: Visitor> Visitor
    /// for &mut P`): the name of that parameter's first trait bound ("" if it has none).
    pub self_param: Option<String>,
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
    /// Last line of the body.
    pub end_line: usize,
    /// 0-based column of the function's name, for matching a SCIP index.
    pub col: usize,
    /// (path, line, 0-based column of the last segment)
    pub refs: Vec<(Segs, usize, usize)>,
    /// The last segment of each struct literal's path (`LookBehind { .. }`): types it makes.
    pub structs: BTreeSet<String>,
    /// (method name, line, 0-based column of the name, receiver is `self`)
    pub method_calls: Vec<(String, usize, usize, bool)>,
    /// Method call (line, column of the name) -> the field or variable its receiver comes from
    /// (`self.path_source.borrow_mut().download()` -> `path_source`), with its position.
    pub recv_heads: BTreeMap<(usize, usize), (String, usize, usize)>,
    /// The method calls whose receiver is that field or variable itself (`x.m()`,
    /// `self.a.b.m()`, `(*x).m()`), not a value computed from it (`x.get().m()`).
    pub recv_direct: BTreeSet<(usize, usize)>,
    /// Method calls that the syntax makes without writing them: a `for` loop's `into_iter`
    /// (at `for`) and `next` (at `in`).
    pub implicit: BTreeSet<(usize, usize)>,
    /// Method call (line, column of the name) -> the method call its receiver is the result
    /// of (`self.stderr()` in `self.stderr().write_all(..)`): name, line, column.
    pub recv_call: BTreeMap<(usize, usize), (String, usize, usize)>,
    /// Calls whose error returns from the function (`validate(..)?`, `f(..).map_err(..)?`):
    /// the name called and its line. What runs after one has passed it.
    pub tried: Vec<(String, usize)>,
    /// The first argument of each call with one, as written: the name called, its line, the
    /// text (`"OUT_DIR"`, `key`, `&format!("{var}_{target}")`).
    pub args: Vec<(String, usize, String)>,
    /// The variables and fields this function returns (its tail, the tails of its branches,
    /// its `return`s): name, line, column; `.name` for what a method call returns, `?` for a
    /// value that is neither.
    pub rets: Vec<(String, usize, usize)>,
    /// Method call (line, column of the name) -> what syntax says about its receiver's type,
    /// for linking it without an index.
    pub recv_rtys: BTreeMap<(usize, usize), RTy>,
    /// What syntax says of each value in `rets` (line, column -> type), for what a function
    /// returns behind `dyn`.
    pub ret_rtys: BTreeMap<(usize, usize), RTy>,
    /// Each `write!`/`writeln!`: its line, the parameter written to if it is one passed in as
    /// it is, and what syntax says of the writer's type.
    pub macro_writes: Vec<(usize, Option<String>, Option<RTy>)>,
    /// The parameters it reads or writes through std `Read`/`Write`, itself or through the
    /// functions it hands them to: position among the arguments, and whether it writes
    /// (derived). The effect is the caller's, by what it passes.
    pub io_params: Vec<(usize, bool)>,
    /// The declared return type.
    pub ret: Option<DTy>,
    pub direct: Vec<(String, String, usize)>,
    pub errors: BTreeSet<String>,
    /// Type names in the return type (`Self` resolved), for finding `Drop` edges.
    pub ret_types: Vec<String>,
    /// Parameters with a name: position among the arguments (the receiver not counted), name.
    pub params: Vec<(usize, String)>,
    /// Calls and paths (by line and column, as in `refs`/`method_calls`) that are only reached
    /// when parameters have given values: `if create { .. }` gives `[("create", Is(true))]`,
    /// an arm `Action::Login(..)` of `match action` gives `[("action", In(["Login"]))]`.
    pub guards: BTreeMap<(usize, usize), Guard>,
    /// Calls and paths (by line and column) inside a branch, an arm or a loop: the innermost
    /// condition they run under, as written (`if !opt.no_deps`, `match kind: Kind::Lib`).
    pub conds: BTreeMap<(usize, usize), String>,
    /// Calls (by line and column of the name) whose arguments say something: see `CallArgs`.
    pub const_args: BTreeMap<(usize, usize), CallArgs>,
    /// Calls of a value rather than a named function (`(self.work)(state)`, `f(x)` for a
    /// variable `f`): what syntax says about the value's type, line, column.
    pub fn_calls: Vec<(RTy, usize, usize)>,
    /// Functions named as a field's value in a struct literal (`VTable { drop: object_drop::<E> }`):
    /// (the struct's path, the function's path).
    pub struct_fns: Vec<(Segs, Segs)>,
    /// Calls of a local value that is neither a parameter nor a closure written here
    /// (`Some(write) => write(data)`): its name and the line.
    pub value_calls: Vec<(String, usize)>,
    /// Paths (line, column of the last segment, as in `refs`) that name something as a value
    /// kept here (returned, in a `match` arm, put in a field or a variant), not called and
    /// not passed to a call.
    pub value_refs: BTreeSet<(usize, usize)>,
    /// Calls of a value rather than of a named function (`exec(gctx, args)`, `(self.f)(x)`):
    /// the line of the called expression and how many arguments it passes.
    pub ptr_calls: Vec<(usize, usize)>,
    /// Where the function returns an error, panics or warns the user, in source order: (line,
    /// what: `bail!`, `Err(..)`, `ensure!`, `panic!`, `.warn(..)`, `.context(..)` .., the
    /// conditions it is under as in `conds`, the message: its first string literal, or the
    /// expression as written).
    pub exits: Vec<(usize, String, String, String)>,
    /// Calls of a function value taken out of a field by a pattern or a copy
    /// (`if let Some(Filter(f)) = &self.filter { f(x) }`): the struct (`Self`, or `*` when
    /// not known), the field, the line.
    pub field_calls: Vec<(String, String, usize)>,
    /// What this body puts in fields: the struct (its name in a literal, `Self` for
    /// `self.f = ..`, else `*`), the field, and 0 nothing (`None`, `Vec::new()`), 1 a
    /// parameter of the function (wrapped or not), 2 a copy of a field of that name, 3 a
    /// closure written there or a function named there, 4 anything else (what a call
    /// returned, a local, another field).
    pub field_stores: Vec<(String, String, u8)>,
    /// A parameter put as it is in a struct's field: (the struct as written, `Self` too; the
    /// field or tuple index; the parameter). `Self { writer }`, `Wrapper(w)`.
    pub param_stores: Vec<(String, String, String)>,
    /// Calls of a function value kept in a field that only parameters are put in: the code
    /// of the crate's user. (line, the field, the functions that take it.)
    pub given_calls: Vec<(usize, String, Vec<String>)>,
    /// Method call (line, column of the name) -> how many arguments it passes.
    pub argc: BTreeMap<(usize, usize), usize>,
    /// How many parameters it takes, the receiver aside. None: a closure.
    pub n_params: Option<usize>,
    /// The `#[cfg(..)]`s on the function and its `impl`, as written: "" for none.
    pub cfg: String,
    /// Closures written directly in this body: (id, line, column). Each is a function of its
    /// own (see `owner`); this body is linked to it, since it runs it or hands it on.
    pub closures: Vec<(String, usize, usize)>,
    /// For a closure: the named function it is written in. Closures are not listed in their
    /// module.
    pub owner: Option<String>,
    /// For a closure: where it goes.
    pub sink: Option<Sink>,
    /// The initializer of a `static` (a `LazyLock`, a `thread_local!`): it runs when the
    /// static is first used.
    pub is_static: bool,
    /// Calls in this body that fnreach cannot follow.
    pub holes: Vec<Hole>,
    // derived
    pub callees: BTreeMap<String, usize>,
    /// Every call edge: (target, line of the call site, how it was found). Includes `Drop`
    /// edges; a call with several possible targets gives one edge per target.
    pub calls: Vec<(String, usize, Hop)>,
    /// The same by call site: its possible targets, its line, the parameter values it runs
    /// under, and what its arguments say.
    pub call_sites: Vec<(Vec<String>, usize, Guard, Option<CallArgs>)>,
    pub effects: EffectMap,
    /// Effects every witness of which is uncertain (see `Hop`).
    pub unsure: BTreeSet<String>,
    /// From a SCIP index: call line -> (method, receiver's root, its declared type), for
    /// telling which of several targets a call can run.
    pub recv_types: BTreeMap<usize, Vec<(String, String, String)>>,
    /// Every call into another crate that has an effect. `effects` keeps one witness per
    /// effect; this keeps them all.
    pub ext_sites: Vec<ExtSite>,
    /// Every call into another crate, with or without an effect: path, line (for `callers`).
    pub ext_calls: Vec<(String, usize)>,
    /// Effects that no call chain was found for, but that a call fnreach cannot follow (a
    /// `Hole`, here or in something this calls) could have: the reason leads to that call.
    /// Never holds an effect of `effects`. An effect in neither is ruled out.
    pub unknown: EffectMap,
}

pub struct Crate {
    /// Paths are shown and matched against a SCIP index relative to this: the crate's
    /// directory, or for a path dependency, the directory of the crate that depends on it.
    pub root: PathBuf,
    pub modules: BTreeMap<String, Module>,
    pub fns: BTreeMap<String, Func>,
    /// Things skipped while loading (missing files, parse errors).
    pub warnings: Vec<String>,
    /// Files fnreach did not read because a module is declared once per platform
    /// (`#[cfg(unix)] #[path = "unix.rs"] mod imp;` and the same for windows) and it reads
    /// the first: (module, the file not read).
    pub unread: Vec<(String, String)>,
    /// Lines of `#[cfg(test)]`/`#[test]` code per file (skipped by the analysis).
    pub test_lines: BTreeMap<PathBuf, usize>,
    /// Functions of other crates that this crate calls and that a dependency's holes wait on
    /// (see `Hole::via`): calling them makes those holes count.
    pub activated: BTreeSet<String>,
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

    pub fn unknown_of(&self, id: &str) -> Option<&EffectMap> {
        self.modules.get(id).map(|m| &m.unknown).or_else(|| self.fns.get(id).map(|f| &f.unknown))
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
