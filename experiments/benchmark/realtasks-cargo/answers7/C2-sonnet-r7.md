# Question

Explain what `cargo new foo` does at run time. From `main` (src/bin/cargo/main.rs), name each function on the way to the code that writes the new package's `Cargo.toml`, in call order, with the file:line of each call. Then say exactly what happens in two cases: the destination directory already exists, and the name is not a valid crate name (which function decides, and what error the user gets).

(Each answer was limited to 350 words.)

# Answer A

`cargo new foo` runs `get_name`, then `check_path` and `check_name`, then `mk`, which writes `Cargo.toml`. The call chain is below, followed by the two failure cases.

**Call chain**
1. `main` (src/bin/cargo/main.rs:26) calls `cli::main` at main.rs:62.
2. `cli::main` reaches `Exec::exec` at cli.rs:100.
3. `Exec::exec` calls the `new` subcommand's `exec` through a function value at cli.rs:494.
4. `commands::new::exec` builds the options with `args.new_options` at commands/new.rs:22. It then calls `ops::new` at new.rs:25.
5. `ops::cargo_new::new` (cargo_new.rs:404) runs these in order:
   - `get_name` at 406. It takes `--name`, or else the last path component (cargo_new.rs:98-115).
   - The "Creating … package" status line at 407-408.
   - The `path.exists()` check at 410.
   - `check_path` at 417.
   - `check_name` at 421.
   - `mk` at 432.
6. `mk` (cargo_new.rs:724) builds a `toml_edit::DocumentMut` at 747-749. It adds name, version and edition, then optional `publish`, `[dependencies]`, `[lib]` and `[[bin]]` (cargo_new.rs:750-782). It sets `manifest_path = path.join("Cargo.toml")` at 786, and `paths::write(&manifest_path, manifest.to_string())` writes it (cargo_new.rs:842).
7. `paths::write` ends in `std::fs::write` at crates/cargo-util/src/paths.rs:188.

Between those steps, `mk` also handles version control and workspace membership:
- `mk` calls `init_vcs` at 743 and `write_ignore_file` at 744, which create the VCS repository and `.gitignore`.
- If a parent workspace is found, it may rewrite that root manifest through `update_manifest_with_new_member` at 820.
- The `main.rs` or `lib.rs` source file is written later, in the same function.

**Case 1: destination already exists**
- `new` checks `path.exists()` at cargo_new.rs:410 before any file is touched, but after the "Creating" status line is printed.
- It then bails at 411 with: "destination `<path>` already exists\n\nUse `cargo init` to initialize the directory".
- Nothing is written, because `check_name` and `mk` are never reached.

**Case 2: invalid crate name**
- `check_name` decides (cargo_new.rs:119), called at 421 before `mk`.
- It calls `PackageName::new(name)` at 153. That runs `validate_package_name` and `validate_name` in crates/cargo-util-schemas/src/restricted_names.rs:47. That function rejects:
  - an empty name (restricted_names.rs:48);
  - a leading digit (restricted_names.rs:54);
  - a first character that is not an XID start or `_` (restricted_names.rs:64);
  - the same checks apply to later characters. I did not read that part.
- The error is `anyhow!("{err}{help}")` at 155. It is not wrapped by the "failed to create package" context at 432, since that context only covers `mk`.
- The help text adds "note: the directory name is used as the package name" and "help: to override the package name, pass `--name <pkgname>`" (cargo_new.rs:136-143), unless `--name` was given.
- It also suggests a `[[bin]]` fix for binary packages when the name is a valid crate name (cargo_new.rs:146-150).
- Further checks bail with their own messages:
  - Rust keywords at 159.
  - Cargo build-directory names for bins at 167.
  - `test` at 183.
  - Reserved Windows names at 199, on Windows only.
- Non-ASCII, non-kebab/snake case, std-library names and non-Windows reserved names only warn (cargo_new.rs:174, 190, 205, 213, 221).
- No directory or file is created in these cases.

Confidence: medium-high. I did not read `check_path`, `init_vcs`, the rest of `validate_name` beyond its first-character checks, or how `cli::main` formats the final "error:" output.

# Answer B

**Call chain (src/bin/cargo/main.rs to Cargo.toml):**
1. `main` (src/bin/cargo/main.rs:26) calls `cli::main` at main.rs:62.
2. `cli::main` calls `Exec::exec` at src/bin/cargo/cli.rs:100. This is the dispatch to the subcommand function; `fnreach` shows the call to `commands::new::exec` at cli.rs:494, made through a function value.
3. `commands::new::exec` (src/bin/cargo/commands/new.rs) builds the options with `args.new_options(gctx)?`, then calls `ops::new(&opts, gctx)` at new.rs:25.
4. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) calls, in order:
   - `get_name` at :406
   - `check_path` at :417
   - `check_name` at :421
   - `plan_new_source_file` at :427
   - `mk` at :432
