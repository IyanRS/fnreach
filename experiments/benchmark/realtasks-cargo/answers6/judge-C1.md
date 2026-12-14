# Judge (Opus 5.5) on C1-r6, blind

Scores: A 9 (plain), B 9 (plain), C 10 (fnreach), D 8 (fnreach). See key.json.

Correct answer: 15 call sites (future_incompat.rs:168; layout.rs:182, 208; context/mod.rs:1628;
cargo_doc.rs:141; cargo_package/mod.rs:171, 227, 1136, 1170, 1243; common_for_install_and_uninstall.rs:105, 107;
lockfile.rs:106; cache_lock.rs:291; logger.rs:36). cargo_doc.rs:141 is reached by `doc` and `rustdoc`
(through `merge_cross_crate_info` at cargo_doc.rs:63, under the unstable flag at :61);
context/mod.rs:1628 by `login` and `logout` (through `credential_action` and the dynamic
`provider.perform` at auth/mod.rs:365 into `TokenCredential`, token.rs:50 and :66).

- A 9: "14 callers" while listing 15; says the `exec` functions are not reachable from the
  dispatch table (`builtin_exec` maps them). No wrong line.
- B 9: one wrong line (the gate put at cargo_doc.rs:62, it is :61).
- C 10: all sites, chains and lines right. "one of 3 possible targets" slightly understates the
  providers the match can build (wincred, keychain, ..), not a line error.
- D 8: "16 in all" while listing 15; `try_open_rw_exclusive_create` put at flock.rs:256 (the
  doc comment; the function is at :260); did not read the rest of the gate condition.
