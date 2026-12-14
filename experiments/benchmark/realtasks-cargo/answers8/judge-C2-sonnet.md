# Judge (Opus 5.5) on C2-sonnet-r8, blind

Scores: A 6 (plain), B 7 (plain), C 5.5 (fnreach), D 8.5 (fnreach). See key.json.

Correct answer: as in answers6/judge-C2.md.

- A 6 (plain): lists the non-ASCII check among the bails (it warns); no qualification of the
  Windows and artifact-name checks; no `PackageName` error text; 4 wrong lines.
- B 7 (plain): behaviour right, the most complete error/warning split; no `PackageName` error
  text; 6 wrong lines.
- C 5.5 (fnreach): non-ASCII listed as a rejection; "the user sees a plain `error: invalid package
  name ...`" (the validator's messages differ); misses `test`; 3 wrong lines.
- D 8.5 (fnreach): all right, `validate_package_name` at mod.rs:1577 found; says "an empty name or
  an invalid character" without the messages; 1 wrong line.
