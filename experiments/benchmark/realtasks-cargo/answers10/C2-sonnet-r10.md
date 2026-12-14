# Question

Explain what `cargo new foo` does at run time. From `main` (src/bin/cargo/main.rs), name each function on the way to the code that writes the new package's `Cargo.toml`, in call order, with the file:line of each call. Then say exactly what happens in two cases: the destination directory already exists, and the name is not a valid crate name (which function decides, and what error the user gets).

(Each answer was limited to 350 words.)

# Answer A

**Call chain for `cargo new foo`**
1. `main` (src/bin/cargo/main.rs:26) calls `cli::main` at main.rs:62.
2. `cli::main` reaches `Exec::exec` at src/bin/cargo/cli.rs:100. That function then calls the subcommand through a function value at cli.rs:494, which runs `commands::new::exec`.
3. `commands::new::exec` calls `args.new_options(gctx)` at src/bin/cargo/commands/new.rs:22, then `ops::new(&opts, gctx)` at new.rs:25.
4. `ops::cargo_new::new` (src/ops/cargo_new.rs:404) runs these steps in order:
   - `get_name` at :406 takes `--name` if given, otherwise the last path component (:98-110).
   - It prints the "Creating" status at :407-408.
   - It checks `path.exists()` at :410.
   - `check_path` at :417 only warns about characters that would break PATH.
   - `check_name` at :421 validates the name.
   - `plan_new_source_file` at :427 picks the source file.
   - `mk(gctx, &mkopts)` at :432 does the writing.
5. `mk` (:724) builds the manifest text and calls `paths::write(&manifest_path, manifest.to_string())` at :842. That is the write of `Cargo.toml`. It then writes the source files at :878 through the same `paths::write`.
   - Before the write, `mk` calls `init_vcs` at :743 and `write_ignore_file` at :744.
   - After it, `mk` may edit a parent workspace's manifest (:787-820).
   - I did not read `mk` between :724 and :842. I took `:842` as the `Cargo.toml` write from the `paths::write` call sites the tool listed (:842 and :878) and from the `Cargo.toml` write comment at :877. I did not read the `manifest_path` assignment.

**Case 1: destination already exists**
- The check is `if path.exists()` at :410. It runs after the "Creating" status line is printed and before `check_name`.
- It does `bail!` at :411 with: "destination `<path>` already exists" followed by "Use `cargo init` to initialize the directory" (:412-413).
- Nothing is created.
- This holds for a plain file at that path too, since `exists()` is true for any path.

**Case 2: invalid crate name**
- `check_name` (:119) decides. It is called at :421, so a bad name is caught before anything is written.
- The first test is `PackageName::new(name)` at :153. On failure it returns `anyhow!("{err}{help}")` at :155. `err` is the `PackageName::new` error. `help` is built by `bin_help` (:133-151).
  - When the name came from the directory, `help` is "the directory name is used as the package name. To override the package name, pass `--name <pkgname>`" (:127-128).
  - For a binary, it also suggests a `[[bin]]` rename, but only when `validate_crate_name(name)` is true (:136).
- Further checks follow `PackageName::new`:
  - A Rust keyword gives "invalid package name `X`: it is a Rust keyword" (:159).
  - A name that clashes with a build directory name gives "...conflicts with cargo's build directory names" (:167). It only bails for a binary. For a library it warns at :174.
  - `is_windows_reserved` is called at :197 and `is_non_ascii_name` at :212. I did not read what they do beyond their call sites.
- Separately, `get_name` fails with "cannot auto-detect package name from path ... use --name to override" (:103-107) if the path has no file name.

Confidence: medium-high. I did not read `PackageName::new` or its exact error text, `new_options` in `commands/new.rs`, or `mk` between :724 and :842. I did not check what `check_name` does after line 174 beyond the call sites. Because the "Creating" status prints before the exists check, I'd expect it to appear before the error, but I did not confirm that at run time.

# Answer B

**Call chain for `cargo new foo`**
1. `main` (src/bin/cargo/main.rs:26) calls `cli::main` at src/bin/cargo/main.rs:62.
2. `cli::main` calls `Exec::exec` at src/bin/cargo/cli.rs:100.
3. `Exec::exec` calls the builtin handler at src/bin/cargo/cli.rs:494. That handler is looked up by name: `"new" => new::exec` at src/bin/cargo/commands/mod.rs:70.
4. `commands::new::exec` calls `ops::new` at src/bin/cargo/commands/new.rs:25.
5. `ops::new` (src/ops/cargo_new.rs:404) calls `mk` at src/ops/cargo_new.rs:432.
6. `mk` (src/ops/cargo_new.rs:724) calls `cargo_util::paths::write(&manifest_path, manifest.to_string())` at src/ops/cargo_new.rs:842. That is the `Cargo.toml` write. It ends in `std::fs::write` at crates/cargo-util/src/paths.rs:188.

Before `mk`, `ops::new` runs these steps in order:
- `get_name` at src/ops/cargo_new.rs:406.
- The "Creating" status line at src/ops/cargo_new.rs:407-408.
- The exists check at src/ops/cargo_new.rs:410.
- `check_path` at src/ops/cargo_new.rs:417.
- `check_name` at src/ops/cargo_new.rs:421.

