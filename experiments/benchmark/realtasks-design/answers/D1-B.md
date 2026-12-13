Layout note: the library is not under src/cargo. It is flat, so the modules are src/ops, src/resolver, src/workspace and src/util.

**Files to create and change**
1. Create `src/bin/cargo/commands/deps_count.rs`, with `pub fn cli() -> Command` and `pub fn exec(gctx: &mut GlobalContext, args: &ArgMatches) -> CliResult`.
2. Edit `src/bin/cargo/commands/mod.rs`. Add `deps_count::cli()` to `builtin()` (mod.rs:3-45). Add `"deps-count" => deps_count::exec,` to `builtin_exec` (about mod.rs:50-95). Add `pub mod deps_count;` in the mod list (about mod.rs:97+). Keep the alphabetical order.
3. Optional logic file: `src/ops/` plus a re-export in `src/ops/mod.rs` (the `pub use self::resolve::{...}` block is around mod.rs:50). This is not required.
4. Docs and tests: man page entries are in `src/bin/cargo/commands/help/man_pages.rs:49-50`. They embed generated man files, so skip them or add the files. Add `tests/testsuite/` tests. The command lists in `tests/testsuite/list_availables.rs` may need updating, but I did not check that.

**Declare, register, dispatch**
- A subcommand is declared as `subcommand("name").about(...)`, as in `pkgid::cli` (pkgid.rs:6-16).
- It is registered through `commands::builtin()`, which `cli()` uses at `src/bin/cargo/cli.rs:777`. The same list feeds the command listing at `main.rs:184` and `cli.rs:836`.
- It is dispatched in `Exec::infer` (`cli.rs:480`) through `commands::builtin_exec(cmd)`. Alias expansion also checks it (`cli.rs:287`). The handler is then called from `Exec::exec` (`cli.rs:489`).

**Functions and types to reuse**
- `args.workspace(gctx)?` loads the workspace (`src/util/command_prelude.rs:627`). Add `.arg_manifest_path()` to the command (used in pkgid.rs:12 and fetch.rs:10).
- `ops::resolve_ws(&ws, dry_run)` returns `(PackageSet, Resolve)` (`src/ops/resolve.rs:135`), and `ops::resolve_ws_with_opts` is at resolve.rs:152. `resolve_ws` is re-exported at `src/ops/mod.rs:51`. fetch.rs calls `ops::fetch`, and `clean` and `package` use `resolve_ws`.
- `ws.members()` iterates the member `&Package` values (`src/workspace/workspace.rs:628`). `Package::package_id()` is at `src/*/package.rs:142`.
- `Resolve::deps(pkg)` returns direct dependencies (`src/resolver/resolve.rs:327`). `Resolve::iter()` is at resolve.rs:319.
- Output: `cargo::drop_println!(gctx, "{}", ...)` (pkgid.rs:25).

**Algorithm**
- Call `resolve_ws` once. This resolves the whole workspace.
- For each member, run a DFS or BFS from `member.package_id()` over `resolve.deps(id)`, with a `HashSet<PackageId>` as the visited set.
- Print `name count` per member. Decide whether the member itself is counted, and document that choice.
- Caveat: `deps()` includes dev and build dependencies. If you want to filter by kind, check the `Dependency` set that `deps()` returns with each package.

**Closest model**
- `src/bin/cargo/commands/pkgid.rs` is the closest model. It is short, it loads the workspace, and it prints with `drop_println!`.
- `fetch.rs` is a second model for calling an `ops::` function.
- `tree.rs` (exec at tree.rs:140) is the heavier model for walking a dependency graph. It lives in `ops::tree`, which I did not locate.

Confidence: medium. I did not verify the exact line numbers of the `mod.rs` pub-mod block or the `Exec::exec` body, the dev/build edge filtering, or whether the tests or man-page checks require extra files for a new command.