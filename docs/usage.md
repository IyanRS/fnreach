# Using fnreach

On the small demo crate in this repository:

```powershell
cargo build --release
$fx = ".\target\release\fnreach.exe"
& $fx --root demo/notes overview                             # the crate's parts, where I/O happens, dispatch, central types
& $fx --root demo/notes type Note                            # who makes a Note, who takes one (&mut/&/value), which methods others call
& $fx --root demo/notes show crate::cli::run                 # calls in order, errors and warnings, effects with their chains, callers, sibling fns
& $fx --root demo/notes show crate::cli::run --effect fs.write   # yes/no, one whole call chain, then every call that leads to it
& $fx --root demo/notes callers storage::append              # who calls it, then every transitive caller
& $fx --root demo/notes callers std::fs::write                # a dependency function: the calls of it that lead to an effect
& $fx --root demo/notes show crate::cli::run --assume dry_run=true   # read `if`s on a variable, field or method named dry_run as that value
& $fx --root demo/notes path crate::cli crate::storage       # a shortest call chain, with call sites
& $fx --root demo/notes in src/storage.rs                    # the functions in a file, one line each
& $fx --root demo/notes tree --depth 1                       # modules with their effects
```

Run `fnreach` with no arguments for every command.

**What a change does.** `fnreach changes [REV]` compares the working tree with git revision REV
(default `HEAD`) and reports each effect a function gained, lost, or that became certain or
uncertain. Each change is reported once, at the function where it enters (the one that makes
the new call), with the callers that inherit it:

```text
fnreach changes since HEAD: 1 file changed; 2 functions edited, 1 added, 0 removed.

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
macros. fnreach warns when source files are newer than the index. If you edit files after making
it, pass `--scip-rev REV`, the git revision it was made at: fnreach then looks each line up where
it was at REV (through `git diff`), and resolves changed lines by name. Without it, the index's
positions in an edited file are off after the first edit, and calls there link to the wrong
functions. `changes REV` assumes the index is of REV.

**Dependencies.** fnreach reads the crate's `Cargo.lock` and summarizes each registry dependency
from cargo's source cache (`~/.cargo/registry/src`), bottom-up. The summaries are cached per
crate version (`%LOCALAPPDATA%\fnreach\deps` or `~/.cache/fnreach/deps`). Crates whose dependencies are done are summarized at the same time, one per core. The first run on cargo (364 registry crates) takes 16 s for them on 16 cores, 30 s in all; later runs load them in under a second. Binding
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
lead to it`). A method call on a value whose type fnreach cannot tell is linked to the crate's
methods of that name; such a link says `linked by name only`, and effects through it are only
possible (`?`).

Each dependency is read with the features it is built with: code behind `#[cfg(feature = "..")]`
for a feature that is off is left out (items, impl members, statements, `match` arms), and of
two `cfg` variants of a module the enabled one is kept. The features come from `cargo metadata
--offline --locked --all-features` (all of the workspace's own features on, so none of them can
turn on code left out), cached until `Cargo.lock` or a workspace manifest changes. Other `cfg`
predicates (`unix`, `windows`, `debug_assertions`) are not decided: both sides are kept. If cargo
cannot read the workspace (a toolchain too old for its edition: set `RUSTUP_TOOLCHAIN`), fnreach
warns and reads all code. On cargo this changes the effects of 46 of 3009 functions: a false
`stderr` from `toml`'s debug tracing is gone, and `jiff`'s time zone code is now its real module
instead of the disabled stub declared first.

Add your own rules in `fnreach.toml`:

```toml
[effects]   # path prefix = effect; the longest prefix wins
"my_http_client::Client::send" = "net"
"cargo_util::process_builder::ProcessBuilder::exec" = "process"
```

Switches:
- `FNREACH_NO_REGISTRY=1` turns the dependency summaries off.
- `FNREACH_NO_FEATURES=1` reads dependencies' code behind every feature.
- `FNREACH_CACHE_DIR` moves their cache.
- `FNREACH_TIMING=1` prints how long each stage takes (parsing, index, each dependency, analysis).
- `FNREACH_NO_EFFECTS=1` gives a call graph without effects (the benchmark's baseline).

**With Claude Code.** [fnreach/hooks/claude_read.py](../fnreach/hooks/claude_read.py) is a PostToolUse
hook that works like the benchmark's read notes. After Claude reads lines of a Rust file, it adds
what fnreach knows about the functions in them: what each can do, and its callers and callees.
Each function is shown once per session. Install instructions are at the top of the file.

## Also in here: specs, contracts and review state

fnreach started as a "level of detail" tree of a crate (its first name was `lod`, then `fxmap`). It had
deterministic summaries that propagate upward only while they change, and a top-down spec in
`fnreach.toml` that code is checked against:
- `intent` and allowed `effects` per module;
- `fnreach check` reports a module that does more than its spec allows, with the chain that
  breaks it (`--sarif` for code scanning, at the call that brings the effect in);
- `fnreach scaffold` turns a spec into compiling stubs;
- children are marked stale when their parent's spec changes, until reviewed.

[demo/notes](../demo/notes) is a small CLI built that way. `fnreach replay` measured the summaries over
all of `just`'s history ([experiments/history/REPORT.md](../experiments/history/REPORT.md)):
- 50% of commits changed no summary;
- keeping the coarse view current cost about 155k tokens, against 1.9M for reading every diff.
