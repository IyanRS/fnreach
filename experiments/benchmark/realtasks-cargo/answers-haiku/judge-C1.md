# Judge (Opus 5.5) on C1-haiku, blind

Scores: A 9 (fnreach), B 10 (fnreach), C 10 (plain), D 10 (plain). See key.json.

Correct answer: the same 15 call sites as in answers6/judge-C1.md; cargo_doc.rs:141 reached by
`doc` and `rustdoc`, context/mod.rs:1628 by `login` and `logout` (through `provider.perform` at
auth/mod.rs:365 into `TokenCredential`, the default provider).

- A 9 (fnreach): no false claim, no wrong line; names the function of cargo_package/mod.rs:1243
  only as "the index-path caller"; leaves out the non-JSON part of the doc gate. Says correctly
  that publish, owner, search and yank pass `Action::Get` and do not reach the save.
- B 10 (fnreach): all 15 sites and every chain line right.
- C 10 (plain): all right, function lines too; one call line labelled as the function's line.
- D 10 (plain): all right; names `new` and `add_package` without their type.

None of the four answers states anything false.
