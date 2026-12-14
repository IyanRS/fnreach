# Judge (Opus 5.5) on C2-haiku, blind

Scores: A 9 (plain), B 5.5 (fnreach), C 6.5 (fnreach), D 8.5 (plain). See key.json.

Correct answer: as in answers6/judge-C2.md (chain through `Exec::exec` and the call of the
builtin at cli.rs:494 to `paths::write` at cargo_new.rs:842; the existing destination bails at
:411-415 after "Creating" is printed; `check_name` decides on names, first through
`PackageName::new`, then errors for keywords, build-dir names (bin only), `test`, Windows names
(on Windows only), warnings for the rest).

- A 9 (plain): no wrong line; Windows names "rejected" (only on Windows); leaves out the
  build-dir check and that "Creating" prints first.
- B 5.5 (fnreach): quotes the error with `foo` where the path is absolute; "exit handling in
  src/lib.rs:182" (that is the clap error exit; this one is :191); no error text for an invalid
  name, nor what `PackageName::new` rejects; leaves out `check_path` and the :421 call line.
- C 6.5 (fnreach): no wrong line; "creates the directory in `init_vcs` (about 717)" (:697 for git);
  leaves out `write_ignore_file`, what the validator rejects, the error text (it says it did not
  read it), the `--name` help.
- D 8.5 (plain): calls `Exec::exec` "`Commands::exec`"; two ranges a little off; what is rejected
  is right; leaves out the message format, the Windows-only error and the build-dir check.
