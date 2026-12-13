**Plan for `cargo deps-count`**

**Files**
- Create `src/bin/cargo/commands/deps_count.rs`.
- Edit `src/bin/cargo/commands/mod.rs` in three places. Add `deps_count::cli(),` to `builtin()` (lines 3-44, alphabetical, after `config`, line 10). Add `"deps-count" => deps_count::exec,` to `builtin_exec` (lines 49-93, after line 56). Add `pub mod deps_count;` to the list at lines 95-133.
- Optionally add `src/ops/cargo_deps_count.rs` plus `mod cargo_deps_count;` and a `pub use` in `src/ops/mod.rs`. `src/ops/mod.rs:21` re-exports `pkgid` and `:66` declares `mod cargo_pkgid;`. You could instead put all the logic in the command file; `fetch.rs` and `pkgid.rs` stay that thin.

**Declaring, registering, dispatching**
- Declare: `pub fn cli() -> Command { subcommand("deps-count").about(...) ... }`, as in `commands/pkgid.rs:5-16`.
- Add `.arg_silent_suggestion()` and `.arg_manifest_path()` (both used at `pkgid.rs:11-13`) so `--manifest-path` works.
- Register: `commands::builtin()` is passed to clap at `src/bin/cargo/cli.rs:777` and `:836`.
- Dispatch: `cli.rs:287` (`expand_aliases`) and `cli.rs:480` (`infer`) both call `commands::builtin_exec(cmd)`. That function (`mod.rs:49`) maps the name to `exec`, whose type is `Exec = fn(&mut GlobalContext, &ArgMatches) -> CliResult` (`mod.rs:47`). No other wiring is needed.

**Reuse**
- Load the workspace: `args.workspace(gctx)?` (`src/util/command_prelude.rs:627`), as in `pkgid.rs:19` and `fetch.rs:18`. It returns a `Workspace`.
- List members: `Workspace::members()` (`src/workspace/workspace.rs:628`) yields `&Package`. Use `Package::package_id()` for the root id of each member.
- Resolve: `ops::resolve_ws(ws, dry_run)` (`src/ops/resolve.rs:135`) returns `(PackageSet, Resolve)`. Pass `false` for `dry_run`, as `cargo_tree/mod.rs:166` does. This is simpler than `resolve_ws_with_opts` (`resolve.rs:152`), which `cargo tree` uses (`cargo_tree/mod.rs:167`) for features, targets and dev-deps.
- Count: run a DFS or BFS from each member's `PackageId` using `Resolve::deps(pkg)` (`src/resolver/resolve.rs:327`). Collect the visited ids in a `HashSet` and report its size. `Resolve::iter` (`resolve.rs:319`) lists every package, but that gives the whole-workspace total, not per member. Decide whether the member itself counts. Resolve covers all targets and all dep kinds; I don't know whether it includes dev-deps.
- Print: `cargo::drop_println!(gctx, "{} {}", name, count)` (macro at `src/context/mod.rs:1739`; use at `pkgid.rs:28`). Do not use bare `println!`, because the macro ignores a closed pipe.
- Imports: start the file with `use crate::command_prelude::*; use cargo::ops;` (`pkgid.rs:1-4`).

**Closest model to copy**
`commands/pkgid.rs` is the closest. It is a short file with `cli()` and `exec()` that loads the workspace, calls one `ops::` function and prints one line per result.
- Copy `cli()`, `exec` (`pkgid.rs:18-30`) and the `print_available_packages` handling if you add `-p`.
- For the resolve step, read `ops/cargo_tree/mod.rs:143-200`.
- The `cargo tree` command (`commands/tree.rs:14`, `exec` at `:140`) is the model for a command that resolves a graph, but it is much bigger.

**Tests**
Add `tests/testsuite/deps_count.rs` and register it in the testsuite's `main.rs`. Nothing there was checked.

Confidence: medium. I did not verify the `Resolve::deps` semantics, the `ResolveOpts` and `dry_run` behaviour of `resolve_ws`, whether `Workspace::members` includes only default members, the shell-completion or man-page registration, or the testsuite layout.