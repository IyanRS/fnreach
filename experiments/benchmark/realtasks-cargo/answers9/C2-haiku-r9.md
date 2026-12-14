# Question

Explain what `cargo new foo` does at run time. From `main` (src/bin/cargo/main.rs), name each function on the way to the code that writes the new package's `Cargo.toml`, in call order, with the file:line of each call. Then say exactly what happens in two cases: the destination directory already exists, and the name is not a valid crate name (which function decides, and what error the user gets).

(Each answer was limited to 350 words.)

# Answer A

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

# Answer B

Call chain for `cargo new foo`, from main to the manifest write:

1. `main` src/bin/cargo/main.rs:26
2. `cli::main` called at src/bin/cargo/main.rs:62
3. `Exec::exec` called at src/bin/cargo/cli.rs:100
4. `commands::new::exec` called at src/bin/cargo/cli.rs:494 (called as a function value)
5. `ops::cargo_new::new` called at src/bin/cargo/commands/new.rs:25
6. `mk` called at src/ops/cargo_new.rs:432 (inside `new`)
7. Manifest written at src/ops/cargo_new.rs:842 (`paths::write(&manifest_path, ...)`, which ends in fs::write at crates/cargo-util/src/paths.rs:188)

`new` (src/ops/cargo_new.rs:404) runs in this order: `get_name` (406), prints "Creating" (407), existence check (410), `check_path` (417), `check_name` (421), `plan_new_source_file` (427), `mk` (432).

Destination already exists: `new` bails at src/ops/cargo_new.rs:410-414 with "destination `foo` already exists" plus a hint to use `cargo init`. Nothing is created. This check runs before the name check, so an existing directory with an invalid name also gets this error.

Invalid name: `check_name` (src/ops/cargo_new.rs:119) calls `PackageName::new` (line 153), which validates through `validate_name` in crates/cargo-util-schemas/src/restricted_names.rs:47. On failure, `check_name` returns an error at line 153-157 ("invalid package name ..."), with a `[[bin]]` help note when `--name` was not given and the name is a valid crate name. Keywords (line ~164), `test`, and conflicting names are rejected the same way. Windows reserved names are rejected only on Windows. Non-ASCII and uppercase names only produce warnings. `new` returns before `mk`, so no directory or Cargo.toml is written. The error reaches the user through `?` at commands/new.rs:25 and `exit_with_error` at src/bin/cargo/main.rs:66.

Confidence: medium-high. Not verified: the exact text of the restricted_names error kinds (I read only the start of `validate_name`), and what `cli::main` does before dispatching to `new::exec` (I did not check the argument parsing that picks the subcommand).

# Answer C

Call chain for `cargo new foo`, from main to the Cargo.toml write:

1. `main` at src/bin/cargo/main.rs:26, which calls `cli::main` at main.rs:62.
2. `cli::main` calls `Exec::exec` at src/bin/cargo/cli.rs:100.
3. `Exec::exec` calls `commands::new::exec` at src/bin/cargo/cli.rs:494.
4. `commands::new::exec` calls `ops::cargo_new::new` at src/bin/cargo/commands/new.rs:25.
5. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) runs, in order: `get_name` (406), the "Creating" status (407-408), the existence check (410), `check_path` (417), `check_name` (421), then `mk` (432).
6. `mk` (src/ops/cargo_new.rs:724) calls `init_vcs` (743), which creates the directory (697 or 717), then `write_ignore_file` (744), then builds the manifest and writes it with `paths::write(&manifest_path, ...)` at 842.

Destination already exists: `new` checks `path.exists()` at 410 and bails at 411 with "destination `foo` already exists ... Use `cargo init` to initialize the directory". This runs before `check_name` and before `mk`, so nothing is created or written. The "Creating ... package" line has already printed. The error propagates to `main`, where the `match result: Err(e)` arm calls `exit_with_error` (src/bin/cargo/main.rs:66), and the process exits non-zero. Any existing path counts, not only a non-empty directory.

Invalid name: the name comes from the directory's last component (`get_name`, 98-116) unless `--name` is given. `check_name` (src/ops/cargo_new.rs:119) runs `PackageName::new` and maps its error at line 155 into an anyhow error with a help line appended. The error text ("invalid character ... in package name", from crates/cargo-util-schemas/src/restricted_names.rs:14-17) is printed through the same `exit_with_error` path. Keywords and `test` fail at 158 and in the same function, and reserved Windows names fail on Windows. Non-ASCII names and names that are not lowercase only warn. Because `check_name` runs before `mk`, no directory is created.

Confidence: medium. I did not verify the exact wording of the PackageName::new error or where its constructor is defined. I did not check how the error is rendered on screen beyond `exit_with_error`. I did not trace the write_ignore_file or init_vcs internals beyond the lines cited, and I did not confirm that the directory is created on every VCS path.

# Answer D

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
