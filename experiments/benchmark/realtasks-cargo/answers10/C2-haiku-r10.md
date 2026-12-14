# Question

Explain what `cargo new foo` does at run time. From `main` (src/bin/cargo/main.rs), name each function on the way to the code that writes the new package's `Cargo.toml`, in call order, with the file:line of each call. Then say exactly what happens in two cases: the destination directory already exists, and the name is not a valid crate name (which function decides, and what error the user gets).

(Each answer was limited to 350 words.)

# Answer A

Call chain for `cargo new foo` (paths relative to /c/lodbench/work/scip-cargo):

1. main() at src/bin/cargo/main.rs:62 calls `cli::main(&mut gctx)`.
2. The command is dispatched at src/bin/cargo/cli.rs:100 (`exec.exec(gctx, subcommand_args)`), into `Exec::exec` at cli.rs:490, which calls the builtin at cli.rs:494. The builtin is mapped to `new::exec` in src/bin/cargo/commands/mod.rs:70.
3. `commands::new::exec` (src/bin/cargo/commands/new.rs:22) parses options at line 23, then calls `ops::new(&opts, gctx)` at line 25.
4. `ops::cargo_new::new` (src/ops/cargo_new.rs:404):
   - 406 `get_name`: the name is the directory's file name unless `--name` is given.
   - 407 prints the "Creating" status.
   - 410-411 exists check (below).
   - 417 `check_path` (warning only).
   - 421 `check_name` (name validation, below).
   - 427 `plan_new_source_file`.
   - 432 `mk`, wrapped with "failed to create package".
5. `mk` (src/ops/cargo_new.rs:724): 743 `init_vcs` (git init, which creates the directory), 744 `write_ignore_file`, then the manifest is built in memory (746-784), 786 sets `manifest_path = <dir>/Cargo.toml`, and 842 `paths::write(&manifest_path, ...)` writes Cargo.toml.

Destination already exists: 410 `path.exists()` is true, so 411 bails with "destination `foo` already exists / Use `cargo init` to initialize the directory". This happens before any file is created. The "Creating" line from 407 is printed first, and the error is not wrapped in "failed to create package".

Invalid name: `check_name` (cargo_new.rs:119) calls `PackageName::new(name)` at line 153. That validates through `validate_package_name` (crates/cargo-util-schemas/src/manifest/mod.rs:1577) and `validate_name` (crates/cargo-util-schemas/src/restricted_names.rs:36-50). The error is "invalid character `ch` in package name: `name`, reason", plus a help note from `bin_help` (cargo_new.rs:136-152) when the name is otherwise valid for a binary. Keywords, `test` and conflicting names are checked afterwards at lines 159-199. The error returns through `?` at line 421 before `mk`, so no directory or Cargo.toml is written. Cargo exits with an error.

Confidence: medium-high.
Not verified: whether `init_vcs` creates the directory in every case, including `--vcs none`; the exact formatting of the printed error (I read the message templates, not the output); the bail messages at cargo_new.rs:159-199 beyond their first lines; and the path where the Cargo.toml write fails. I did not run the binary.

# Answer B

Call chain from main to the Cargo.toml write (all in /c/lodbench/work/scip-cargo):

1. src/bin/cargo/main.rs:26 `main` calls `bin_cargo::cli::main` at main.rs:62
2. src/bin/cargo/cli.rs:100 `Exec::exec`
3. src/bin/cargo/cli.rs:494 `commands::new::exec`
4. src/bin/cargo/commands/new.rs:25 `ops::cargo_new::new` (defined src/ops/cargo_new.rs:404)
5. src/ops/cargo_new.rs:432 `mk` (defined :724). mk calls `init_vcs` (:743) and `write_ignore_file` (:744), then builds the manifest (:746-841) and writes `Cargo.toml` at src/ops/cargo_new.rs:842 `paths::write(&manifest_path, ...)`.

Any Err returned up this chain is printed by `exit_with_error` in the `match result: Err(e)` arm at src/bin/cargo/main.rs:66.

