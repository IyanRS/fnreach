# fxmap roadmap: ideas from related tools

(fxmap was called lod until 2026-12-09.)

From a survey of similar tools and papers on 2026-12-09. Nothing found combines what `fxmap`
does: a type-exact call graph for Rust (rust-analyzer's SCIP index), each function's
transitive effects with a witness chain and an "uncertain" mark, and answers made for an LLM's
context and built into the tools it already uses. The neighbours each have part of it, and some
have ideas worth taking.

## Ideas to borrow, in rough order of value

1. **Effects of dependency crates, computed instead of written by hand** (from cargo-capsec,
   which builds an "export map" per dependency and propagates findings across crates). Today a
   call into a dependency only has an effect if a rule says so (`RULES` in `analyze.rs`, or a
   project's `fxmap.toml`); the cargo question tasks need a hand-written `fxmap.toml` to say that
   `gix`'s `connect` uses the network. Analyse the dependencies' sources from the cargo registry
   cache with the same rules for std, and use their summaries. *Done 2026-12-09* (`deps.rs`,
   `load_registry`): summaries per crate version, cached; `*-sys` crates are skipped and the C
   functions that move data in `curl-sys` and `libgit2-sys` are built-in rules. On the 71 cargo
   question items (`tasks/q*-cargo-*`, model-free): the tasks' hand-written rules alone miss 11,
   the computed summaries alone 10, both together the same 10. The summaries find two writes
   inside dependencies the rules missed and add one false `net` (`checkout_with_libgit2` clones
   from a local path through `git_clone`). Left to do:
   - sites inside a dependency print as `src/build.rs:288`; name the crate (`git2 src/build.rs:288`);
   - the cache keeps every old summary; prune entries no project's lockfile names;
   - method calls between crates resolve by name (no index for dependencies); check precision.
2. **An LSP-only baseline arm in the benchmark** (Serena, rust-analyzer MCP servers, Rarefaction
   give callers, references and definitions, but no effects). It would show whether `fxmap`'s gains
   come from the effect summaries or from having a call graph at all: the first question a
   skeptical reader asks. *Built 2026-12-09* as arm N: arm L with `FXMAP_NO_EFFECTS=1` (same
   index, outline, callers and paths, no effects anywhere). Not run yet.
3. **Effects changed by a diff** (from Codebase-Memory's `detect_changes`): "this patch makes
   `foo` able to write files", so an agent can check its own edit cheaply, and a reviewer can see
   what a change adds.
4. **SARIF output and CI baselines** (from cargo-capsec: `--fail-on`, `diff`, baselines), if
   `fxmap check` is meant for people as well as agents.
5. **A syscall-derived map of std functions to capabilities** (from the Rust Foundation's
   cargo-capslock, which instruments the compiler and std test suites): a way to check `fxmap`'s
   effect rules for std against what the functions really do.

## What the literature agrees with

- Agents ignore tools they have: in CodeCompass (arXiv 2602.20048) the graph tool was used in
  42% of runs although the prompt said to call it first; the runs that used it scored 99.5%, the
  others 80%, the same as without the tool. Our arm L (fxmap inside read and grep) and arm T (when
  to trust fxmap) answer the same problem.
- Re-reading is the main waste: 64-92% of SWE-bench tasks re-read code already retrieved
  (arXiv 2609.30725). A code-graph tool cut that by over 75% but raised total cost in 4 of 8
  settings, so judge `fxmap` on total cost and solve rate, not on reads saved.
- Name-matched call graphs (Codebase-Memory, arXiv 2603.27277, tree-sitter) reach ~90% of an
  explorer agent's answer quality at a tenth of the tokens, and are weakest on macros and dynamic
  dispatch, where `fxmap` is exact through SCIP.

## Related tools

- cargo-capsec: https://docs.rs/crate/cargo-capsec/0.2.2/source/README.md
- cargo-capslock: https://alpha-omega.dev/?p=1575
- Codebase-Memory: https://arxiv.org/html/2603.27277v1
- CodeCompass / The Navigation Paradox: https://arxiv.org/html/2602.20048v1
- Cost-inefficient behaviors of coding agents: https://arxiv.org/abs/2609.30725
- Serena, Rarefaction, lsp-mcp-server, rust-analyzer-mcp: LSP navigation as MCP tools.
