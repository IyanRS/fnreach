# `cargo clean` double counts hardlinked files when not using --dry-run

### Problem

The hardlink deduplication introduced in [#17485](https://github.com/rust-lang/cargo/pull/17485) (related to [#15823](https://github.com/rust-lang/cargo/issues/15823)) works correctly with `cargo clean --dry-run`, but fails during an actual `cargo clean`.

As a result, the reported total size of removed files is inflated when the target directory contains hardlinked files.

### Steps to reproduce

This needs a Cargo that includes #17485 (currently nightly).

1. Create a new Cargo project:

   ```sh
   cargo new foo
   cd foo
   ```

2. Create a 1 KiB file and a hardlink to it inside the target directory:

   ```sh
   mkdir -p target
   dd if=/dev/zero of=target/file bs=1024 count=1
   ln target/file target/hardlink
   ```

3. Run `CARGO_CACHE_RUSTC_INFO=0 cargo +nightly clean --dry-run`.
4. Run `CARGO_CACHE_RUSTC_INFO=0 cargo +nightly clean`.

(`CARGO_CACHE_RUSTC_INFO=0` keeps `target/.rustc_info.json` out of the file count and size.)

### Actual behavior

The dry run correctly deduplicates hardlinked files, while the actual clean counts their size twice:

```text
$ cargo clean --dry-run
     Summary 2 files, 1.0KiB total

$ cargo clean
     Removed 2 files, 2.0KiB total
```

### Expected behavior

Both commands should report the same total size:

```text
$ cargo clean --dry-run
     Summary 2 files, 1.0KiB total

$ cargo clean
     Removed 2 files, 1.0KiB total
```

### Root cause

During an actual clean, each hardlink is removed immediately after being counted, decreasing the underlying file's link count.

When Cargo encounters the last remaining link, its metadata reports `nlink == 1`. The `nlink <= 1` short-circuit bypasses the set of previously encountered files, causing the same underlying file to be counted again.

This does not occur during a dry run because no files are removed and their link counts remain unchanged.

### Suggested solution

Check the set of previously encountered files even when the current link count is one, while continuing to insert only files with multiple links.

This prevents duplicate size accounting without increasing the memory requirements of the deduplication mechanism.

A fix is in #17805.

---

🤖 **LLM involvement:** An LLM-based coding assistant was used to identify the bug, develop a reproducer, and draft this report. The findings were reviewed and validated locally by a human.

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/clean.rs b/tests/testsuite/clean.rs
index ad74958a1..8825c863d 100644
--- a/tests/testsuite/clean.rs
+++ b/tests/testsuite/clean.rs
@@ -949,6 +949,20 @@ warning: no files deleted due to --dry-run
             .raw(),
         )
         .run();
+
+    p.cargo("clean")
+        // Keep .rustc_info.json out of the file count and size.
+        .env("CARGO_CACHE_RUSTC_INFO", "0")
+        .with_stderr_data(
+            str![[r#"
+     Removed 2 files, 1.0KiB total
+
+"#]]
+            .raw(),
+        )
+        .run();
+    assert!(!original.exists());
+    assert!(!linked.exists());
 }
 
 #[cargo_test]
```
