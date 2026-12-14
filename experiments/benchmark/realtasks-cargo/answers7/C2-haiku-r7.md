# Question

Explain what `cargo new foo` does at run time. From `main` (src/bin/cargo/main.rs), name each function on the way to the code that writes the new package's `Cargo.toml`, in call order, with the file:line of each call. Then say exactly what happens in two cases: the destination directory already exists, and the name is not a valid crate name (which function decides, and what error the user gets).

(Each answer was limited to 350 words.)

# Answer A

Call chain for `cargo new foo` (all paths under C:/lodbench/work/scip-cargo):

1. `main()` src/bin/cargo/main.rs:26 calls `cli::main(&mut gctx)` at main.rs:62. An error returned from it goes to `exit_with_error` at main.rs:66.
2. `cli::main` src/bin/cargo/cli.rs:24 parses args, then calls `exec.exec(gctx, subcommand_args)` at cli.rs:100.
3. `Exec::exec` cli.rs:490 runs the Builtin arm and calls the resolved fn at cli.rs:494. The fn is `new::exec`, found by `builtin_exec` (src/bin/cargo/commands/mod.rs:49) via the match arm at mod.rs:70.
4. `commands::new::exec` src/bin/cargo/commands/new.rs:22 builds the options (line 23) and calls `ops::new(&opts, gctx)` at new.rs:25.
5. `ops::new` src/ops/cargo_new.rs:404 calls, in order: `get_name` (:406), `path.exists()` bail (:410), `check_path` (:417), `check_name` (:421), `mk` (:432).
6. `mk` cargo_new.rs:724 calls `init_vcs` (:743, defined :690, which creates the directory at :697 or :717), `write_ignore_file` (:744), builds the `toml_edit` manifest (:747-762), and writes it with `paths::write(&manifest_path, ...)` at :842.

Existing destination: `ops::new` prints the "Creating" status, then at cargo_new.rs:410-416 it bails with "destination `<path>` already exists / Use `cargo init` to initialize the directory". This check runs before name validation, so it fires even for an invalid name. Nothing is created or written, and the error is returned up the chain to main.rs:66.

Invalid name: `check_name` (cargo_new.rs:119) calls `PackageName::new(name)` at cargo_new.rs:153. That validator is in crates/cargo-util-schemas/src/manifest/mod.rs:1574-1577, which calls `validate_package_name` and `validate_name` in crates/cargo-util-schemas/src/restricted_names.rs:36-60. It produces messages such as "cannot be empty", "invalid character `c` in package name ...", or a leading-digit error. `check_name` appends a help line (name_help or bin_help) and returns it via `?`. Keyword, `test`, and Windows-reserved names are rejected by later `bail!`s in check_name (cargo_new.rs:158-211). The error goes up through `ops::new` to main.rs:66. Because `check_name` runs before `mk`, no directory and no Cargo.toml are created.

Confidence: high for the call chain and both error paths, since each call site was read directly. Not verified: the body of `new_options` (in command_prelude, not opened), the `Exec` dispatch branch at cli.rs:80-100 (I read only its tail), the exit code produced by `exit_with_error` (I did not open its definition), and the exact text of the restricted_names messages beyond the format strings.

# Answer B

Call chain for `cargo new foo`, in call order:
1. `main` at src/bin/cargo/main.rs:62 calls `cli::main`.
2. `cli::main` calls `Exec::exec` at src/bin/cargo/cli.rs:100.
3. `Exec::exec` dispatches through a function value to `commands::new::exec` at src/bin/cargo/cli.rs:494.
4. `commands::new::exec` calls `ops::new` (= `ops::cargo_new::new`) at src/bin/cargo/commands/new.rs:25.
5. `cargo_new::new` (src/ops/cargo_new.rs:404) runs, in order: `get_name` (406), a "Creating" status line (407), the existing-path check (410), `check_path` (417), `check_name` (421), then `mk` (432).
6. `mk` (src/ops/cargo_new.rs:724) builds the manifest and writes it with `paths::write(&manifest_path, ...)` at cargo_new.rs:842. `manifest_path` is `path.join("Cargo.toml")` at cargo_new.rs:786.

Destination already exists: `new` bails at cargo_new.rs:410-413 with "destination `foo` already exists ... Use `cargo init` to initialize the directory". The "Creating" line has already printed (407). Nothing is written. The error goes up through `?` to `main`, which exits via `exit_with_error` at src/bin/cargo/main.rs:66.

Invalid name: `get_name` returns `--name` if given, otherwise the directory's final component (cargo_new.rs:98-115). The decisive check is `PackageName::new(name)` at cargo_new.rs:153, whose error is turned into `anyhow!("{err}{help}")` at lines 153-156. The help text comes from `bin_help` (cargo_new.rs:136), which suggests `[[bin]]` naming only for names that pass `validate_crate_name` (cargo_new.rs:230). That function is only used for the help text, not for rejection. The error text itself is built in the `cargo-util-schemas` crate, which I did not read. The user sees it through `exit_with_error` (main.rs:66). Other rejections in `check_name`: keywords (cargo_new.rs:158-159) and `test` (182-183) bail. Windows-reserved names bail only on Windows (197-199). Uppercase, non-ASCII, and `core`/`std`/`alloc`/`proc_macro` are warnings only (174-226). A failure in `mk` is wrapped as "failed to create package `name` at `path`" (cargo_new.rs:432-437).

