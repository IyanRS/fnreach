Plan for `cargo deps-count`

Layout note: the library is under `src/` (not `src/cargo/`); the binary is `src/bin/cargo/`.

**Files to create**
1. `src/bin/cargo/commands/deps_count.rs` is the thin CLI layer. It has `pub fn cli() -> Command` and `pub fn exec(gctx: &mut GlobalContext, args: &ArgMatches) -> CliResult`.
2. `src/ops/cargo_deps_count.rs` holds the logic, for example `pub fn deps_count(ws: &Workspace<'_>, cli_features: &CliFeatures) -> CargoResult<Vec<(String, usize)>>`.

**Files to change**
- `src/bin/cargo/commands/mod.rs`:
  - Add `deps_count::cli(),` to `builtin()` (list at lines 3-45, e.g. next to `tree::cli()` at :37).
  - Add `"deps-count" => deps_count::exec,` to the match in `builtin_exec` (:49 onward; e.g. `"metadata" => metadata::exec` is at :69).
  - Add `pub mod deps_count;` to the module list (:110-127, e.g. `pub mod tree;` is at :127).
- `src/ops/mod.rs`: add `mod cargo_deps_count;` (the private mod list is around :63-66) and `pub use self::cargo_deps_count::deps_count;` (like `pub use self::cargo_pkgid::pkgid;` at :21).

**Declaration, registration and dispatch**
- A command is declared as `subcommand("name").about(...)` plus args. See `src/bin/cargo/commands/metadata.rs:5-26` and `pkgid.rs:5-15`. The `Command` list returned by `builtin()` is fed to clap at `src/bin/cargo/cli.rs:777`.
- `list_commands` (`src/bin/cargo/main.rs:184`) and `cli.rs:836` also iterate `builtin()`, so the command shows up in `cargo --list` automatically.
- Dispatch:
  - `Exec::infer` (`cli.rs:286-290`) calls `commands::builtin_exec(cmd)` and wraps the result as `Self::Builtin`.
  - `Exec::exec` (`cli.rs:477-492`) calls `exec(gctx, subcommand_args)`.
  - The call site is `cli.rs:90-100`.
  - `expand_aliases` (`cli.rs:280-287`) also uses `builtin_exec`, so builtins take precedence over aliases.

**Functions and types to reuse**
- Load the workspace with `args.workspace(gctx)?` (`src/util/command_prelude.rs:627`; used in `metadata.rs:29`). Add `.arg_manifest_path()` and `.arg_features()` in `cli()` as `metadata.rs` does.
- Get features with `args.cli_features()?` (`metadata.rs:40`).
- Iterate members with `Workspace::members()` (`src/workspace/workspace.rs:628`).
- Resolve with `ops::resolve_ws_with_opts` (`src/ops/resolve.rs:152-161`). Parameters:
  - `RustcTargetData::new(ws, &requested_kinds)`, as at `src/ops/cargo_tree/mod.rs:151`.
  - `&specs`, from `Packages::All(Vec::new()).to_package_id_specs(ws)?` (used at `resolve.rs:163`; `Packages` is also used at `cargo_tree/mod.rs:152`).
  - `HasDevUnits`, `ForceAllTargets` and `dry_run=false` (`cargo_tree/mod.rs:157-176`).
- It returns `WorkspaceResolve` (`resolve.rs:96-109`). Use `.targeted_resolve` (a `Resolve`).
- Count with `Resolve::deps(pkg)` (`src/resolver/resolve.rs:327`) and `Resolve::iter()` (:319). Do a DFS from each member's `package_id()`, keep a `HashSet<PackageId>`, and report its size. Decide whether to subtract the member itself.
- Print with `drop_println!(ws.gctx(), ...)` (imported at `cargo_tree/mod.rs:12`, used at :353). Use `gctx.shell().print_json` only if you want JSON (`metadata.rs:56`).

**Closest model**
- Copy `src/bin/cargo/commands/metadata.rs` (59 lines) for the CLI shape. It builds the workspace, builds an options struct, calls one `ops::` function and prints.
- Copy the resolve and print flow from `src/ops/cargo_tree/mod.rs:143-176` for the ops body. `commands/tree.rs` (`exec` at :140, `build_and_print` call at :263) is the heavier version of the same pattern.

Confidence: medium. I did not verify the following:
- Whether `src/ops/mod.rs` actually has `mod`/`pub use` lines at exactly those positions. I only saw the grep hits.
- The exact parameter types needed to build `RustcTargetData` and `requested_kinds`. I did not read `cargo_tree/mod.rs:143-166` in full.
- Whether `Resolve::deps` includes dev-dependencies or build-dependencies for the chosen `HasDevUnits`.
- Whether the repo needs registration in docs, completions or man pages (`cargo --list` snapshot tests, `src/doc`).