# Judge (Opus 5.5) on C3-r4, blind

Scores: A 7 (fnreach), B 6 (plain), C 6 (fnreach), D 7 (plain). See key.json.

Correct answer: every deletion goes through CleanContext::rm_rf (cargo_clean.rs:415), whose two
removals are guarded (remove_file 442 under 441, remove_dir_all 470 under 469). Under --dry-run
these writes still happen:
- `-p` only: Layout::new (201, 207) creates the target and build roots with CACHEDIR.TAG
  (layout.rs:164; paths.rs:721-757), the profile dir (layout.rs:169) and the lock files
  .cargo-build-lock, .cargo-lock, .cargo-artifact-lock.
- `-p` only: Cargo.lock is guarded (resolve.rs:369), but resolution and get_many (274) can write
  the index cache (cache.rs:280) or delete an entry (cache.rs:287), and download crates.
- Missed by all four answers: Profiles::new (115) runs on plain clean too and loads the global
  rustc info, whose cache is build_dir/.rustc_info.json; the cache's Drop writes it when dirty
  (rustc.rs:303-315). So even `cargo clean --dry-run` can rewrite target/.rustc_info.json.

- A 7: rustc temp files claimed at target_info.rs:345 (not there); Profiles::new put under -p
  only; misses .rustc_info.json and the cache deletion; 1 wrong line.
- B 6: "three actual removal calls" (two); misses CACHEDIR.TAG, .rustc_info.json, cache deletion;
  1 wrong line.
- C 6: Layout::new said to write ".rustc_info.json-style markers" (it does not); says plain clean
  skips all of it; cites the index cache write and delete correctly; 1 wrong line.
- D 7: says the whole-target and --doc paths hit none of these (.rustc_info.json); misses
  CACHEDIR.TAG and the cache deletion; 4 wrong lines.