Confidence: medium. Not verified: the exact wording and full rules of `PackageName::new` (other crate); that `cli.rs:494` is the only route to `new::exec`, which fnreach reports via a function value; and that nothing else writes `Cargo.toml` before line 842 in `mk`. I did not build or run anything.

# Answer C

Call chain for `cargo new foo`, in call order (file:line of each call):
1. src/bin/cargo/main.rs:26 `main`, which calls `cli::main` at main.rs:62.
2. src/bin/cargo/cli.rs:100 `Exec::exec`, which dispatches to `commands::new::exec` at cli.rs:494.
3. src/bin/cargo/commands/new.rs:25 calls `ops::new(&opts, gctx)`, which is `ops::cargo_new::new` at src/ops/cargo_new.rs:404.
4. cargo_new.rs:432 calls `mk`, defined at cargo_new.rs:724.
5. cargo_new.rs:842 `paths::write(&manifest_path, manifest.to_string())` writes `Cargo.toml`. Before it, mk runs `init_vcs` (743) and `write_ignore_file` (744). After it, the source file is written at 878.

Order inside `new` before any write: get_name (406) and "Creating" status (407), then the existence check (410), `check_path` (417), `check_name` (421), then `mk`.

Case 1, destination exists: cargo_new.rs:410-415 bails with "destination `foo` already exists" plus "Use `cargo init` to initialize the directory". Nothing is created or written, and `mk` is never reached. The "Creating ... package" status line has already been printed at 407. The error propagates to main.rs:66 (`exit_with_error`) and the process exits non-zero.

Case 2, invalid name: `check_name` (cargo_new.rs:119) decides. Its first check is `PackageName::new(name)` at cargo_new.rs:153-156, which wraps the error from the other crate with a help note (the name-help text is built in bin_help, 133-152). Keyword names (158-164), `test` (182-188) and Windows reserved names on Windows (197-203) bail. Non-ASCII names, `core`/`std`, and non-snake_case names only warn (189-224). The user gets an error "invalid package name ..." printed through main.rs:66, and nothing is written, because the `?` at 421 returns before `mk`.

Confidence: medium-high. Not verified: the exact wording and rules of `PackageName::new` (it lives in cargo-util-schemas, which I did not read); the exact behaviour of `check_path` (cargo_new.rs:247), which I did not read; the exact error for a directory name that is non-unicode or has no file name (get_name, 98-116); and `exit_with_error`'s printed format.

# Answer D

Call chain for `cargo new foo`, in order:

1. src/bin/cargo/main.rs:26 `main` calls `cli::main(&mut gctx)` at main.rs:62.
2. src/bin/cargo/cli.rs:24 `main` runs the subcommand via `exec.exec(gctx, subcommand_args)` at cli.rs:100.
3. src/bin/cargo/cli.rs:490 `Commands::exec` calls the builtin fn pointer at cli.rs:494.
4. src/bin/cargo/commands/mod.rs:70 maps `"new" => new::exec`.
5. src/bin/cargo/commands/new.rs:22 `exec`: `args.new_options(gctx)` at new.rs:23, then `ops::new(&opts, gctx)` at new.rs:25.
6. src/ops/cargo_new.rs:404 `new`: `get_name` (cargo_new.rs:98, directory basename unless `--name`) at :406; "Creating" status at :407-408; directory check at :410; `check_path` at :417; `check_name` at :421; `mk` at :432.
7. src/ops/cargo_new.rs:724 `mk`: `init_vcs` at :743, `write_ignore_file` at :744, the `toml_edit` document built at :747-762, and `paths::write(&manifest_path, ...)` at :842 writes `Cargo.toml`.

Destination exists: `path.exists()` at cargo_new.rs:410 bails with "destination `<path>` already exists" plus a hint to use `cargo init` (:411-415). This runs before any file or directory is created. The error goes back up to main.rs:66 `exit_with_error`. It is true for a file at that path as well as a directory.

Invalid name: `check_name` (cargo_new.rs:119, called at :421) calls `PackageName::new(name)` at cargo_new.rs:153. That delegates to `validate_package_name` and `validate_name` in crates/cargo-util-schemas/src/restricted_names.rs:36-47, which reject an empty name, a leading digit, a first character that is not XID-start or `_`, and later characters that are not XID-continue or `-`. The error is the validation message with a help note appended by `bin_help` (cargo_new.rs:133-156). Rust keywords and `test` are rejected by separate `bail!`s at cargo_new.rs:158 and :182. Non-ASCII names and the std/core names only warn (:189, :212). The check runs before `mk`, so nothing is written, and the failing exit path is the same as above.

Not verified: the function that maps `"new"` to `new::exec` in commands/mod.rs (I read only the match arm); the exact rendering of `NameValidationError`; what `init_vcs` creates on disk before `Cargo.toml`.

Confidence: high for the call chain and both error paths, medium for the exact message text.
