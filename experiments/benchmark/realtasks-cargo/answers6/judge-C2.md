# Judge (Opus 5.5) on C2-r6, blind

Scores: A 5 (fnreach), B 6 (plain), C 6.5 (fnreach), D 7 (plain). See key.json.

Correct chain: `main` (main.rs:62) -> `cli::main` -> `Exec::infer` (cli.rs:90, `builtin_exec` at
:480 maps "new" to `new::exec`, commands/mod.rs:70) and `exec.exec` (cli.rs:100) -> `Exec::exec`
calls the builtin at cli.rs:494 -> `new::exec` (new.rs:25) -> `ops::new`: `get_name` :406, status
:407-408, `path.exists()` :410 and bail :411-415, `check_path` :417, `check_name` :421, `mk` :432
-> `paths::write` of Cargo.toml at cargo_new.rs:842. An invalid name: `check_name` (:119), first
`PackageName::new` (`validate_name`, restricted_names.rs:47-88: empty, leading digit, bad first or
later character, "invalid character `c` in package name: `n`, ..."), then errors for keywords,
build-dir names (bin only), `test`, Windows reserved names (on Windows), and warnings for the rest.

- A 5 (fnreach): 5 wrong lines (`check_path` :416, `mk` :433, `PackageName::new` :150-153, keyword
  :155-158, help :124-130); no false behaviour; leaves out the `PackageName` rules and every check
  after the keyword one.
- B 6 (plain): 4-5 wrong lines; lists Windows and non-ASCII among rejections (non-ASCII only
  warns); leaves out the `PackageName` rules, the uppercase warning and the cli.rs:494 call.
- C 6.5 (fnreach): 1-2 wrong lines; non-ASCII among rejections; leaves out `test`, the warnings, the
  full message format, `check_path` and `Exec::infer`. The only answer with the `PackageName`
  rules, :786 and :878.
- D 7 (plain): 5 wrong lines; no false behaviour; errors and warnings told apart correctly;
  leaves out what `PackageName::new` rejects.
