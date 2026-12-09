# Timing report for tests has zero-second entries for doc tests

### Problem

Since Rust 1.95, the timing report produced by `cargo test --timings` includes entries for building `"lib" (doc test)` units with duration 0.0 seconds, separate from the `"lib" (test)` unit which has always existed (and has a non-zero duration).

I'm not sure if there is some real work happening corresponding to the (doc test) units and their duration is just not recorded, or if they're completely made up. But either way, at present these zero-second units clutter the report with misleading and/or unactionable information, especially in larger workspaces.

Example:

<img width="1060" height="908" alt="Image" src="https://github.com/user-attachments/assets/ce7794e4-301f-4cb2-af8d-9996cb141d95" />

### Steps

1. `cargo new --lib dummy-doctest-timings`
2. `cd dummy-doctest-timings`
3. `cargo test --timings`
4. Open timing report and observe the unit called `dummy-doctest-timings v0.1.0 dummy_doctest_timings "lib" (doc test)` with duration 0.0s

### Possible Solution(s)

_No response_

### Notes

This worked as expected (i.e., no "(doc test)" unit) up until Rust 1.94.1 and started happening since Rust 1.95.

The minimal reproduction above actually builds a (non-doc) test and has no doc tests to run. The timing report remains the same if I do any of these changes:

- Add a doctest to the example project.
- Set `test = false` for the lib target in Cargo.toml (so no unit test binary is built or run by `cargo test`) -- maybe the time to build the doctests is charged to the "(test)" unit?
- Set `doctest = false` (*without* `test = false`) in the manifest -- i.e., the "(doc test)" unit still shows up, even though `cargo test` does not report running any doctests.

Finally, if I set `test = false` *and* `doctest = false`, then `cargo test --timing` fails with this message:

```
error: failed to render timing report

Caused by:
  no timing data found in log
```

### Version

