# Question

Explain what `cargo new foo` does at run time. From `main` (src/bin/cargo/main.rs), name each function on the way to the code that writes the new package's `Cargo.toml`, in call order, with the file:line of each call. Then say exactly what happens in two cases: the destination directory already exists, and the name is not a valid crate name (which function decides, and what error the user gets).

(Each answer was limited to 350 words.)

# Answer A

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

# Answer B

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

# Answer C

**Call chain for `cargo new foo`** (each step is the call site):
1. `main` (src/bin/cargo/main.rs:26) calls `cli::main` at main.rs:62.
2. `cli::main` calls `Exec::exec` at src/bin/cargo/cli.rs:100.
3. `Exec::exec` calls `commands::new::exec` at cli.rs:494. This call goes through a function value, so it is a dispatch table rather than a direct call.
4. `commands::new::exec` builds the options with `args.new_options(gctx)` at src/bin/cargo/commands/new.rs:21, then calls `ops::new` at new.rs:23. fnreach printed the call to `ops::cargo_new::new` at new.rs:25, so one of the two line numbers is off. I didn't check which.
5. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) runs these steps in order:
   - `get_name` at :406
   - the "Creating" status message at :407-408
   - the `path.exists()` check at :410
   - `check_path` at :417
   - `check_name` at :421
   - `mk` at :432
6. `mk` (cargo_new.rs:724) writes the manifest with `paths::write(&manifest_path, manifest.to_string())` at cargo_new.rs:842. `manifest_path` is `path.join("Cargo.toml")` (:786). This is the call that writes the new package's `Cargo.toml`.
   - It then writes the source files at :878.
   - The `write_atomic` at :991 is not this one. It edits the root workspace manifest to add the new package as a member.

**Case 1: the destination already exists.** The check is `if path.exists()` at cargo_new.rs:410. It runs after the "Creating ... package" status line (:407-408) has already been printed. It exits with `bail!` at :411-415 and writes no files. The error is:
`destination `<path>` already exists` followed by `Use `cargo init` to initialize the directory`.

**Case 2: invalid crate name.**
- `get_name` (:98) takes `--name` if given. Otherwise it takes the last component of the path. It errors if there is no file name (:104-107) or the name is not UTF-8 (:110-114).
- `check_name` (:119), called at :421, decides whether the name is valid.
  - `PackageName::new(name)` (:152) does the character check. Its error is wrapped in `"{err}{help}"`.
  - If the name came from the directory, the error adds "note: the directory name is used as the package name" and "help: to override the package name, pass `--name <pkgname>`" (:125-129).
  - If the package has a bin target and the name is a valid crate name, it also adds a `[[bin]]` rename hint (:136-148).
  - After that come specific rejections: Rust keyword (:158-163), conflicting artifact name (:165), Windows reserved name (:197; on Windows this is an error), and non-ASCII name (:212).
- `check_name` runs before `mk`. A bad name therefore fails before any directory or file is created.
- The user sees a plain `error: invalid package name ...` message. It is not wrapped by the "failed to create package" context at :432, because that only wraps `mk`.

Confidence: medium-high. I did not read `PackageName::new` or `validate_name` in the cargo-util-schemas crate, so the exact character-rule wording is unverified. I did not read the :212 non-ASCII branch, or what happens when `check_name` finds a name that is only a warning. I did not verify the `new_options` line (new.rs:21).

# Answer D

**Call chain for `cargo new foo`, in call order**
1. `main` (src/bin/cargo/main.rs:26) calls `cli::main` at main.rs:62.
2. `cli::main` reaches `Exec::exec` at cli.rs:100.
3. `Exec::exec` calls the `commands::new::exec` function value at cli.rs:494.
4. `commands::new::exec` calls `ops::cargo_new::new` at src/bin/cargo/commands/new.rs:25.
5. `cargo_new::new` (src/ops/cargo_new.rs:404) calls, in order:
   - `get_name` at 406
   - `check_path` at 417
   - `check_name` at 421
   - `mk` at 432
6. `mk` (cargo_new.rs:724) builds a `toml_edit::DocumentMut` with the package name, version and edition at 746-760. It writes it with `paths::write(&manifest_path, manifest.to_string())` at cargo_new.rs:842. The manifest path is `path.join("Cargo.toml")` at 786. `paths::write` calls `std::fs::write` at crates/cargo-util/src/paths.rs:188. Before that, `mk` runs `init_vcs` (743) and `write_ignore_file` (744). After the write it creates the source files.

**Case 1: destination already exists**
`new` prints "Creating binary (application) `foo` package" via `shell().status` at cargo_new.rs:407-408. It then tests `if path.exists()` at 410 and bails at 411 with:
```
destination `<path>` already exists

Use `cargo init` to initialize the directory
```
This happens before `check_name` and `mk`, so nothing is written. The check is for any existing path, not only a non-empty directory.

**Case 2: invalid crate name**
- `get_name` (98) takes `--name` if given. Otherwise it takes the last path component, and errors if there is none ("cannot auto-detect package name from path ...; use --name to override") or if it is not unicode (line 108).
- `check_name` (119) decides validity. It calls `PackageName::new(name)` at 153. That calls `restricted_names::validate_package_name` at crates/cargo-util-schemas/src/manifest/mod.rs:1577, which rejects an empty name or an invalid character.
- On failure, line 155 turns the error into `anyhow!("{err}{help}")`. The help text is the schema error, plus a note that the directory name is used as the package name and a hint to pass `--name <pkgname>` (126-130). For a binary with a name that is a valid crate name, it also adds a `[[bin]]` suggestion (132-146).
- `check_name` also bails on these names:
  - a Rust keyword (159), message "invalid package name `X`: it is a Rust keyword"
  - a build-directory name when the package has a binary (167)
  - `test` (183)
  - a Windows reserved name, on Windows only (199)
- It only warns for non-ASCII names (213), non-snake/kebab case (221), std-library lookalikes (190) and a reserved Windows name when not on Windows (205).
- Since `check_name` runs at 421, before `mk`, nothing is created on failure.

Confidence: high on the call chain and the error sites. I did not read the exact text of the `validate_package_name` error messages (restricted_names.rs:36 onward). I did not read `check_path` (247), so I don't know what it warns about. I did not read the `commands::new::exec` body beyond the call at line 25.
