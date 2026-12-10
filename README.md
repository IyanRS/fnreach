# fxmap: what can this Rust function do?

`fxmap` tells you, for every function of a Rust crate, what it can do **through any chain of
calls**: use the network, write files, start a process, read the environment, panic, ... (its
*effects*). It names the call chain as evidence, with the file and line of each call. It is built
for coding agents, so it gives them the facts they would otherwise read dozens of files to find. It
also lists callers, call sites and call paths, from rust-analyzer's exact call graph.

```
$ fxmap --scip cargo.scip show GitDatabase::copy_to
fn crate::sources::git::utils::GitDatabase::copy_to  (src/sources/git/utils.rs:177)
signature: pub fn GitDatabase::copy_to(&self, rev: gix::ObjectId, dest: &Path, gctx: &GlobalContext, quiet: bool) -> CargoResult<GitCheckout<'_>>
effects (over every call path fxmap sees; first call .. where it happens; --effect NAME for the whole chain):
  env        git2::repo::Repository::open at src/sources/git/utils.rs:189 -> git2::init -> ... -> std::env::var_os at src/lib.rs:134
  fs.write   crate::sources::git::utils::GitCheckout::clone_into -> (1 hop) -> cargo_util::paths::_create_dir_all -> std::fs::create_dir_all at crates/cargo-util/src/paths.rs:484
  net        crate::sources::git::utils::GitCheckout::clone_into -> (2 hops) -> libgit2_sys::git_clone at src/build.rs:288
  process    crate::sources::git::utils::GitCheckout::clone_into -> (2 hops) -> std::process::Command::output at src/sources/git/cli.rs:30
  ...
called by 2 functions, at (how callers use it):
  src/sources/git/source.rs:287  sources::git::source::GitSource::update  `db.copy_to(actual_rev, &checkout_path, self.gctx, self.quiet)?;`
  ...
```

That `net` crosses two crates (`git2`, then the C library through `libgit2-sys`). fxmap
summarizes the dependencies `Cargo.lock` resolves from their sources, so nobody has to write
that down.

When an answer depends on which implementation a trait call reaches, fxmap says so instead of
guessing. It marks the effect `?`, names the one call the answer turns on, and gives the declared
type of the value it is called on:

