# lod: level-of-detail trees for Rust crates

A prototype of a codebase representation an LLM can navigate at different levels of detail, kept up to date
**without an LLM**:

- **Bottom-up (deterministic):** every node (function, module, crate) gets a *summary* derived from code:
  interface, effects (fs, net, stdout, env, panic, ...) and error types. A parent's summary is computed from its
  children's summaries, so an edit only propagates upward while summaries keep changing (**early cutoff**).
- **Top-down (declared):** `lod.toml` states what each node is *for* (`intent`), what it may do (`effects`)
  and what it offers (`interface`), before any code exists. `lod scaffold` turns that into compiling `todo!()`
  stubs. Code is *checked* against the spec, never used to regenerate it.
- **Review state:** when a node's spec changes in a way that matters, its children are marked **stale** until
  someone (an LLM or a person) reviews and acknowledges them. Staleness also stops early: reviewing a child without
  changing its spec doesn't make the grandchildren stale. Doc comments whose function's facts changed while the doc
  didn't are flagged too.

```
lod/          the tool (syn-based analysis, ~2k lines)
demo/notes/   a small CLI built top-down with it: lod.toml (spec) + lod.lock.json (accepted summaries)
```

## Try it

```powershell
cargo build
$lod = ".\target\debug\lod.exe"
& $lod --root demo/notes tree --depth 1     # zoomed out: modules, intents, contracts, derived effects
& $lod --root demo/notes tree --from crate::storage --all
& $lod --root demo/notes show crate::cli::run   # effects with witness chains, callers with their call sites, sibling fns
& $lod --root demo/notes callers storage::append  # who calls it, up to 3 levels, then all transitive callers
& $lod --root demo/notes path crate::cli crate::storage   # a shortest call chain, with call sites
& $lod --root demo/notes check
& $lod --root demo/notes tree --json        # same tree for tools
```

Commands: `tree`, `show`, `in`, `callers`, `path`, `check`, `diff`, `snapshot`, `ack NODE.. [-r]`, `scaffold`. Run `lod` with no arguments
for help.

**With Claude Code.** `lod/hooks/claude_read.py` is a PostToolUse hook: after Claude reads lines of
a Rust file, it adds what `lod` knows about the functions in those lines (what each can do through
any chain of calls, callers, callees), once per function per session. The agent gets the
non-local facts with the code it is already reading, without having to call a tool. Install
instructions are at the top of the file.

## What the walkthrough showed (real output from building the demo)

**1. Spec only → scaffold.** With just `lod.toml` and an empty `main`, `tree` shows the planned modules;
`lod scaffold` created `cli.rs`, `model.rs`, `storage.rs` with typed stubs that compile.

**2. A body-only edit stops at the leaf.** Making `Note::matches` case-insensitive:

```
    crate::model::Note::matches  body changed, summary unchanged -> stops here

0 of 16 node summaries changed; the other 16 were untouched.
```

**3. A summary-changing edit propagates only as far as needed and is checked against the contract.**
A debug `println!` in the private `storage::parse_line`:

```
crate  unchanged -> stops here
  crate::storage  summary changed: effects +stdout
    crate::storage::load  summary changed: effects +stdout
    crate::storage::parse_line  summary changed: effects +stdout

3 of 16 node summaries changed; the other 13 were untouched.

error    crate::storage [effect]: has effect `stdout`, spec allows {fs}
           witness: crate::storage::load -> crate::storage::parse_line -> println! at src/storage.rs:48
warning  crate::storage::load [doc-stale]: summary facts changed but the doc comment did not
```

The crate root already had `stdout` (from `cli`), so propagation stopped there.

**4. Top-down: adding to a spec is compatible, changing meaning isn't.** Adding `fn remove(..)` to `storage`'s
interface shows it as `(planned)` and `missing` but leaves existing functions alone; `scaffold` adds the stub.
Changing `model`'s intent ("matching is case-insensitive") marks only `model`'s children stale, with the spec diff
attached, until `lod ack crate::model -r`.

