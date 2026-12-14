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

Call chain for `cargo new foo`, from main to the Cargo.toml write:

1. `main` at src/bin/cargo/main.rs:26 calls `cli::main` at src/bin/cargo/main.rs:62.
2. `cli::main` calls `Exec::exec` at src/bin/cargo/cli.rs:100 (the non-`--list` branch).
3. `Exec::exec` dispatches `Self::Builtin(exec)` at src/bin/cargo/cli.rs:494. The `new` subcommand was selected earlier via `builtin_exec` (src/bin/cargo/commands/mod.rs:70), which yields `commands::new::exec` as a function value.
4. `commands::new::exec` calls `ops::new` at src/bin/cargo/commands/new.rs:25.
5. `ops::new` (src/ops/cargo_new.rs:404) prints "Creating" at 407, then runs the checks below, then calls `mk` at src/ops/cargo_new.rs:432.
6. `mk` (src/ops/cargo_new.rs:724) runs `init_vcs` (743) and `write_ignore_file` (744), builds the manifest in memory, then calls `cargo_util::paths::write(&manifest_path)` at src/ops/cargo_new.rs:842, which calls `std::fs::write` at crates/cargo-util/src/paths.rs:188. This is the Cargo.toml write.

Case 1, destination exists: `ops::new` checks `path.exists()` at src/ops/cargo_new.rs:410 and bails at 411-415 with "destination `foo` already exists" plus a hint to use `cargo init`. Nothing is written. The "Creating" status line has already been printed at 407, so the user sees it before the error. The `exists()` test covers any existing path, file or directory.

Case 2, invalid name: `get_name` (src/ops/cargo_new.rs:98) takes the name from `--name` or the final path component. `check_name` (src/ops/cargo_new.rs:119) decides. `PackageName::new(name)` at src/ops/cargo_new.rs:153 rejects it, and the error is the package-name error text plus a help note (the `bin_help` closure, which suggests a `[[bin]]` fix when the name is a valid crate name but the package is a binary). Keywords are rejected at 158. Other reserved names are errors or warnings in 158-229. `check_name` runs before `mk`, so no files are written. The error is returned through `?`, so the user sees the message and cargo exits non-zero (exit handling in src/lib.rs:182).

Confidence: high for the call chain and the exists check. Medium for the invalid-name path.
Not verified: the exact text of the `PackageName::new` error, which is defined outside this crate; how the exit status is set in the error path beyond src/lib.rs:182; whether `cli.rs` lines 90 and 100 pick the `new` arm in every case (only the non-`--list` branch was checked).

# Answer C

Call chain for `cargo new foo` (paths relative to the repo root):

1. `bin_cargo::main` src/bin/cargo/main.rs:26 calls `cli::main` at main.rs:62.
2. `cli::main` reaches `Exec::exec` at src/bin/cargo/cli.rs:100.
3. `Exec::exec` calls `commands::new::exec` at src/bin/cargo/cli.rs:494 (through a function value, the match arm `"new" => new::exec` at src/bin/cargo/commands/mod.rs:70).
4. `commands::new::exec` (src/bin/cargo/commands/new.rs:22) parses args with `new_options` (new.rs:23), then calls `ops::new(&opts, gctx)` at new.rs:25.
5. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) runs `get_name` (406), `check_path` (417), `check_name` (421), `mk` (432).
6. `mk` (src/ops/cargo_new.rs:724) creates the directory in `init_vcs` (about 717) and writes `Cargo.toml` with `paths::write(&manifest_path, ...)` at cargo_new.rs:842.

Destination already exists: `new` (cargo_new.rs:410-415) prints "Creating ... package" first, then bails with "destination `<path>` already exists / Use `cargo init` to initialize the directory". Nothing is written. The check runs before name validation.

Invalid name: `check_name` (cargo_new.rs:119, called at 421) calls `PackageName::new` (cargo_new.rs:153), which calls `restricted_names::validate_package_name` (crates/cargo-util-schemas/src/restricted_names.rs:36) and `validate_name` on each `::` part. The error is returned with a help note appended (cargo_new.rs:155). The user sees an error and no directory or Cargo.toml is created. Keyword, `test`, and Windows-reserved names are checked after this point. Some names only produce warnings (for example `core`, `std`, non-ASCII, or uppercase names).

Things I did not verify: the exact wording of the name error; the full intermediate hops between `cli::main` and `Exec::exec`; whether the error from `mk` after the directory is created would leave a partial directory; and the exact `init_vcs` create_dir_all line. The graph does not include `src/cargo/ops/cargo_new.rs`, so I read `src/ops/cargo_new.rs` directly.

Confidence: high for the call chain and the order of the two checks; medium for the exact error text and the directory-creation detail.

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