Destination already exists: `new` checks `path.exists()` at src/ops/cargo_new.rs:410 and bails at :411 with "destination `<path>` already exists / Use `cargo init` to initialize the directory". This runs before check_path (:417), check_name (:421) and mk (:432), so nothing is written. The "Creating `<kind> <name>` package" status line (:407) is printed before the check. (The `Cargo.toml` existence check at :465 belongs to `init`, not `new`.)

Invalid name: the name comes from `get_name` (src/ops/cargo_new.rs:98), which only fails when the path has no file name or it is not Unicode. The name is validated in `check_name` (src/ops/cargo_new.rs:119, called at :421). Its first check is `PackageName::new` (crates/cargo-util-schemas/src/manifest/mod.rs:1576), whose error is wrapped at src/ops/cargo_new.rs:153-155 as `"{err}{help}"`. The help text suggests `--name` when the name came from the directory, and a `[[bin]]` fix when the package has a binary and the name passes `validate_crate_name` (:230). Rust keywords (:159), `test` (:183) and Windows reserved names (:199, Windows only) also bail. Non-ASCII, `core`/`std`-style, and non-snake-case names only warn (:174, :190, :205, :213, :221). An invalid name therefore prints "Creating", then the error, and exits; mk is never reached and no directory is created.

Confidence: medium-high.

Not verified: the body of `check_path` (:247, which only warns about PATH-separator characters); the exact directory creation inside `init_vcs` (create_dir_all at :697 and :717); `paths::write`; how `exit_with_error` formats the message; and the full character rules in crates/cargo-util-schemas/src/restricted_names.rs (only the empty-name and leading-digit errors, at :49 and :56, were shown). I also did not check whether the user sees the error with a different prefix.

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

# Answer E

Call chain for `cargo new foo`, from main to the manifest write:

1. `main` (src/bin/cargo/main.rs:26) calls `cli::main` at main.rs:62.
2. `cli::main` (src/bin/cargo/cli.rs:24) calls `Exec::exec` at cli.rs:100.
3. `Exec::exec` dispatches through a function value to `commands::new::exec` (cli.rs:494; the map is src/bin/cargo/commands/mod.rs:70).
4. `commands::new::exec` calls `ops::cargo_new::new` at src/bin/cargo/commands/new.rs:25.
5. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) prints "Creating", checks the directory, calls `check_name` (421), then `mk` (432).
6. `mk` (cargo_new.rs:724) builds the path `Cargo.toml` at 786 and writes it with `paths::write` at 842 (helper at crates/cargo-util/src/paths.rs:186).

Destination already exists: `new` checks `path.exists()` at cargo_new.rs:410 and bails at 411 with "destination `<path>` already exists" plus "Use `cargo init` to initialize the directory". This runs before `check_name` and before `mk`, so nothing is written. The "Creating ... package" status line is printed first (407). Note that `exists()` is true for a file too, so the same error applies.

Invalid name: the name is the directory's file name unless `--name` is given (`get_name`, cargo_new.rs:98). `check_name` (cargo_new.rs:119, called at 421) runs `PackageName::new`, which calls `validate_package_name` and `validate_name` (crates/cargo-util-schemas/src/restricted_names.rs:36-65; manifest/mod.rs:1576). A bad name gets an error of the form "{err}" plus a help note, and `check_name` returns it. Keywords, `test`, and Windows-reserved names are rejected by explicit bails in `check_name`. Some names (std, core, non-ASCII, uppercase) only produce warnings. The error reaches the user through `?` up to `main`, which calls `exit_with_error` (main.rs:66). `mk` never runs, so no files are created. The directory-exists check is reached first, so an existing directory with a bad name gets the "already exists" error.

Confidence: high for the call chain and the ordering of the checks; medium for the exact error text.

Not verified: the process exit code from `exit_with_error` (lib.rs:182 area); the exact wording of the `NameValidationError` message; the `PackageName::new` line inside `check_name`; whether `paths::write` creates the parent directory or does anything else first; the output of `Shell::status`.
