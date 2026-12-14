# Question

Explain what `cargo new foo` does at run time. From `main` (src/bin/cargo/main.rs), name each function on the way to the code that writes the new package's `Cargo.toml`, in call order, with the file:line of each call. Then say exactly what happens in two cases: the destination directory already exists, and the name is not a valid crate name (which function decides, and what error the user gets).

(Each answer was limited to 350 words.)

# Answer A

`cargo new foo`, from `main` to the manifest write:

1. `main` (src/bin/cargo/main.rs:26) calls `setup_logger` (:27) and `GlobalContext::default` (:29), then `cli::main` (:62).
2. `cli::main` calls `Exec::exec` (src/bin/cargo/cli.rs:100), which dispatches the builtin `new` subcommand through a function value to `commands::new::exec` (src/bin/cargo/cli.rs:494).
3. `commands::new::exec` builds the options and calls `ops::new` at src/bin/cargo/commands/new.rs:25.
4. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) runs, in order: `get_name` (:406), prints "Creating" (:407), the existence check (:410-412), `check_path` (:417), `NewProjectKind::is_bin` (:419), `check_name` (:421), `plan_new_source_file` (:427), then `mk` (:432).
5. `mk` (src/ops/cargo_new.rs:724) writes the manifest at src/ops/cargo_new.rs:842 with `paths::write(&manifest_path, ...)`. Source files and the rest of `mk` come after that.

Destination already exists: `new` prints the "Creating `foo` package" status first (src/ops/cargo_new.rs:407), then `path.exists()` at :410 bails with "destination `foo` already exists" plus a hint to use `cargo init` (:411-414). Nothing is created. `main` prints the error via `exit_with_error` (src/bin/cargo/main.rs:66) and the process exits non-zero.

Invalid name: `get_name` (:98) only fails when the directory name cannot be read or is not Unicode (:104, :111). The name is checked in `check_name` (src/ops/cargo_new.rs:119). Its first check is `PackageName::new(name)` (:153), and on failure it returns `"{err}{help}"` (:155). The `{err}` text comes from `cargo_util_schemas` (crates/cargo-util-schemas/src/manifest/mod.rs:1576), which I did not read. The help text is only added when the binary-name suggestion applies (:131). The keyword, `test`, Windows-reserved and standard-library checks (:158-221) run only after the name passes `PackageName::new`. The user sees the error and no directory is created, because `mk` is never reached.

Confidence: medium-high. Not verified: the exact error wording from cargo-util-schemas, the exit code `exit_with_error` uses (src/lib.rs:182), and how the path argument is resolved before `path.exists()` (I took `opts.path` as given).

# Answer B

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

# Answer C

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

# Answer D

Call chain for `cargo new foo`, from main to the Cargo.toml write:

1. `main` (src/bin/cargo/main.rs:62) calls `bin_cargo::cli::main` in the else branch of the proxy-lock check.
2. `cli::main` calls `Exec::exec` (src/bin/cargo/cli.rs:100).
3. `Exec::exec` calls `commands::new::exec` through a function value (src/bin/cargo/cli.rs:494).
4. `commands::new::exec` calls `ops::cargo_new::new` (src/bin/cargo/commands/new.rs:25).
5. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) calls, in order: `get_name` (406), a "Creating" status (407), then the existence check (411), `check_path` (417), `check_name` (421), and `mk` (432).
6. `mk` (src/ops/cargo_new.rs:724) calls `init_vcs` (743) and `write_ignore_file` (744), builds the manifest, and writes `Cargo.toml` at src/ops/cargo_new.rs:842 with `paths::write`, which wraps `std::fs::write` (crates/cargo-util/src/paths.rs:188).

Destination already exists: `new` checks `path.exists()` at src/ops/cargo_new.rs:410-411 and bails with "destination `foo` already exists. Use `cargo init` to initialize the directory". This runs after the "Creating" status line has already printed, and before any name check. Nothing is created.

Invalid crate name: `check_name` (src/ops/cargo_new.rs:119) decides. It calls `PackageName::new` at line 153, which calls `restricted_names::validate_package_name` (crates/cargo-util-schemas/src/manifest/mod.rs:1576). On failure, line 155 returns `anyhow!("{err}{help}")`, where `err` is the validation error and `help` is extra text. Keyword names fail separately at line 159, with "it is a Rust keyword". Non-snake-case, non-ASCII and similar cases are warnings only (lines 190-221), not errors. The error propagates through `?` at line 421, so `Cargo.toml` is never written and no directory is created, because `check_name` runs before `mk`.

Confidence: high for the call chain and the two failure paths.

Not verified: the exact wording of the validation error from cargo-util-schemas and the condition on the extra help text (lines 125-150); whether `init_vcs` creates the directory itself (`paths::write` at line 842 is the first explicit write of Cargo.toml, and I did not check how the directory comes to exist); and the error text when a name is valid but the Windows-reserved check fails (lines 197-205 are either an error or a warning depending on platform).