5. `mk` (cargo_new.rs:724) reads the `cargo-new` config at :727 and finds a root manifest at :787. It writes the manifest with `paths::write(&manifest_path, manifest.to_string())` at :842. `manifest_path` is `path.join("Cargo.toml")` from :786.
6. `paths::write` calls `std::fs::write` at crates/cargo-util/src/paths.rs:188.
7. After the manifest, `mk` writes the source file at :878 and runs `Workspace::new` at :890.

**Case 1: destination already exists.**
- `new` prints the status line "Creating ... package" at :407, then checks `if path.exists()` at :410.
- It then calls `bail!` at :411 with: "destination `<path>` already exists\n\nUse `cargo init` to initialize the directory".
- This runs before `check_name` and `mk`, so nothing is written. Because the status line comes first, "Creating" is still printed.

**Case 2: invalid crate name.**
- `get_name` (:98) takes `--name` if given. Otherwise it uses the last path component (:103-107). It fails with "cannot auto-detect package name..." if there is no file name, or "non-unicode name" if it is not UTF-8 (:108-113).
- `check_name` (:119) decides validity. It is called at :421, so the destination-exists error comes first.
- `check_name` first calls `PackageName::new(name)` at :152-155, which errors on an empty name, a leading digit, or a first character that is not an XID start or `_`.
- That check ends up in `validate_package_name` / `validate_name` (crates/cargo-util-schemas/src/restricted_names.rs:36 and :44-70). A typical message is "invalid character `1` in package name: `1foo`, the name cannot start with a digit".
- The error is wrapped with `{err}{help}` (:153-154). The help text is the note "the directory name is used as the package name / pass `--name`" (:132-135), shown only when `--name` was not given. For a binary with a name that is a valid crate name, it adds a `[[bin]]` suggestion (:140-150).
- `check_name` then checks keywords (:158), conflicting artifact names (:165), Windows reserved names (:197) and non-ASCII names (:212). The first three are errors. I did not read :197-240 to see whether the non-ASCII check errors or only warns.
- The error propagates with `?` at :421 up to `cli::main`, so nothing is created.
- Errors from `mk` are wrapped as "failed to create package `<name>` at `<path>`" (:432), but name errors never reach that point.

Confidence: high on the call chain and the exists case. Medium on the exact wording of name errors. I did not verify the rest of `validate_name` (the invalid-character loop after line 70), the `NewOptions` construction (`new_options`), or how `cli::main` prints errors.

# Answer C

**Call chain for `cargo new foo`** (all paths under /c/lodbench/work/scip-cargo/src)
1. `main()` (bin/cargo/main.rs:26) builds a `GlobalContext` (main.rs:29). It then calls `cli::main(&mut gctx)` (main.rs:62), unless the fix-proxy-lock branch at main.rs:57 applies.
2. `cli::main` (bin/cargo/cli.rs:24) expands aliases (`expand_aliases`, cli.rs:~282). It resolves the command with `Exec::infer(cmd)` (cli.rs:90; the function is at cli.rs:479, and `new` is a builtin via `commands::builtin_exec`, cli.rs:480). It then calls `exec.exec(gctx, subcommand_args)` (cli.rs:100).
3. `Exec::exec` (cli.rs:490) matches `Builtin(exec)` and calls `exec(gctx, subcommand_args)`.
4. `commands::new::exec` (bin/cargo/commands/new.rs:22) builds options with `args.new_options(gctx)` (new.rs:23). It then calls `ops::new(&opts, gctx)` (new.rs:25). `ops::new` is re-exported from `cargo_new` (ops/mod.rs:16).
5. `ops::cargo_new::new` (ops/cargo_new.rs:404) runs, in order:
   - `get_name` (cargo_new.rs:406), which derives the name from the path or `--name`.
   - the "Creating ... package" status line (cargo_new.rs:407).
   - the `path.exists()` check (cargo_new.rs:410).
   - `check_path` (cargo_new.rs:417), which only warns.
   - `check_name` (cargo_new.rs:421).
   - `mk(gctx, &mkopts)` (cargo_new.rs:431), wrapped in `with_context` (cargo_new.rs:431-437).
6. `mk` (cargo_new.rs:724) ends with `paths::write(&manifest_path, manifest.to_string())` (cargo_new.rs:842). That call writes `Cargo.toml`.

**Case 1: destination already exists**
- `new()` checks `path.exists()` at cargo_new.rs:410, after printing "Creating binary (application) `foo` package" (cargo_new.rs:407-408) and before `check_name`.
- It bails with "destination `<path>` already exists\n\nUse `cargo init` to initialize the directory" (cargo_new.rs:411-415).
- Nothing is written to disk. The error goes up to `exit_with_error` (main.rs:66).