```text
cargo 1.99.0-nightly (59800466c 2026-07-07)
release: 1.99.0-nightly
commit-hash: 59800466c5c41c444d264b1010b4d57e85a7117f
commit-date: 2026-07-07
host: x86_64-unknown-linux-gnu
libgit2: 1.9.4 (sys:0.21.0 vendored)
libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
ssl: OpenSSL 3.6.3 9 Jun 2026
os: Ubuntu 24.4.0 (noble) [64-bit]
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/cargo_report_timings/mod.rs b/tests/testsuite/cargo_report_timings/mod.rs
index 3f885e19f..eae2e717b 100644
--- a/tests/testsuite/cargo_report_timings/mod.rs
+++ b/tests/testsuite/cargo_report_timings/mod.rs
@@ -151,6 +151,83 @@ Caused by:
         .run();
 }
 
+#[cargo_test]
+fn idle_session() {
+    // A session that builds nothing, like `cargo test` with `test = false`
+    // and `doctest = false`, has no timing data to report.
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+            [package]
+            name = "foo"
+            version = "0.0.0"
+            edition = "2015"
+
+            [lib]
+            test = false
+            doctest = false
+            "#,
+        )
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("test -Zbuild-analysis")
+        .env("CARGO_BUILD_ANALYSIS_ENABLED", "true")
+        .masquerade_as_nightly_cargo(&["build-analysis"])
+        .run();
+
+    p.cargo("report timings -Zbuild-analysis")
+        .masquerade_as_nightly_cargo(&["build-analysis"])
+        .with_status(101)
+        .with_stderr_data(str![[r#"
+[ERROR] failed to analyze log at `[ROOT]/home/.cargo/log/[..]T[..]Z-[..].jsonl`
+
+Caused by:
+  no timing data found in log
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn all_fresh_session() {
+    let p = project()
+        .file("Cargo.toml", &basic_manifest("foo", "0.0.0"))
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("check -Zbuild-analysis")
+        .env("CARGO_BUILD_ANALYSIS_ENABLED", "true")
+        .masquerade_as_nightly_cargo(&["build-analysis"])
+        .run();
+
+    // The second session has nothing to build; every unit is fresh.
+    p.cargo("check -Zbuild-analysis")
+        .env("CARGO_BUILD_ANALYSIS_ENABLED", "true")
+        .masquerade_as_nightly_cargo(&["build-analysis"])
+        .run();
+
+    // The second session's log got generated, and it is the one picked.
+    let _ = paths::log_file(1);
+
+    p.cargo("report timings -Zbuild-analysis")
+        .masquerade_as_nightly_cargo(&["build-analysis"])
+        .with_stderr_data(str![[r#"
+      Timing report saved to [ROOT]/foo/target/cargo-timings/cargo-timing-[..]T[..]Z-[..].html
+
+"#]])
+        .run();
+
+    let timing_files: Vec<_> = p.glob("**/cargo-timing-*.html").collect();
+    assert_eq!(timing_files.len(), 1);
+    let html = std::fs::read_to_string(timing_files[0].as_ref().unwrap()).unwrap();
+
+    // Nothing was built in this session, so no units are reported.
+    assert!(html.contains("const UNIT_DATA = [];"));
+    assert!(!html.contains(r#""name": "foo""#));
+}
+
 #[cargo_test]
 fn prefer_latest() {
     let p = project()
diff --git a/tests/testsuite/timings.rs b/tests/testsuite/timings.rs
index 5fbb7dffb..a774e61cd 100644
--- a/tests/testsuite/timings.rs
+++ b/tests/testsuite/timings.rs
@@ -1,6 +1,7 @@
 //! Tests for --timings.
 
 use crate::prelude::*;
+use cargo_test_support::basic_manifest;
 use cargo_test_support::project;
 use cargo_test_support::registry::Package;
 use cargo_test_support::str;
@@ -54,3 +55,83 @@ fn timings_works() {
 
     p.cargo("doc --timings").run();
 }
+
+#[cargo_test]
+fn doc_test_units_not_reported() {
+    // Doctest should not show up as zero-duration rows.
+    // See https://github.com/rust-lang/cargo/issues/17212.
+    let p = project()
+        .file("Cargo.toml", &basic_manifest("foo", "0.0.0"))
+        .file(
+            "src/lib.rs",
+            r#"
+            /// ```
+            /// assert_eq!(foo::add(1, 2), 3);
+            /// ```
+            pub fn add(a: u64, b: u64) -> u64 {
+                a + b
+            }
+            "#,
+        )
+        .build();
+
+    p.cargo("test --timings").run();
+
+    let html = p.read_file("target/cargo-timings/cargo-timing.html");
+
+    assert!(html.contains(r#"\"lib\" (test)"#));
+    assert!(!html.contains("(doc test)"));
+}
+
+#[cargo_test]
+fn fresh_units_not_reported() {
+    // A rebuild where nothing is dirty should report no units,
+    // rather than a zero-duration row for every fresh unit.
+    // See https://github.com/rust-lang/cargo/issues/17212.
+    let p = project()
+        .file("Cargo.toml", &basic_manifest("foo", "0.0.0"))
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("build --timings").run();
+    let html = p.read_file("target/cargo-timings/cargo-timing.html");
+    assert!(html.contains(r#""name": "foo""#));
+
+    p.cargo("build --timings").run();
+    let html = p.read_file("target/cargo-timings/cargo-timing.html");
+    assert!(html.contains("const UNIT_DATA = [];"));
+}
+
+#[cargo_test]
+fn report_generated_without_any_units() {
+    // `cargo test --timings` with nothing to build should still generate
+    // a report instead of failing with "no timing data found in log".
+    // See https://github.com/rust-lang/cargo/issues/17212.
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+            [package]
+            name = "foo"
+            version = "0.0.0"
+            edition = "2015"
+
+            [lib]
+            test = false
+            doctest = false
+            "#,
+        )
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("test --timings")
+        .with_stderr_data(str![[r#"
+      Timing report saved to [ROOT]/foo/target/cargo-timings/cargo-timing-[..].html
+[FINISHED] `test` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+
+    let html = p.read_file("target/cargo-timings/cargo-timing.html");
+    assert!(html.contains("const UNIT_DATA = [];"));
+}
```