```
crate::util::auth::login: not certain, `process` is possible but unproven. [...]
   1. crate::util::auth::credential_action   (called at src/util/auth/mod.rs:516)
   2. crate::util::credential::adaptor::BasicProcessCredential::perform (one of 3 possible targets)   (called at src/util/auth/mod.rs:365)
   3. std::process::Command::spawn at src/util/credential/adaptor.rs:36
The answer turns on step 2 [...]
At src/util/auth/mod.rs:365, `.perform()` is called on a value that comes from `provider`, declared `provider: Box<dyn Credential + 'static>`.
```

When a call fxmap cannot follow is reachable, it does not answer "no" either. It answers
`unknown` and lists those calls (see [Yes, no and unknown](#yes-no-and-unknown)).

## Does it help agents?

Measured on cargo (105k lines), with questions like "can this function, through anything it
calls, use the network?" (true/false per function, graded against an answer key written without
fxmap). The full method and every run are in
[experiments/benchmark](experiments/benchmark/README.md).

| Model | Without fxmap | With fxmap |
|---|---|---|
| Qwen 3.5 9B, uncensored fine-tune (local, 64k context)¹ | 0.33 of items right, 45 turns a run | **0.96** right, 4 turns |
| Claude Haiku 5.5 | 5 of 6 runs all right, $0.71 in total | 6 of 6, **$0.05** (13x cheaper) |
| Claude Sonnet 5.5 | 6/6, 29 turns, $0.27 a run | 6/6, 4 turns, $0.064 a run |

¹ A community fine-tune of Qwen 3.5 9B (`Qwen3.5-9B-Uncensored-HauhauCS-Aggressive`, Q4_K_M), not
Qwen's own release. 9B runs from 2026-12-10 on use Qwen's official weights (LM Studio's Q4_K_M
quantization, text only).

The first two rows have fxmap built into read and grep, plus one paragraph on when to trust it
(arm T). The Sonnet row is an earlier run with fxmap as separate tools.

Caveats:
- These are question tasks, where fxmap is strongest, and the samples are small (3 tasks, 2 runs
  each for the first two rows).
- For finding the files to change from an issue's text, fxmap did not help: grep finds error
  messages and flag names in one or two calls.
- A comparison on fixing real cargo issues, graded by cargo's tests, is planned in
  [DESIGN.md](experiments/benchmark/DESIGN.md).
- So is an arm with the same call graph but no effects, to separate the two.

The ways to deliver the facts to an agent made a large difference:
- **Separate tools.** Agents often ignored tools they were given, or re-read the code to check
  every answer.
- **Built into reads and grep.** What worked was putting fxmap's facts into the tools the agent
  already uses:
  - a long `.rs` file opens as an outline of its functions with their effects;
  - a read ends with the effects and outside call sites of the functions in it;
  - a grep hit names the function it is in.
- **Saying when to trust it.** One paragraph says what fxmap is exact about and when to check
  it by reading.

## Try it

On the small demo crate in this repository:

```powershell
cargo build --release
$fx = ".\target\release\fxmap.exe"
& $fx --root demo/notes show crate::cli::run                 # effects with their chains, callers with call sites, sibling fns
& $fx --root demo/notes show crate::cli::run --effect fs.write   # yes/no, one whole call chain, then every call that leads to it
& $fx --root demo/notes callers storage::append              # who calls it, then every transitive caller
& $fx --root demo/notes callers std::fs::write                # a dependency function: the calls of it that lead to an effect
& $fx --root demo/notes show crate::cli::run --assume dry_run=true   # read `if`s on a variable, field or method named dry_run as that value
& $fx --root demo/notes path crate::cli crate::storage       # a shortest call chain, with call sites
& $fx --root demo/notes in src/storage.rs                    # the functions in a file, one line each
& $fx --root demo/notes tree --depth 1                       # modules with their effects
```

Run `fxmap` with no arguments for every command.

**What a change does.** `fxmap changes [REV]` compares the working tree with git revision REV
(default `HEAD`) and reports each effect a function gained, lost, or that became certain or
uncertain. Each change is reported once, at the function where it enters (the one that makes
the new call), with the callers that inherit it:

```text
fxmap changes since HEAD: 1 file changed; 2 functions edited, 1 added, 0 removed.

+ fs.write  gained at crate::store::helper  (edited)
    now: std::fs::write at src/store.rs:2
    inherited by 2 functions (2 pub): crate::run, crate::store::save

- fs.read  lost at crate::store::size  (edited)
    was: std::fs::metadata at src/store.rs:3 [at HEAD]
    inherited by 1 function (1 pub): crate::other