**Destination already exists**
- `ops::new` first prints "Creating binary (application) `foo` package" via the status line at src/ops/cargo_new.rs:407-408.
- It then tests `path.exists()` at src/ops/cargo_new.rs:410. This is true for a file or a directory, empty or not.
- If true, it bails at src/ops/cargo_new.rs:411-415 with: "destination `<path>` already exists\n\nUse `cargo init` to initialize the directory".
- Nothing is written. `check_name` and `mk` are never reached.

**Invalid crate name**
- `check_name` (src/ops/cargo_new.rs:119) decides, called from src/ops/cargo_new.rs:421.
- The name comes from `--name`, or else the directory's file name (`get_name`, src/ops/cargo_new.rs:98-115).
- Its first test is `PackageName::new(name)` at src/ops/cargo_new.rs:154. The rules sit in crates/cargo-util-schemas/src/restricted_names.rs, in `validate_name`.
- The error is "invalid character `{ch}` in {what}: `{name}`, {reason}" (restricted_names.rs:17).
- The reason is one of these:
  - Starts with a digit: "the name cannot start with a digit" (restricted_names.rs:60).
  - Bad first character: "the first character must be a Unicode XID start character (most letters or `_`)" (restricted_names.rs:67-68).
  - Bad later character: "characters must be Unicode XID characters (numbers, `-`, `_`, or most letters)" (restricted_names.rs:80-81).
  - An empty name has its own `ErrorKind::Empty` error (restricted_names.rs:49).
- `check_name` appends the name-help text, plus bin-rename help when `validate_crate_name` (src/ops/cargo_new.rs:230) passes and the project is a bin.
- Other hard errors in `check_name`:
  - Rust keyword: src/ops/cargo_new.rs:160.
  - Name conflicts with cargo's build directory names, for a bin: src/ops/cargo_new.rs:168.
  - The name `test`: src/ops/cargo_new.rs:185.
  - Reserved Windows filename, on Windows only: src/ops/cargo_new.rs:203.
- The rest only warn: non-ASCII at src/ops/cargo_new.rs:216, not snake/kebab case at src/ops/cargo_new.rs:224, and std-like names at src/ops/cargo_new.rs:191.
- All of these happen before `mk`, so nothing is created.

Confidence: high on the call chain and the two cases. I did not read `validate_name`'s message text beyond the lines quoted above. I did not check which `ErrorKind` each early-return branch uses, how `new_options` fills `name` and `path`, or how the error is finally printed (the "error:" prefix).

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

**Call chain to the `Cargo.toml` write**
1. `main` calls `cli::main` (src/bin/cargo/main.rs:62), under the `else` of `if let Some(lock_addr) = fix_get_proxy_lock_addr()`.
2. `cli::main` calls `Exec::infer` (src/bin/cargo/cli.rs:90), which calls `commands::builtin_exec` (cli.rs:480). `builtin_exec` hands back `new::exec` for `"new"` (src/bin/cargo/commands/mod.rs:70). `cli::main` then calls `Exec::exec` (cli.rs:100), which calls `new::exec` (cli.rs:494).
3. `new::exec` builds the options with `args.new_options` (src/bin/cargo/commands/new.rs:22). It then calls `ops::new` (new.rs:25), which is `ops::cargo_new::new` (src/ops/cargo_new.rs:404).
4. Inside `new`, in order: `get_name` (cargo_new.rs:406), `check_path` (417), `check_name` (421), `plan_new_source_file` (427), then `mk` (432).
5. `mk` (cargo_new.rs:724) calls `init_vcs` (743) and `write_ignore_file` (744). It builds the manifest as a `toml_edit` document and sets `manifest_path = path/Cargo.toml` (cargo_new.rs:786). It then writes `Cargo.toml` with `paths::write(&manifest_path, manifest.to_string())` (cargo_new.rs:842). The source file is written later, at cargo_new.rs:878.

**Case 1: destination already exists**
`new` prints "Creating ... package" first (cargo_new.rs:407-408). Then `if path.exists()` (410) bails with "destination `<path>` already exists\n\nUse `cargo init` to initialize the directory" (411-415). This happens before `check_name` and `mk`, so nothing is written.

**Case 2: invalid crate name**
`check_name` (cargo_new.rs:119) decides, called from cargo_new.rs:421.
- **Syntax:** it calls `PackageName::new(name)` at line 153. Failures come from `validate_name` in crates/cargo-util-schemas/src/restricted_names.rs: empty (49), starts with a digit (56), bad first character (65), bad later characters (77). The error is wrapped as `"{err}{help}"` (cargo_new.rs:155).
- **Hard errors:**
  - Rust keyword (159).
  - Conflicts with a build directory name, only for bin packages (167).
  - Exactly `test` (183).
  - Reserved Windows filename, on Windows only (199).
- **Warnings only:** std-library names (190), non-ASCII (213), not snake_case or kebab-case (221).

The user sees `error: invalid package name ...` (or the `PackageName` message plus the help text), and `mk` never runs. I did not follow `name_in_lowercase`.

Confidence: high on the chain and the line numbers. I did not verify what `new_options` does (it may set `opts.name`, which affects the `show_name_help` argument to `check_name`). I did not read how `get_name` derives the name from the path. I did not check whether `validate_crate_name` (cargo_new.rs:230) is used on this path. I did not check the exact error text of `PackageName::new`.

# Answer E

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