**5. Design-level check.** A child spec that allows more than its ancestor (`model` allowing `net` when the crate
doesn't) is an error before any code is written.

## How it works

| Piece | Where | Notes |
|---|---|---|
| Module tree, items, uses | `parse.rs` | `syn`; follows `mod x;` to files; skips `#[cfg(test)]` |
| Direct effects | `parse.rs`, `analyze.rs` | `println!`/`eprintln!`, `panic!`/`assert!`, `.unwrap()`, `unsafe`, and std/extern path rules (`std::fs::*`, `std::env`, `std::net`, `reqwest`, ...). Extend per project with an `[effects]` table in `lod.toml`, e.g. `"rusqlite" = "db"` |
| Call graph + effect fixpoint | `analyze.rs` | Paths are resolved through `use`, `self`/`super`/`Self`, globs. Method calls resolve **by name** (no type inference), linking to every crate method with that name: an over-approximation, which is the safe direction for "never does X" contracts |
| Exact resolution (optional) | `scip.rs`, `analyze.rs` | With `--scip FILE`, calls in functions the index covers resolve through rust-analyzer's own name resolution and type inference, including method calls on std types. `process` then means a child process is started (`Command::spawn`/`output`/`status`), not "uses `std::process`". Functions the index doesn't cover (cfg'd out for the indexed target) fall back to resolution by name |
| Workspace crates | `deps.rs` | Path dependencies (helper crates of the same workspace, such as cargo's `cargo-util`) are read and analysed the same way, with the same index, so a call into one carries the effects of what it does, with the witness chain through it. Registry dependencies are not read; the effect rules name what matters in those |
| Possible effects | `analyze.rs`, `render.rs` | An effect is marked `?` (possible, not certain) when every witness of it goes through a call that can run one of several functions (a trait method, or a name match) and not all of them have it, or through the `Drop` impl of a value the function gets from a call and may drop. Literal `true`/`false` arguments prune effects in the callee that only happen under an `if` on that parameter (`open(path, false)` doesn't get what `open` does only `if create`) |
| Graph queries | `query.rs` | The tree shows what code does further down; `callers` and `path` go the other ways over the same call edges. `callers NODE` prints the callers as a tree upward with each call site, then every transitive caller counted by module, how many of them reach NODE through plain calls only (no dynamic call or drop on the way), and the public functions among them: what a change to NODE can affect. `path FROM TO` prints a shortest call chain, avoiding `Drop` edges when it can. Either end may be a module; a unique tail of a path (`Note::new`) is accepted anywhere a node is |
| Summary + early cutoff | `model.rs` (`Facts`), `lock.rs` | Summary = interface + effects + errors. Body hash is kept separately and is not part of the summary. Signatures and bodies are compared as token streams, so formatting and comments don't count |
| Spec, contracts | `spec.rs`, `check.rs` | Effects are transitive; `fs` covers `fs.read`/`fs.write`; `[]` means pure |
| Staleness | `lock.rs`, `check.rs` | Each node records the hash of its parent's spec when reviewed. Old spec versions are kept in the lock while referenced so the diff can be shown. Added interface items / newly allowed effects are compatible; intent changes, removals, signature changes and narrowed effects aren't |

`lod.lock.json` is plain JSON on purpose: in a code review its diff *is* the architecture-level change.

## History experiment (casey/just, 2,005 commits)

`lod replay` re-derives the tree at every first-parent commit of a repo and measures how the
summaries change. It uses no LLM. On `just`'s full history (1,135 commits that touched `src/`):

- 50% of commits changed no summary at all.
- 69% of commits stopped at the function.
- 2.3% of commits changed a summary in a file the commit didn't touch.
- The coarse view (about 18× smaller than the source) lost a median of 0% per commit (mean 4.1%),
  against 13% (mean 26%) of held raw files.
- Keeping the coarse view current over the whole history cost about 155k tokens, against 1.9M for
  reading every diff and 11.7M for re-reading changed files.

[experiments/history/REPORT.md](experiments/history/REPORT.md) has the method, the tables and the
caveats. The most important caveat: the coarse view holds less information than the files, so this
measures the cost of keeping a map current, not task performance.

### Exact call resolution with rust-analyzer

```powershell
rustup component add rust-src          # rust-analyzer needs the std source to infer types
rust-analyzer scip path	o\crate --output crate.scip
lod --root path\to\crate --scip crate.scip show crate::config::Config::command_color_stderr
```

Make the index from a checkout you trust: rust-analyzer runs the crate's build scripts and proc
macros. `lod` warns when source files are newer than the index. On `just` (783 functions), the
index removed 718 of the 2,199 call edges found by name (calls like `.error()` linked to unrelated
methods with that name), and added 160 real ones (calls to methods named like std methods, such as
`get` or `push`, which resolution by name skips). On the 20 effect questions in
`experiments/benchmark/tasks/q-*`, `lod` went from 16 to 18 right. The two it still gets wrong are
real call paths that a runtime check makes unreachable, which no call graph can see.

## Limits of the prototype

- Whole-crate recompute on every run (fast for small crates). The *output* is incremental (what changed, where it
  stopped), but the computation isn't; a real version would sit on rust-analyzer's Salsa database, which already does
  early-cutoff memoization. A SCIP index (above) gives exact resolution today, but it is a snapshot for one target
  and has to be remade after edits. rust-analyzer's index has no trait-implementation relationships, so a call
  through a trait method of the crate links to every implementation of it (and to the trait's default body, if it
  has one).
- Calls through closures stored in fields or passed into other crates (`(self.work)()`, a callback a library calls
  later) are not followed, and `Display` impls invoked implicitly are not tracked. `Drop` impls only give possible
  effects, found from the types functions return. Macro arguments are analysed only when they parse as
  comma-separated expressions.
- One crate at a time (plus its path dependencies, for effects); no workspace/service level yet. The same roll-up would work one level higher: a service's
  interface is its API schema, its effects are the union of its crates'.
- Contracts are interfaces and effects only. Natural next contracts: error types, invariants as property tests,
  "no direct effect X" (vs transitive), dependency rules ("model must not depend on storage").
- `scaffold` writes simple stubs; type definitions get placeholder bodies.

## Ideas for next steps

1. Expose `tree`/`show`/`check` as tools to an agent and compare against a plain file-browsing agent on real tasks.
2. Lazily regenerated prose summaries: an LLM writes a summary per node, stored with the summary hash it was written
   against; it's regenerated only for nodes whose hash changed, and only when someone reads that node.
3. Move to rust-analyzer (Salsa + HIR) for real incrementality and accurate resolution.
