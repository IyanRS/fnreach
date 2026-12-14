# Question

Explain what `cargo new foo` does at run time. From `main` (src/bin/cargo/main.rs), name each function on the way to the code that writes the new package's `Cargo.toml`, in call order, with the file:line of each call. Then say exactly what happens in two cases: the destination directory already exists, and the name is not a valid crate name (which function decides, and what error the user gets).

(Each answer was limited to 350 words.)

# Answer A

Call chain for `cargo new foo`, in call order:
1. `main` (src/bin/cargo/main.rs:26) calls `cli::main` at main.rs:62.
2. `cli::main` calls `Exec::exec` at src/bin/cargo/cli.rs:100.
3. `Exec::exec` calls `commands::new::exec` at cli.rs:494. This is a call through a function value.
4. `commands::new::exec` calls `ops::new(&opts, gctx)` at src/bin/cargo/commands/new.rs:25.
5. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) calls, in this order:
   - `get_name` at :406.
   - the "Creating" status line at :408.
   - the `path.exists()` check at :410.
   - `check_path` at :417.
   - `check_name` at :421.
   - `mk` at :432.
6. `mk` (cargo_new.rs:724) makes the manifest path `path.join("Cargo.toml")` at :786. It then calls `paths::write(&manifest_path, manifest.to_string())` at :842, which writes `Cargo.toml`.
   - `mk` also writes the ignore file and runs `init_vcs` at :743-744. It writes the source file at :878.
   - Before `Cargo.toml` is written, `mk` may add `foo` to a parent workspace (calls at :793-820). I did not read that code.

Case 1, the destination already exists:
- `new` checks `path.exists()` at cargo_new.rs:410, before `check_name` and before `mk`. Nothing is written.
- It fails with `bail!` (:411): "destination `<path>` already exists\n\nUse `cargo init` to initialize the directory".
- The "Creating ... package" status line has already printed (:407-408).

Case 2, an invalid crate name:
- `new` calls `check_name` (defined at :119) at :421. It runs before `mk`, so nothing is written.
- `get_name` (:98) only picks the name. It uses `--name` if given. Otherwise it uses the directory's file name, and errors if the path has no file name or the name is not unicode (:103-114).
- `check_name` decides validity through `PackageName::new(name)` at :153. On error it returns `"{err}{help}"`. `{err}` is the message built by `PackageName`, which lives in another crate. `{help}` comes from `bin_help()`:
  - it adds a note that the directory name is the package name, plus a `--name` hint (:127-131);
  - if the name is not valid and the package is a binary, it also adds the `[[bin]]` hint. The text of that hint is at :137-147.
- The same function then rejects these names:
  - Rust keywords, at :158-163.
  - Cargo build-directory names, which are an error for a bin and only a warning for a lib (:165-182).
  - `test` (:183-188).
  - Windows reserved names, which are an error only on Windows and a warning elsewhere (:198-211).
- It only warns, without failing, for names like `core` and `std`, non-ASCII names and non-lowercase names (:189-224).
- `validate_crate_name` (:230) is a helper inside `bin_help` (:136). It only decides whether the `[[bin]]` hint is shown. It is not the validity gate.
- After the error, `new` does not wrap it. The `with_context` "failed to create package `{}` at `{}`" is on the `mk` call only (:432).

Confidence: medium-high. I did not read `PackageName::new`, so I have not verified the exact wording or the rules of its error. I also did not read `check_path` (:247) or the workspace-member code in `mk`.

# Answer B

**Call chain for `cargo new foo`, in call order**
1. `main` (src/bin/cargo/main.rs:26) calls `cli::main` at main.rs:62.
2. `cli::main` calls `Exec::exec` at src/bin/cargo/cli.rs:100.
3. `Exec::exec` runs `Self::Builtin(exec)` and calls the stored function pointer at cli.rs:494. For `new` that pointer is `commands::new::exec`.
4. `commands::new::exec` (src/bin/cargo/commands/new.rs:22) calls `args.new_options(gctx)` at new.rs:23 to build the `NewOptions`. It then calls `ops::new` at new.rs:25.
5. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) does these steps:
   - `get_name` at 406.
   - Prints the "Creating" status at 407-408.
   - Checks `path.exists()` at 410.
   - `check_path` at 417.
   - `check_name` at 421.
   - `mk` at 432.
6. `mk` (cargo_new.rs:724) builds the manifest text. Its `[lib]` and `[[bin]]` handling is at 746-786, and `manifest_path` is set at 786.
7. `paths::write(&manifest_path, manifest.to_string())` at cargo_new.rs:841 writes `Cargo.toml`. `paths::write` is at crates/cargo-util/src/paths.rs:186, and its `std::fs::write` is at paths.rs:188.

**Case 1: the destination already exists**
- `new` checks `path.exists()` at cargo_new.rs:410 before `check_name` and `mk`, so nothing is written.
- It returns `anyhow::bail!` at 411-415: "destination `<path>` already exists\n\nUse `cargo init` to initialize the directory".
- The "Creating binary (application) `foo` package" status line has already been printed (407-408).

**Case 2: invalid crate name**
- `get_name` (cargo_new.rs:98) takes `--name` if given (99-100). Otherwise it takes the last component of the path (104). It errors only if the path has no file name (105-109) or the name is not UTF-8 (112-117). It does not validate the name.
- `check_name` (cargo_new.rs:119) decides, and `new` calls it at 421. It runs `PackageName::new(name)` at 154 and maps the error to `"{err}{help}"` at 155-156.
- `PackageName::new` is in another crate, and I did not read it.
- The `help` text comes from `bin_help()`. It always includes the note "the directory name is used as the package name" plus "to override the package name, pass `--name <pkgname>`". Those two lines are left out when `--name` was given (`show_name_help` is false, so `name_help` is empty), per 123-130 and 421.
- It adds a "to name the binary" suggestion only when `has_bin` is true and `validate_crate_name(name)` passes (136, 230).
- Keywords are rejected separately at 158-163: "invalid package name `X`: it is a Rust keyword".
- Names that clash with cargo's build directories, such as `deps` or `examples`, are rejected at 166-171 for a binary. For a library it only warns, at about 175 onward.
- Since `check_name` runs before `mk`, no directory or file is created. The user gets the error through `?` back up to `main`. I did not read the `mk` error context (432-438), which only wraps errors from `mk`.

Confidence: high on the call chain and the exists check, medium on the exact `PackageName::new` message text. I did not read `PackageName::new`, `validate_crate_name`, `new_options`, or how `main` prints the error.

# Answer C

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

# Answer D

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
