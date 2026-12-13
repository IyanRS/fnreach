**Plan for `cargo deps-count`** (paths under C:\lodbench\work\scip-cargo)

**Declare and register (the `cargo` binary)**
1. Create `src/bin/cargo/commands/deps_count.rs` with `pub fn cli() -> Command` and `pub fn exec(gctx: &mut GlobalContext, args: &ArgMatches) -> CliResult`. Start it with `use crate::command_prelude::*;`, as fetch.rs:1 does.
2. Edit `src/bin/cargo/commands/mod.rs` in three places:
   - Add `pub mod deps_count;` to the module list. The list is alphabetical, e.g. `pub mod config;` and `pub mod doc;` are at about line 100.
   - Add `deps_count::cli(),` to `builtin()` (mod.rs:3-45). That list feeds clap's `.subcommands(commands::builtin())` at cli.rs:777.
   - Add `"deps-count" => deps_count::exec,` to the `match cmd` in `builtin_exec` (mod.rs:49-50). The existing `"tree" => tree::exec` arm is at mod.rs:83.
3. Dispatch needs no other edit. cli.rs:287 and cli.rs:480 call `builtin_exec(cmd)`, so the new arm is picked up. cli.rs:836 loops over `builtin()` for command listing.
4. Tests and docs are not covered by this plan. The repo's usual pattern is a test under `tests/testsuite` and a man page; I did not check either.

**Library side (optional)**
You can keep everything in `exec`. Otherwise add `src/ops/cargo_deps_count.rs` and re-export it from `src/ops/mod.rs`. Re-exports there look like `pub use self::cargo_fetch::{FetchOptions, fetch};` (ops/mod.rs:~10), and `pub mod cargo_tree;` is at ops/mod.rs:72.

**Existing functions to reuse**
- Load the workspace: `args.workspace(gctx)?` (util/command_prelude.rs:627). It honors `--manifest-path` via `root_manifest` (command_prelude.rs:622). Add `.arg_manifest_path()` to `cli()`, as fetch.rs:11 does.
- Resolve: `ops::resolve_ws(&ws, dry_run)` returns `(PackageSet, Resolve)` (ops/resolve.rs:135). It is the simple entry point used by fetch and clean. `resolve_ws_with_opts` (ops/resolve.rs:152) is the heavier one, which cargo tree uses at ops/cargo_tree/mod.rs:167. Use `resolve_ws` unless you need feature or target control.
- Members: `ws.members()` (workspace/workspace.rs:628) yields `&Package`. `Package::package_id()` is at workspace/package.rs:142.
- Graph walk: `Resolve::deps(pkg)` (resolver/resolve.rs:327) gives the direct deps of a package. Do a DFS from each member over `deps`, collecting `PackageId`s in a `HashSet`. Decide whether the member itself counts; that is a design choice. `Resolve::iter()` (resolve.rs:319) and `len()` give whole-graph totals only, not per-member counts.
- Output: `drop_println!(gctx, ...)` (context/mod.rs:1739, `use cargo::drop_println;` as in locate_project.rs:3). This is cargo's stdout printer.

**Closest model**
`src/bin/cargo/commands/fetch.rs` (26 lines) has the same shape: `subcommand("fetch")`, `arg_manifest_path`, `args.workspace(gctx)?`, then one ops call (fetch.rs:6-26). Copy its structure, swapping the ops call for the resolve, DFS and print steps. `commands/tree.rs` is the reference for a richer resolve and for printing graph data. `locate_project.rs` is the reference for `drop_println!` usage.

**Caveat**
`resolve_ws` writes the lockfile unless the workspace is ephemeral (ops/resolve.rs:128-131). It may also hit the network. Decide whether `deps-count` should accept `--locked` or `--offline`. For that, check the helper args in command_prelude.

Confidence: medium. I did not verify the exact `resolve_ws` lockfile and network behavior beyond its doc comment, the existence of `arg_manifest_path` (taken from its use at fetch.rs:11), or tests, docs and shell-completion files that may list subcommands. The mod.rs line numbers for `pub mod` entries are approximate.