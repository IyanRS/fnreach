# Judge (Opus 5.5) on C2-haiku-r7, blind

Scores: A 8 (plain), B 6 (fnreach), C 5 (fnreach), D 8 (plain). See key.json.

Correct answer: as in answers6/judge-C2.md.

- A 8 (plain): no wrong line; Windows names "rejected" (only on Windows); leaves out the build-dir
  bail and that non-ASCII and std names only warn.
- B 6 (fnreach): "Uppercase, non-ASCII, and core/std/... are warnings only (174-226)": 174 is the
  build-dir warning for a lib, a bail at 166 for the default bin; did not read `PackageName::new`,
  so no rules nor message.
- C 5 (fnreach): "cli.rs:100 `Exec::exec`" (100 is the call in `cli::main`; the fn is at 490);
  "the user gets 'invalid package name ...'" (`PackageName::new` says "invalid character `x` in
  package name"); no validation rules.
- D 8 (plain): `Exec` called `Commands`; validation rules right; leaves out the Windows bail, the
  build-dir bail and the message text.

No answer names the build-dir bail at 166.
