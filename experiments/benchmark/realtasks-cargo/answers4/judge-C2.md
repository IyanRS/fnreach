# Judge (Opus 5.5) on C2-r4, blind

Scores: A 7 (plain), B 7 (fnreach), C 6 (plain), D 4 (fnreach). See key.json.

Correct answer, in brief: main (main.rs:26) -> cli::main (:62) -> Exec::infer (cli.rs:90) ->
builtin_exec (:480; "new" => new::exec, commands/mod.rs:70) -> exec.exec (:100) -> Exec::exec (:490)
calls exec at :494 -> new::exec (new.rs:22) -> new_options (:23), ops::new (:25) -> cargo_new::new
(cargo_new.rs:404): get_name :406, status line :407-408, path.exists() :410, check_path :417,
check_name :421, mk :432 -> mk (:724) writes Cargo.toml with paths::write at :842. An existing
destination bails at :411-415 with the absolute path, after the status line, nothing written.
An invalid name: check_name decides; PackageName::new (:153) runs validate_name
(restricted_names.rs:47): empty, leading digit, bad first or later character; plus help text.
Keyword, build-dir name (bin), `test`, Windows-reserved (on Windows) bail; core/std, non-ASCII,
uppercase only warn.

- A 7: no false claims; omits PackageName rules and message, absolute path; 5 wrong lines.
- B 7: only answer with the PackageName rules and their file; lists non-ASCII as a bail (it
  warns); says the error reaches the user through cli::main (exit_with_error prints it); 3 wrong
  lines.
- C 6: chain complete; non-ASCII listed with the bails; omits PackageName rules; 3 wrong lines.
- D 4: chain skips Exec::infer and Exec::exec and cites cli.rs:287 (inside expand_aliases);
  "the path is printed as given" (it is absolute); bin_help said empty unless has_bin; non-ASCII
  as rejected; omits `test`, the rules and the message; 3 wrong lines.
