# Judge (Opus 5.5) on C2-sonnet-r7, blind

Scores: A 9 (fnreach), B 6 (fnreach), C 5.5 (plain), D 6.5 (plain). See key.json.

Correct answer: as in answers6/judge-C2.md.

- A 9 (fnreach): chain, both cases and the error/warning split right (bails at 159, 167 for a
  bin, 183, 199 on Windows; the rest warns); 3 wrong lines (`new_options` call, the help notes);
  leaves out the rule for later characters.
- B 6 (fnreach): "the first three are errors" (the build-dir name only warns for a lib, Windows
  names error only on Windows); misses `test`; unsure whether non-ASCII only warns; 6 wrong lines,
  most in ranges of the name check.
- C 5.5 (plain): no validation rules nor error text; lists non-ASCII and Windows among the checks
  without saying they warn; 5 wrong lines.
- D 6.5 (plain): best error/warning split of the grep answers; did not read `PackageName::new`;
  6 wrong lines.
