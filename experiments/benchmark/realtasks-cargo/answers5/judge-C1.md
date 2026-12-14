# Judge (Opus 5.5) on C1-r5, blind

Scores: A 10 (plain), B 9 (fnreach), C 8 (plain), D 10 (fnreach). See key.json.

Correct answer: 15 call sites in 12 functions (future_incompat.rs:168; layout.rs:182, 208;
context/mod.rs:1628; cargo_doc.rs:141; cargo_package/mod.rs:171, 227, 1136, 1170, 1243;
common_for_install_and_uninstall.rs:105, 107; lockfile.rs:106; cache_lock.rs:291; logger.rs:36).
cache_lock.rs:327 calls `try_open_rw_exclusive_create`. cargo_doc.rs:141: `doc` and `rustdoc`
(gate at cargo_doc.rs:62). context/mod.rs:1628: `login` and `logout` (token.rs:50 and 66).

- A 10: everything right.
- B 9: no false claim; leaves the function holding :1243 open, quotes the gate in part.
- C 8: "14 callers" (15 sites), "the other 12 call sites" (13); gate at :61 (it is :62).
- D 10: everything right, the gate cited as 61-62.
