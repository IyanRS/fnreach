# How fnreach works

| Piece | Where | Notes |
|---|---|---|
| Module tree, items, uses | `parse.rs` | `syn`; follows `mod x;` to files; skips `#[cfg(test)]`, and in dependencies code behind disabled features |
| Direct effects | `parse.rs`, `analyze.rs` | `println!`, `panic!`/`.unwrap()`, `unsafe`, and path rules for std and common crates (`std::fs::*`, `std::net`, `std::process`, ...) |
| Call graph and effect fixpoint | `analyze.rs` | Paths resolve through `use`, `self`/`super`/`Self` and globs; method calls by the receiver's written type, by name, or exactly with a SCIP index |
| Exact resolution | `scip.rs` | rust-analyzer's index: calls, trait implementations, declared types of receivers |
| Dependencies | `deps.rs` | Workspace path crates are analysed with the same index; registry crates are summarized from source and cached |
| Possible effects | `analyze.rs`, `render.rs` | An effect is `?` when every chain to it goes through a call with several possible targets, a method linked by name only, or a `Drop` |
| Unknown effects | `analyze.rs`, `render.rs` | Calls fnreach cannot follow, and what each could do; an effect they leave open is neither yes nor no |
| Graph queries | `query.rs` | `callers` and `path` over the same call edges |
| Output for agents | `render.rs` | Effects with a short chain (first call, where it happens), `--effect` for the whole chain with every call site and condition, and every other call that leads to the effect |

## Method calls without an index

The parser records what each method call's receiver is, as far as syntax tells: a parameter or
`let` with a written type, `self`, a field of a struct (through `Deref` impls), what a function
or method returns (`Type::new(..)`, `x.config()?`), an element of a collection or iterator
(`for d in &deps`, `v.iter().map(|d| ..)`, `map.values()`, `sort_by(|a, b| ..)`, and a map's
`(key, value)` pairs in `for (k, v) in &map`), and the `T` of `Option<T>`/`Result<T, E>` after
`?`, `unwrap` or `expect` and in `if let Some(x)`, `while let`, `let Ok(x) = .. else` and
`match` arms. Type aliases are expanded, the crate's own and its dependencies' (their summaries
carry them: `cargo_util_schemas::manifest::TomlLints` is a map of maps of `TomlLint`). The
analysis resolves those names and picks the targets:

- a crate type: its method (or the method of what it derefs to);
- a trait object or a bounded type parameter: the trait's implementations in the crate;
- a type from outside the crate (`std`, a dependency): no crate method, except trait impls the
  crate writes for outside types; the dependency's summary or a rule gives the effects;
- anything else (a closure parameter of an unknown iterator, a generic return): every crate
  method of that name, as before.

Std builders keep their type through a chain (`OpenOptions::new().read(true)`, `Command`,
`DirBuilder`), so a file opened with `OpenOptions` is `fs.write` only where a write mode
(`write`, `append`, `create`, `create_new`, `truncate`) is set on it, and `fs.read` otherwise.

On cargo's main crate, against rust-analyzer's index as truth (`FNREACH_EVAL_RESOLUTION=1` with
`--scip`; `FNREACH_NO_RECV_TYPES=1` turns typing off):

| Calls to crate methods (7229) | Same targets as the index | Not linked though the index links them | Extra targets |
|---|---|---|---|
| By name | 4019 | 392 | 10284 |
| By receiver type | 6098 | 106 | 4206 |

Calls to methods outside the crate (16241) wrongly linked to a crate method fall from 974 to
592. Of the calls the index links, three that name matching found are now missed, all through
an `impl Source for &mut T`. Most extra targets that remain are calls on a variable whose type
nothing writes down (`let pkg = ws.current()?` where `current` is a trait method, a match arm's
binding).

A method of a value that comes from a dependency but whose type is not known (what a method of
`gix::Repository` returns) gets the effects of that dependency's methods of the same name, as
possible effects. Methods of std's pure traits (`to_string`, `clone`, `eq`, ...) are not looked
up by the receiver's path.

