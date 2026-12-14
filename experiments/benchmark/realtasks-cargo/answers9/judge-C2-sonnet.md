# Judge (Opus 5.5) on C2-sonnet-r9, blind

Scores: A 7 (fnreach), B 6 (fnreach), C 6.5 (plain), D 5 (plain). See key.json.

Correct answer: as in answers6/judge-C2.md. No answer read `PackageName::new`: none gives what it
rejects nor the message.

- A 7 (fnreach): the `[[bin]]` hint's condition wrong (it needs `validate_crate_name` to pass);
  misses `new_options`, `exit_with_error`; 2 wrong lines.
- B 6 (fnreach): misses `test`, the Windows bail and the warnings; 4 wrong lines.
- C 6.5 (plain): the most complete chain and checks; 6 wrong lines.
- D 5 (plain): non-ASCII among the bails; no bin/lib split for the artifact names; 5 wrong lines.
