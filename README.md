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

## Does it help agents?

Measured on cargo (105k lines), with questions like "can this function, through anything it
calls, use the network?" (true/false per function, graded against an answer key written without
fxmap). The full method and every run are in
[experiments/benchmark](experiments/benchmark/README.md).

| Model | Without fxmap | With fxmap |
|---|---|---|
| Qwen 3.5 9B (local, 64k context) | 0.33 of items right, 45 turns a run | **0.96** right, 4 turns |
| Claude Haiku 5.5 | 5 of 6 runs all right, $0.71 in total | 6 of 6, **$0.05** (13x cheaper) |
| Claude Sonnet 5.5 | 6/6, 29 turns, $0.27 a run | 6/6, 4 turns, $0.064 a run |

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
& $fx --root demo/notes show crate::cli::run --effect fs.write   # yes/no, with one whole call chain
& $fx --root demo/notes callers storage::append              # who calls it, then every transitive caller
& $fx --root demo/notes path crate::cli crate::storage       # a shortest call chain, with call sites
& $fx --root demo/notes in src/storage.rs                    # the functions in a file, one line each
& $fx --root demo/notes tree --depth 1                       # modules with their effects
```

Run `fxmap` with no arguments for every command.

**Exact calls with rust-analyzer.** Without an index, method calls are matched by name. With
one, every call is resolved the way the compiler sees it:

```powershell
rustup component add rust-src
rust-analyzer scip path\to\crate --output crate.scip
& $fx --root path\to\crate --scip crate.scip show crate::config::Config::load
```

Make the index from a checkout you trust: rust-analyzer runs the crate's build scripts and proc
macros. fxmap warns when source files are newer than the index.

**Dependencies.** fxmap reads the crate's `Cargo.lock` and summarizes each registry dependency
from cargo's source cache (`~/.cargo/registry/src`), bottom-up. The summaries are cached per
crate version (`%LOCALAPPDATA%\fxmap\deps` or `~/.cache/fxmap/deps`). The first run on cargo's
365 dependencies takes about 30 s, and later runs about 0.3 s more than without them. Binding
crates (`*-sys`) are not read; built-in rules mark the C functions that move data (curl,
libgit2). Add your own rules in `fxmap.toml`:

```toml
[effects]   # path prefix = effect; the longest prefix wins
"my_http_client::Client::send" = "net"
"cargo_util::process_builder::ProcessBuilder::exec" = "process"
```

Switches:
- `FXMAP_NO_REGISTRY=1` turns the dependency summaries off.
- `FXMAP_CACHE_DIR` moves their cache.
- `FXMAP_NO_EFFECTS=1` gives a call graph without effects (the benchmark's baseline).

**With Claude Code.** [fxmap/hooks/claude_read.py](fxmap/hooks/claude_read.py) is a PostToolUse
hook that works like the benchmark's read notes. After Claude reads lines of a Rust file, it adds
what fxmap knows about the functions in them: what each can do, and its callers and callees.
Each function is shown once per session. Install instructions are at the top of the file.

## How it works

| Piece | Where | Notes |
|---|---|---|
| Module tree, items, uses | `parse.rs` | `syn`; follows `mod x;` to files; skips `#[cfg(test)]` |
| Direct effects | `parse.rs`, `analyze.rs` | `println!`, `panic!`/`.unwrap()`, `unsafe`, and path rules for std and common crates (`std::fs::*`, `std::net`, `std::process`, ...) |
| Call graph and effect fixpoint | `analyze.rs` | Paths resolve through `use`, `self`/`super`/`Self` and globs; method calls by name, or exactly with a SCIP index |
| Exact resolution | `scip.rs` | rust-analyzer's index: calls, trait implementations, declared types of receivers |
| Dependencies | `deps.rs` | Workspace path crates are analysed with the same index; registry crates are summarized from source and cached |
| Possible effects | `analyze.rs`, `render.rs` | An effect is `?` when every chain to it goes through a call with several possible targets, or a `Drop` |
| Graph queries | `query.rs` | `callers` and `path` over the same call edges |
| Output for agents | `render.rs` | Effects with a short chain (first call, where it happens), `--effect` for the whole chain with every call site |

### Limits

- Calls through closures stored in fields or passed into other crates (`(self.work)()`, a
  callback a library calls later) are not followed. `Display` impls invoked implicitly are not
  tracked either. `Drop` impls only give possible effects.
- A SCIP index is a snapshot for one target and has to be remade after edits. Without one,
  method calls are matched by name and the graph has false edges.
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
  breaks it;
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
