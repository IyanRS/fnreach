# Judge (Opus 5.5) on C1-r4, blind

Scores: A 10 (plain), B 8 (fnreach), C 9 (plain), D 6 (fnreach). See key.json.

Correct answer: 14 call sites, all under src/ (future_incompat.rs:168; layout.rs:182, 208;
context/mod.rs:1628; cargo_doc.rs:141; cargo_package/mod.rs:171, 227, 1136, 1170, 1243;
common_for_install_and_uninstall.rs:105, 107; lockfile.rs:106; cache_lock.rs:291; logger.rs:36).
cache_lock.rs:327 calls the separate `try_open_rw_exclusive_create`. cargo_doc.rs:141 is reached
by `doc` and `rustdoc` (gated at cargo_doc.rs:62); context/mod.rs:1628 by `login` and `logout`
(TokenCredential::perform, token.rs:50 and 66; the provider is chosen at auth/mod.rs:342).

- A 10: all 14, excludes cache_lock.rs:327, every line right.
- B 8: all 14; rustdoc exec line guessed (54 for 55); "a dynamic call with one of 3 possible
  targets" (the match at auth/mod.rs:342-353 has more arms); hedges that three sites could be a
  different `open_rw_exclusive_create` (there is one definition); read no source.
- C 9: all 14 and the exec lines right; gate cited at :61 (the `if` is :62); says the exec
  functions are not reachable from the dispatch tables (builtin_exec dispatches them).
- D 6: lists cargo_clean.rs:201 and :207 as call sites (both call Layout::new): 16 sites, 2
  spurious; "one of 3 possible targets"; the chains and their lines are right.
