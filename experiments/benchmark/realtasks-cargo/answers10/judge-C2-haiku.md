# Judge (Opus 5.5) on C2-haiku-r10, blind

Scores: A 8 (fnreach), B 7 (fnreach), C 9 (plain), D 7 (plain), E 6 (fnreach). See key.json.

Correct answer: as in answers6/judge-C2.md.

- A 8 (fnreach): `validate_name` cited as restricted_names.rs:36-50 (it is 47-88); the `--name`
  note's condition wrong; misses the rules and the Windows bail; 1 wrong line.
- B 7 (fnreach): every line right; names only the empty and leading-digit errors, as unverified;
  misses the build-directory bail.
- C 9 (plain): complete chain, 0 wrong lines; misses the build-directory bail and the help text.
- D 7 (plain): "`Commands::exec`" (the type is `Exec`); the rules right; misses the Windows and
  build-directory bails; 1 wrong line.
- E 6 (fnreach): no rejection rules nor message text; skips `get_name` and `check_path`; 1 wrong
  line.