On the 71 cargo question items (`experiments/benchmark/tasks/q*-cargo-*`: "can this function
use the network / run a process / write files?"), without an index, fnreach's answer is wrong or
uncertain for 43 items by name (35 of them uncertain) and for 25 with receiver types (21
uncertain); with the index, for 10 (8 uncertain).

## Closures

A closure is a function of its own, named after the function it is written in and its line
(`build_work::{closure@542}`). That function is linked to it, so it keeps the closure's effects,
since it runs the closure or hands it on. Closures are not listed as their module's functions,
but they show up in call chains.

A closure can also be kept in a struct and called later. Cargo's `Work` keeps a
`Box<dyn FnOnce(..)>`, and `Work::call` runs it with `(self.inner)(tx)`. A call like that
reaches every closure that may be in the struct. A closure counts as possibly in the struct if
it is passed to one of the struct's functions or to a function that returns the struct
(`Work::new(move |state| ..)`), written in a literal of the struct, assigned to one of its
fields, or pushed or inserted into one. Which field it lands in is not followed, so these effects
are possible ones (`process?`). On cargo, `Job::run` used to have no effects; it now has
`process?`, `fs.write?`, `fs.read?` and four more, through 29 closures. 7 functions gain effects
and none lose one.

In a chain, the step from a function to a closure it makes says where the closure goes when
that is not a call that runs it at once (`map`, `unwrap_or_else`, ..): `(a closure stored here:
it runs when it is called later, not here)`, `(a closure stored in a `Work` value ..)`, or
`(a closure passed to `Work::new`: it runs when and if `Work::new` calls it)`. The function still
keeps the closure's effects; under `--effect` such a call is listed as `maybe`.

## Function pointers

A function of the crate named without being called (`"new" => new::exec`, `Cmd::Builtin(rm)`,
a field value, a return value) is *taken as a value*. Nothing runs there: `callers` says
`takes new::exec as a value`, `path` says `taken as a value at`, and no effects go through
that step. The exception is an `extern "C" fn`: it is a callback for C code, whose calls are not
seen, so its effects stay possible ones where it is handed over.

A call of a value that fnreach cannot trace to a closure (`exec(gctx, args)` on what
`match self { Self::Builtin(exec) => .. }` took out of an enum) links to the functions taken as
values that it can run:

- when the value comes from a field or variant declared as a function pointer
  (`Builtin(Exec)` with `type Exec = fn(&mut GlobalContext, &ArgMatches) -> CliResult`), the
  functions taken as values whose parameters have those types;
- otherwise, when all the functions taken as values with as many parameters have one
  signature, those. Callbacks of several types with the same arity (a table of C callbacks)
  link nothing.

A local or field declared as a closure (`f: &dyn Fn()`, `F: FnMut`, `Arc<F>`) is left to what
the caller passes, as described under "Closures". The calls linked this way are marked
`[a call of a function value: one of the 39 functions of this crate kept as values with its
type]`, and their effects are possible ones. On cargo, `path main cargo_new::mk` goes through
`Exec::exec` and `cli.rs:494` into `init::exec`; it used to go through `builtin_exec` naming
it. On just, the 17 calls in `evaluate_builtin_function` reach the built-in functions.

## Statics and trait impls

A `static` (also in `lazy_static!` and `thread_local!`) is a function of its own: its
initializer. A use of the static is a call of it, so `LazyLock::new(|| ..)` and friends are
linked where the static is used. Cargo's `list_files` reaches gix-path's `GIT_CONFIG_PATHS`,
whose initializer runs `git`. fnreach used to answer "no `process`"; now it answers `process?`.

rust-analyzer does not link a call of a trait method from another crate (`hasher.write`,
`f.write_all(..)`, `x.hash(state)`) to the crate's own impls of that trait. fnreach does: to the
impls of the receiver's declared type when it is known, and otherwise to all of them as possible
targets. `write_all` on cargo's `FileLock` now reaches `FileLock::write`, and
`Fingerprint::hash` has callers. A function named as a field's value in a struct literal
(`VTable { drop: object_drop::<E> }`) is what a call through that field may run, as closures
stored in a struct are.

A trait method on a value whose type is not known, such as `.next()` or a `for` loop over a
variable, may run any of the crate's impls. These links are kept, since a "no" depends on
them, but `show` lists them apart (`may call:`), and `callers` sums them up in one line when
there are more than 5 (`--full` lists them). When the value comes from a std collection
(`for x in v.iter()`, through `map`, `filter` and the like), fnreach links nothing. When it comes
from one of the crate's functions (`ws.members()`), fnreach links only the impls of the types
that function names.

Code of another crate can call the crate back. `ConfigReader::get` in cargo-util-config builds a
`Deserializer` and calls `T::deserialize(de)`. serde then runs that type's `Deserializer` methods,
and one of them warns through the shell. Two kinds of call are linked as possible ones:
- A call through a type parameter, `T::m(..)` with `T: Trait`, goes to the crate's impls of
  that trait.
- When a function builds a value of one of its own types (a struct literal) and also calls into
  a dependency, the dependency may run that type's impls of non-std traits from other crates.
  The `Deserializer` methods are an example; std's `Display` is not one.

A writer a function returns behind `dyn` is the values it returns. cargo's
`ShellOut::stderr()` returns `&mut dyn Write`: the field `stderr` of one variant, a boxed writer
in another. fnreach records the type of each returned variable and field, also those bound
by enum patterns (`ShellOut::Write(w)`). So `self.stderr().write_all(..)` writes to stderr in
one branch, which makes `stderr` possible, and to an unknown writer in the other. A wrapper
(`AutoStream<Stderr>`, `BufWriter<File>`) writes to what it wraps. Before this, `Shell::warn` had
no `stderr` at all. Now 482 of cargo's functions have `stderr?`.

A reader or writer handed in as a parameter (`w: &mut dyn Write`, `w: &mut W` with
`W: Write`, `impl Read`) is the caller's. fnreach notes which parameters a function reads or
writes, itself (`w.write_all(..)`, `write!(w, ..)`) or by handing them on to a function that
does. At a call, the effect goes to the caller and depends on what it passes:
`render(&mut io::stderr())` writes to stderr, `render(&mut file)` writes a file, and
`render(&mut vec)` does nothing. A dependency's summary keeps these parameters, so a call into
it gets the same treatment. Inside the function the parameter is not a hole.

A writer kept in a struct counts too. serde_json's `to_writer(writer, ..)` hands the writer to
`Serializer::new`, which stores it in the field `writer`, and `Serializer`'s methods hand
`&mut self.writer` to `Formatter` methods that write it. A struct's methods "write a field"
when they call `Write` methods on it, `write!` to it, or hand it to a function that writes
that parameter. The field must be typed by one of the struct's type parameters
(`writer: W`) or by std `Read`/`Write` behind `dyn`. A function that stores a parameter in
such a field (`Self { writer }`, `Wrapper(w)`, `self.w = w`) writes that parameter. So
`to_writer(file, ..)` writes a file. The writer is charged when it is stored, not when the
methods run.

Impls a `macro_rules!` writes are read once from the macro's body, with each `$var` as a name
of its own (`fn $feature()` shows as `__feature`). aho-corasick's `SearcherT` impls come from a
macro. Without them every regex search had `thread`, `fs.read` and `fs.write` unknown.

Before this, `ConfigReader::get` had no effects and no unknowns, which was a wrong "no". Now
cargo's `GlobalContext::get` reaches it through the path dependency. On cargo the change adds 15
possible effects over 3194 functions. On just it adds 13 over 791: blake3 hashes files on rayon's
thread pool.

## Arguments written out at the call

A call made only for some values of a parameter is not counted for a caller that passes
another value. Three things are read from syntax:

- **What the callee tests.** `if create { .. }` on a `bool` parameter;
  `match action { Action::Login(..) => .., Action::Logout => .. }`, `if let Some(dir) = dir`,
  `let Some(x) = opt else { return }` and `opt.is_some()` on any parameter. Each call inside is
  recorded as made only for those values. A `_` arm is "none of the variants the arms above
  take whole".
- **What the caller writes.** `open(path, false)`, `perform(Action::Get(op))`, `run(None)`: a
  literal `bool`, or an enum variant written out, compared by the variant's name.
- **What is passed on.** `fn act(action: Action) { perform(&action) }` hands its parameter to
  `perform` as it is, so `act(Action::Get)` is `perform(&Action::Get)`.

In cargo, `cargo publish` asks for a token with `credential_action(.., Action::Get(..))`,
`credential_action` passes `&action` to `perform`, and `perform` writes the credentials file
only in its `Login` and `Logout` arms. So `publish` is not a caller of `save_credentials`:
`callers` lists 13 functions there instead of 232, says how many it left out and names one of
them with the value it passes.

This is used in three places: an effect does not go up through such a call (followed three
calls deep), `callers` leaves the caller out (to any depth), and `path` does not take the call
and says where the chain stops.

What keeps it from ruling out too much:

- A parameter counts only while its name still means what the caller passed: not after
  `let action = ..`, not inside `if let Some(action) = action`, never when it is `mut` or
  `&mut`.
- Only a variant written out at the call counts. A value that is computed, read from a field
  or returned by a call says nothing, and the call is kept.
- A pattern with something under the variant (`Some(0)`, an arm with an `if`) is that variant
  for its own arm, and does not take the whole variant away from a later `_`.
- A name the crate imports under another name (`use Action::Login as DoLogin`) is not compared.
- Constants (`MAX`) are not variants: a pattern compares them by value.

## Yes, no and unknown

`show FN --effect E` gives one of four answers:

- **yes**: a call chain in which every call names its exact target, ending at a call a rule
  names. The site of each call is given; the conditions on the way are shown, not proven.
  The chain shown is the best one: certain before possible, then the fewest conditions on the
  way (in dependencies too), then the shortest. A closure that runs only if the function it is
  passed to calls it does not make a chain certain. After the chain, the answer lists each
  distinct place the effect happens (the std or library call), certain ones first, with the
  shortest way there: a chain under an unusual flag does not hide the common one.
- **possible** (`E?`): a chain exists, but it goes through a call that can run one of several
  functions, a method linked by name only, or a `Drop`.
- **unknown**: no chain fnreach can follow does `E`, but it reaches calls it cannot follow
  (*holes*) that could. Each one is listed with its site.
- **no**: no chain does `E`, and no reachable hole could. For a function that takes a closure
  or function argument, the answer says that what the argument does belongs to each caller.

A hole is one of:

- a method call whose receiver's type is not known (without an index, in dependencies);
- a call into a crate with no summary (not std, not a binding crate such as `*-sys`, `libc` or
  `windows*`);
- a call of a function value kept in a field when fnreach found nothing that puts one there,
  and no function of its type taken as a value (see "Function pointers");
- `Read`/`Write` methods on a reader or writer whose type is not known (it could be a file,
  a socket or a standard stream).

What a hole could do is narrowed when that can be proven. A method call by name does at most
what methods of that name in the crate or its dependencies are shown to do (not what they might
do through holes of their own: else one unresolved `.get()` would make every `.get()` a hole for
everything). A reader or writer can only read or write files, sockets or the standard streams.
With an index, fnreach looks for what a writer is: the declared type of the value, or what the
method it comes from returns (cargo's `Shell::err()` returns `self.output.stderr()`). A
`Box<dyn Write>` that a function takes as a parameter (`Shell::from_write`) is a hole only where
that function is called. A hole with nothing to narrow it could do anything.

A `for` loop calls `IntoIterator::into_iter` and `Iterator::next` of what it walks: these are
linked like method calls. A std collection is pure; a value of unknown type is linked by name
to the crate's own iterators (a possible effect), not made a hole.

`show` and `path` also take a dependency's function (`show walkdir::IntoIter::next --effect
fs.read`, `path package gix::discover`). `show` gives what its summary says; `path` finds the
shortest chain to a call of it that has an effect, and the chain inside the dependency. When it
finds none, it says the chain is not recorded: inside a dependency fnreach keeps only the chains to
where effects happen, so that is not a proof that there is none.

A dependency's summary keeps up to 8 distinct places per effect (the std or library calls, with
their sites), so the list of distinct places reaches inside dependencies: for `cargo package`,
gix-path's `git` calls, not only the one chain fnreach picked. `process` means starting, ending or
waiting on a process: reading this process's id, or building the `Stdio` a `Command` takes, is
not `process`. A dependency's summary carries its unknown effects
(`?net` with the chain to the hole), so they cross crates.

`show FN` lists them on an `unknown:` line.

A "no" is a proof under these assumptions, which the answer states:

- std, FFI and `*-sys` functions do only what the effect rules say (libgit2, curl, libc and
  the Windows API have rules; an FFI function with none does nothing);
- macros and derives do nothing beyond the arguments fnreach parses;
- calls that std or a library makes back into the crate's trait impls are not followed. These
  are `Display` in `format!`, `Ord` in a sort, and a library's generic code calling its caller's
  impls;
- a call fnreach cannot resolve to one function does at most what the methods of that name are
  shown to do;
- a `for` loop over a value of unknown type walks a std collection or one of the crate's
  iterators.

On cargo's 3,039 functions, with the index:

| Effect | yes | possible | unknown | no |
|---|---|---|---|---|
| process | 155 | 134 | 196 | 2,554 |
| net | 130 | 64 | 321 | 2,524 |
| fs.write | 342 | 92 | 199 | 2,406 |
| fs.read | 710 | 57 | 193 | 2,079 |
| env | 704 | 75 | 77 | 2,183 |

A chain through a closure handed to a function that may call it later, or never (a callback
kept in a struct), is only possible: about 70 answers moved from yes to possible when the
yes answers started following that rule, as the chains shown already did. A closure passed to
`spawn` runs on a new thread, so it is a certain step. Building a reqwest or hyper header, URL,
method or status code is not `net`.

Before, every function in the `unknown` column was answered "no". Most unknown answers now come
from dependencies, which have no index: their method calls on values of unknown type, and
closures they keep in fields. `FNREACH_DEBUG_HOLES=1` prints these counts, with the holes that
most answers end at.

## Limits

- Calls through closures stored and called later are followed only within the crate and
  as described above: a closure forwarded through another function's parameter before it is
  stored, or a closure a library calls later, is not. When such a call is in the crate, its
  answer is `unknown` rather than "no". Trait impls a library calls back are followed only as
  described above, and `Display` impls invoked implicitly are not tracked.
- A reader or writer kept in a struct is followed only into a field typed by one of the
  struct's type parameters or by `dyn Read`/`dyn Write`, and only when it is stored as it is
  (`BufWriter::new(w)` stored is not).
  `Drop` impls only give possible effects.
- A SCIP index is a snapshot for one target and has to be remade after edits. Without one,
  method calls whose receiver's type is not written down are matched by name, and the graph
  has false edges (marked `linked by name only`; their effects are possible ones).
- Dependencies have no index, so calls between crates resolve by name and path.
- Effects are a fixed vocabulary of rules (`analyze.rs` and `fnreach.toml`). A function the rules
  do not know about has no effect.
- The whole crate is recomputed on every run. That takes 2-3 s on cargo.