**Case 2: invalid crate name**
- `check_name` (cargo_new.rs:119) decides, called from cargo_new.rs:421.
- The basic validity test is `PackageName::new(name)` (cargo_new.rs:152). Its error is wrapped as `anyhow!("{err}{help}")` (cargo_new.rs:154-155).
- `help` is `bin_help()`. When `--name` was not given, it adds "note: the directory name is used as the package name" and "help: to override the package name, pass `--name <pkgname>`" (cargo_new.rs:125-130).
- The user therefore sees `error: <PackageName error text>` followed by that help.
- Further checks in `check_name`:
  - Keyword: bail at cargo_new.rs:158.
  - Conflicting artifact name: cargo_new.rs:165.
  - The name `test`: bail "invalid package name `test`: it conflicts with Rust's built-in test library" (cargo_new.rs:182-186).
  - Windows reserved name: cargo_new.rs:197.
  - Non-ascii name: cargo_new.rs:212.
  - `core`, `std`, `alloc` and similar names only get a warning, not an error (cargo_new.rs:188-192).
- `validate_crate_name` (cargo_new.rs:230) accepts only alphanumerics, `-` and `_`. It is a separate helper and I did not confirm it is called from `check_name` for this decision.
- Because `check_name` runs before `mk`, no files are created.

Confidence: medium-high. I did not verify:
- `PackageName::new` internals, or the exact text of its error.
- `get_name` (cargo_new.rs:98) or `new_options`.
- The body of `mk` before line 842 (VCS init, source files).
- The exact line of the `exec(gctx, ...)` call in `Exec::exec`.

# Answer D

Call chain for `cargo new foo` (paths under /c/lodbench/work/scip-cargo/src):

1. `main` (bin/cargo/main.rs:26) builds the `GlobalContext` (:29) and calls `cli::main(&mut gctx)` at :62.
2. `cli::main` (bin/cargo/cli.rs:24) parses args. It resolves the subcommand with `Exec::infer(cmd)?` (cli.rs:90). `infer` calls `commands::builtin_exec("new")` (cli.rs:480), and that maps "new" to `new::exec` (bin/cargo/commands/mod.rs:70). `cli::main` then calls `exec.exec(gctx, subcommand_args)` (cli.rs:100). The `Builtin` arm calls `exec(gctx, subcommand_args)` (cli.rs:494).
3. `commands::new::exec` (commands/new.rs:22) calls `args.new_options(gctx)?` (:23). That is defined at util/command_prelude.rs:897 and builds `NewOptions` through `NewOptions::new` (:902). It then calls `ops::new(&opts, gctx)?` (:25).
4. `ops::cargo_new::new` (ops/cargo_new.rs:404) calls, in order:
   - `get_name` (:406, defined :98)
   - the destination check (:411)
   - `check_path` (:416)
   - `check_name` (:420, defined :119)
   - `mk(gctx, &mkopts)` (:432, defined :724)
5. `mk` calls `init_vcs` (:742) and `write_ignore_file` (:744). It builds the manifest as a `toml_edit::DocumentMut` with package name, version and edition (:747-756). It may inherit workspace keys, found via `find_root_manifest_for_wd` (:787). It writes the file with `paths::write(&manifest_path, ...)` at :842. The source file is written later, at :878.

Case 1, destination already exists:
- `new` runs `if path.exists()` (:410) and bails with "destination `<path>` already exists\n\nUse `cargo init` to initialize the directory" (:411-415).
- The "Creating ... package" status line is already printed by then (:407-408).
- Nothing is written, because the check runs before `mk`.
- The error goes up to `main`, which calls `cargo::exit_with_error` (main.rs:65).
- This applies to an existing file or an empty directory alike, because only `path.exists()` is tested.

Case 2, invalid crate name:
- `get_name` (:98) takes the `--name` value, or the last component of the path. If there is no file name it errors with "cannot auto-detect package name ... use --name" (:103-106). If it is non-UTF-8 it errors with "non-unicode name" (:111-114).
- `check_name` (:119) decides validity. It calls `PackageName::new(name)` (:150) and returns that error plus help text. The help says the directory name is used and suggests `--name`; the `[[bin]]` rename hint is only added for a valid crate name (:129-146). `PackageName::new` is defined elsewhere and I did not read it.
- `check_name` also bails on:
  - a Rust keyword (:159)
  - a name conflicting with cargo's build directory names, when creating a bin (:167)
  - the name `test` (:183)
  - a Windows-reserved name, on Windows only (:199)
- It only warns, without failing, for:
  - non-ASCII names (:213)
  - uppercase names (:222)
  - std-library-like names such as `core` (:189)
  - a conflicting artifact name for a lib (:174)
  - a Windows-reserved name on non-Windows (:204)
- `validate_crate_name` (:230) allows alphanumerics, `-` and `_`. It is only used to decide whether to show the `[[bin]]` rename hint (:129), not to reject names.
- The error aborts before `mk`, so no files are written. The user sees the message printed by `exit_with_error`.

Confidence: high on the chain and error sites. I did not verify `PackageName::new` internals or `exit_with_error` formatting, and I did not run anything.
