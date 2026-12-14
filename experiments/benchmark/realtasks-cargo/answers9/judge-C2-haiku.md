# Judge (Opus 5.5) on C2-haiku-r9, blind

Scores: A 8 (plain), B 5 (fnreach), C 7 (fnreach), D 8.5 (plain). See key.json.

Correct answer: as in answers6/judge-C2.md; the path in the error is absolute.

- A 8 (plain): rejection rules right; misses the error wording, the artifact and Windows bails;
  0 wrong lines.
- B 5 (fnreach): "invalid package name ..." for the `PackageName` failure (the text is "invalid
  character ..." or "package name cannot be empty"); the `[[bin]]` help's condition wrong;
  "destination `foo`"; 2 wrong lines.
- C 7 (fnreach): cites the error text at restricted_names.rs:14-17 but not the rules;
  "destination `foo`"; 0 wrong lines.
- D 8.5 (plain): the most complete chain, error messages right; 0 wrong lines.
