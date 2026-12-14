# Judge (Opus 5.5) on C2-haiku-r8, blind

Scores: A 6 (fnreach), B 8 (plain), C 8.5 (plain), D 6 (fnreach). See key.json.

Correct answer: as in answers6/judge-C2.md; the path in "destination ... already exists" is
absolute (`value_of_path` joins it onto the cwd).

- A 6 (fnreach): "the help text is only added when the binary-name suggestion applies" (the
  `--name` note is always added without `--name`); did not read the validation rules nor their
  text; no error/warning split for the later checks; 1 wrong line.
- B 8 (plain): no false claim, every line right; misses the Windows and build-directory bails, the
  `--name` note and the message text.
- C 8.5 (plain): every line right, both help texts and the validation messages; Windows names
  "rejected" without "on Windows".
- D 6 (fnreach): "warnings only (lines 190-221)" (199 bails on Windows); misses `test` and the
  build-directory error, the validation rules and their text; 1 wrong line.
