# Judge (Opus 5.5) on C2-sonnet-r10, blind

Scores: A 6 (fnreach), B 7 (fnreach), C 6 (plain), D 8 (fnreach), E 6 (plain). See key.json.

Correct answer: as in answers6/judge-C2.md.

- A 6 (fnreach): a comment placed at :877 (it is at :746); the workspace manifest edit put after
  the write (it is before); misses the rules, `test`; 2 wrong lines.
- B 7 (fnreach): the `validate_name` rules and messages right; 6 wrong lines (most one or two
  off, at the message rather than the call).
- C 6 (plain): non-ASCII among the checks without "warns"; no `PackageName` error text; 5 wrong
  lines.
- D 8 (fnreach): nearly every line right, restricted_names 49/56/65/77 included; no message text;
  1 wrong line.
- E 6 (plain): good error/warning split; no `PackageName` rules; 7 wrong lines.