```

An agent can check its own edit with it, and a reviewer can see what a PR adds. `--json` gives
the same as data, and `--fail-on net,process` exits with 1 when a change gains one of those
effects (for CI). `--sarif` gives the gains as SARIF 2.1.0 for code scanning (GitHub, GitLab):
each one at the call that brings the effect in, `--fail-on` effects as errors. A removed
function's effects are not reported as lost unless a function that is still there loses them.

Sites inside registry dependencies name the crate and its version, as the path under cargo's
registry sources (`gix-transport-0.62.0/src/client/git/blocking_io.rs:208`). Their summaries
are cached; a summary no run has used for 30 days is deleted.

**Exact calls with rust-analyzer.** Without an index, a method call goes to the method of its
receiver's type when the code says what that type is (see "Method calls without an index"
below), and to every crate method of that name when it does not. With an index, every call is
resolved the way the compiler sees it:

```powershell
rustup component add rust-src
rust-analyzer scip path\to\crate --output crate.scip
& $fx --root path\to\crate --scip crate.scip show crate::config::Config::load
```

Make the index from a checkout you trust: rust-analyzer runs the crate's build scripts and proc
macros. fxmap warns when source files are newer than the index. If you edit files after making
it, pass `--scip-rev REV`, the git revision it was made at: fxmap then looks each line up where
it was at REV (through `git diff`), and resolves changed lines by name. Without it, the index's
positions in an edited file are off after the first edit, and calls there link to the wrong
functions. `changes REV` assumes the index is of REV.

**Dependencies.** fxmap reads the crate's `Cargo.lock` and summarizes each registry dependency
from cargo's source cache (`~/.cargo/registry/src`), bottom-up. The summaries are cached per
crate version (`%LOCALAPPDATA%\fxmap\deps` or `~/.cache/fxmap/deps`). The first run on cargo's
365 dependencies takes about 30 s, and later runs about 0.3 s more than without them. Binding
crates (`*-sys`) are not read; built-in rules mark the C functions that move data (curl,
libgit2). Path dependencies (the workspace's own crates, such as `cargo-util`) are cached too,
keyed by their sources, features, the index file and what they depend on, so an edit to one
remakes its summary and those above it. On cargo this takes the 11 path dependencies from
about 7 s to 0.2 s on a warm run.

**Conditions, entry points, name links.** A call inside an `if`, an `else`, a `match` arm, a
`while` or a `for` carries its conditions, as written, wherever it shows in a chain:
`build_resolve_graph (under `else of if opt.no_deps`)`, or the last three, outermost first,
when they nest: `load_global_rustc (under `if ws.resolve_honors_rust_version()` and
`if rust_versions.is_empty()`)`. Calls are known by line in a chain, so
a line with calls under different conditions names none. `--effect` lists, after the chain,
every call in the function that leads to the effect, each with its own chain: certain ones
first, then those under no condition, then shorter ones; `show` counts them (`+3 other calls
lead to it`). A method call on a value whose type fxmap cannot tell is linked to the crate's
methods of that name; such a link says `linked by name only`, and effects through it are only
possible (`?`).

Each dependency is read with the features it is built with: code behind `#[cfg(feature = "..")]`
for a feature that is off is left out (items, impl members, statements, `match` arms), and of
two `cfg` variants of a module the enabled one is kept. The features come from `cargo metadata
--offline --locked --all-features` (all of the workspace's own features on, so none of them can
turn on code left out), cached until `Cargo.lock` or a workspace manifest changes. Other `cfg`
predicates (`unix`, `windows`, `debug_assertions`) are not decided: both sides are kept. If cargo
cannot read the workspace (a toolchain too old for its edition: set `RUSTUP_TOOLCHAIN`), fxmap
warns and reads all code. On cargo this changes the effects of 46 of 3009 functions: a false
`stderr` from `toml`'s debug tracing is gone, and `jiff`'s time zone code is now its real module
instead of the disabled stub declared first.

Add your own rules in `fxmap.toml`:

```toml
[effects]   # path prefix = effect; the longest prefix wins
"my_http_client::Client::send" = "net"
"cargo_util::process_builder::ProcessBuilder::exec" = "process"
```

Switches:
- `FXMAP_NO_REGISTRY=1` turns the dependency summaries off.
- `FXMAP_NO_FEATURES=1` reads dependencies' code behind every feature.
- `FXMAP_CACHE_DIR` moves their cache.
- `FXMAP_TIMING=1` prints how long each stage takes (parsing, index, each dependency, analysis).
- `FXMAP_NO_EFFECTS=1` gives a call graph without effects (the benchmark's baseline).

**With Claude Code.** [fxmap/hooks/claude_read.py](fxmap/hooks/claude_read.py) is a PostToolUse
hook that works like the benchmark's read notes. After Claude reads lines of a Rust file, it adds
what fxmap knows about the functions in them: what each can do, and its callers and callees.
Each function is shown once per session. Install instructions are at the top of the file.

## How it works

| Piece | Where | Notes |
|---|---|---|
| Module tree, items, uses | `parse.rs` | `syn`; follows `mod x;` to files; skips `#[cfg(test)]`, and in dependencies code behind disabled features |
| Direct effects | `parse.rs`, `analyze.rs` | `println!`, `panic!`/`.unwrap()`, `unsafe`, and path rules for std and common crates (`std::fs::*`, `std::net`, `std::process`, ...) |
| Call graph and effect fixpoint | `analyze.rs` | Paths resolve through `use`, `self`/`super`/`Self` and globs; method calls by the receiver's written type, by name, or exactly with a SCIP index |
| Exact resolution | `scip.rs` | rust-analyzer's index: calls, trait implementations, declared types of receivers |
| Dependencies | `deps.rs` | Workspace path crates are analysed with the same index; registry crates are summarized from source and cached |
| Possible effects | `analyze.rs`, `render.rs` | An effect is `?` when every chain to it goes through a call with several possible targets, a method linked by name only, or a `Drop` |
| Unknown effects | `analyze.rs`, `render.rs` | Calls fxmap cannot follow, and what each could do; an effect they leave open is neither yes nor no |
| Graph queries | `query.rs` | `callers` and `path` over the same call edges |
| Output for agents | `render.rs` | Effects with a short chain (first call, where it happens), `--effect` for the whole chain with every call site and condition, and every other call that leads to the effect |

### Method calls without an index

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

On cargo's main crate, against rust-analyzer's index as truth (`FXMAP_EVAL_RESOLUTION=1` with
`--scip`; `FXMAP_NO_RECV_TYPES=1` turns typing off):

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
use the network / run a process / write files?"), without an index, fxmap's answer is wrong or
uncertain for 43 items by name (35 of them uncertain) and for 25 with receiver types (21
uncertain); with the index, for 10 (8 uncertain).

### Closures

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

### Statics and trait impls

A `static` (also in `lazy_static!` and `thread_local!`) is a function of its own: its
initializer. A use of the static is a call of it, so `LazyLock::new(|| ..)` and friends are
linked where the static is used. Cargo's `list_files` reaches gix-path's `GIT_CONFIG_PATHS`,
whose initializer runs `git`. fxmap used to answer "no `process`"; now it answers `process?`.

rust-analyzer does not link a call of a trait method from another crate (`hasher.write`,
`f.write_all(..)`, `x.hash(state)`) to the crate's own impls of that trait. fxmap does: to the
impls of the receiver's declared type when it is known, and otherwise to all of them as possible
targets. `write_all` on cargo's `FileLock` now reaches `FileLock::write`, and
`Fingerprint::hash` has callers. A function named as a field's value in a struct literal
(`VTable { drop: object_drop::<E> }`) is what a call through that field may run, as closures
stored in a struct are.

A trait method on a value whose type is not known, such as `.next()` or a `for` loop over a
variable, may run any of the crate's impls. These links are kept, since a "no" depends on
them, but `show` lists them apart (`may call:`), and `callers` sums them up in one line when
there are more than 5 (`--full` lists them). When the value comes from a std collection
(`for x in v.iter()`, through `map`, `filter` and the like), fxmap links nothing. When it comes
from one of the crate's functions (`ws.members()`), fxmap links only the impls of the types
that function names.

### Yes, no and unknown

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
- **unknown**: no chain fxmap can follow does `E`, but it reaches calls it cannot follow
  (*holes*) that could. Each one is listed with its site.
- **no**: no chain does `E`, and no reachable hole could. For a function that takes a closure
  or function argument, the answer says that what the argument does belongs to each caller.

A hole is one of:

- a method call whose receiver's type is not known (without an index, in dependencies);
- a call into a crate with no summary (not std, not a binding crate such as `*-sys`, `libc` or
  `windows*`);
- a call of a function value kept in a field when fxmap found nothing that puts one there;
- `Read`/`Write` methods on a reader or writer whose type is not known (it could be a file,
  a socket or a standard stream).

What a hole could do is narrowed when that can be proven. A method call by name does at most
what methods of that name in the crate or its dependencies are shown to do (not what they might
do through holes of their own: else one unresolved `.get()` would make every `.get()` a hole for
everything). A reader or writer can only read or write files, sockets or the standard streams.
With an index, fxmap looks for what a writer is: the declared type of the value, or what the
method it comes from returns (cargo's `Shell::err()` returns `self.output.stderr()`). A
`Box<dyn Write>` that a function takes as a parameter (`Shell::from_write`) is a hole only where
that function is called. A hole with nothing to narrow it could do anything.

A `for` loop calls `IntoIterator::into_iter` and `Iterator::next` of what it walks: these are
linked like method calls. A std collection is pure; a value of unknown type is linked by name
to the crate's own iterators (a possible effect), not made a hole.

`show` and `path` also take a dependency's function (`show walkdir::IntoIter::next --effect
fs.read`, `path package gix::discover`). `show` gives what its summary says; `path` finds the
shortest chain to a call of it that has an effect, and the chain inside the dependency. When it
finds none, it says the chain is not recorded: inside a dependency fxmap keeps only the chains to
where effects happen, so that is not a proof that there is none.

A dependency's summary keeps up to 8 distinct places per effect (the std or library calls, with
their sites), so the list of distinct places reaches inside dependencies: for `cargo package`,
gix-path's `git` calls, not only the one chain fxmap picked. `process` means starting, ending or
waiting on a process: reading this process's id, or building the `Stdio` a `Command` takes, is
not `process`. A dependency's summary carries its unknown effects
(`?net` with the chain to the hole), so they cross crates.

`show FN` lists them on an `unknown:` line.

A "no" is a proof under these assumptions, which the answer states:

- std, FFI and `*-sys` functions do only what the effect rules say;
- macros and derives do nothing beyond the arguments fxmap parses;
- calls that std or a library makes back into the crate's trait impls are not followed. These
  are `Display` in `format!`, `Ord` in a sort, and a library's generic code calling its caller's
  impls;
- a call fxmap cannot resolve to one function does at most what the methods of that name are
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
closures they keep in fields. `FXMAP_DEBUG_HOLES=1` prints these counts, with the holes that
most answers end at.

### Limits

- Calls through closures stored and called later are followed only within the crate and
  as described above: a closure forwarded through another function's parameter before it is
  stored, or a callback a library calls later, is not. When such a call is in the crate, its
  answer is `unknown` rather than "no". `Display` impls invoked implicitly are not tracked.
  `Drop` impls only give possible effects.
- A SCIP index is a snapshot for one target and has to be remade after edits. Without one,
  method calls whose receiver's type is not written down are matched by name, and the graph
  has false edges (marked `linked by name only`; their effects are possible ones).
- Dependencies have no index, so calls between crates resolve by name and path.
- Effects are a fixed vocabulary of rules (`analyze.rs` and `fxmap.toml`). A function the rules
  do not know about has no effect.
- The whole crate is recomputed on every run. That takes 2-3 s on cargo.

## Also in here: specs, contracts and review state

fxmap started as a "level of detail" tree of a crate (that was its first name, `lod`). It had
deterministic summaries that propagate upward only while they change, and a top-down spec in
`fxmap.toml` that code is checked against:
- `intent` and allowed `effects` per module;
- `fxmap check` reports a module that does more than its spec allows, with the chain that
  breaks it (`--sarif` for code scanning, at the call that brings the effect in);
- `fxmap scaffold` turns a spec into compiling stubs;
- children are marked stale when their parent's spec changes, until reviewed.

[demo/notes](demo/notes) is a small CLI built that way. `fxmap replay` measured the summaries over
all of `just`'s history ([experiments/history/REPORT.md](experiments/history/REPORT.md)):
- 50% of commits changed no summary;
- keeping the coarse view current cost about 155k tokens, against 1.9M for reading every diff.

## Related work

Several tools have parts of this, and [fxmap/ROADMAP.md](fxmap/ROADMAP.md) lists the ideas taken
from them. None found combines a type-exact call graph, transitive effects with evidence, and
answers built for an LLM's context:
- [cargo-capsec](https://docs.rs/crate/cargo-capsec/0.2.2/source/README.md): capability audits
  for people and CI.
- [cargo-capslock](https://alpha-omega.dev/?p=1575): capabilities per binary.
- [Codebase-Memory](https://arxiv.org/html/2603.27277v1): a name-matched graph for agents.
- LSP servers exposed as MCP tools (Serena, rust-analyzer MCP): navigation without effects.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT)
at your option.
