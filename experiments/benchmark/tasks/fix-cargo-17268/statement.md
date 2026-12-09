# Cargo panics on build if a Cargo.toml contains `build = ""`

### Problem

If someone inserts `build = ""` into a Cargo.toml by mistake, cargo panics when a `cargo build` is attempted.
> $ cargo build
> thread 'main' (21051) panicked at src/tools/cargo/src/cargo/util/toml/targets.rs:910:50:
called `Option::unwrap()` on a `None` value
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

### Steps

1. Add `build = ""` to Cargo.toml
2. Run `cargo build`

### Possible Solution(s)

I suggest making this provide an error message to indicate which Cargo.toml is missing data for the `build` property. This would help guard against issues if someone intended to add a build file but missed filling it in, and allow tracking down the issue quicker in a workspace.

### Notes

_No response_

### Version

```text
cargo 1.97.1 (c980f4866 2026-06-30)
release: 1.97.1
commit-hash: c980f4866141969fab6254a680546a277789d6f0
commit-date: 2026-06-30
host: x86_64-unknown-linux-gnu
libgit2: 1.9.2 (sys:0.20.4 vendored)
libcurl: 8.20.0-DEV (sys:0.4.88+curl-8.20.0 vendored ssl:OpenSSL/3.6.2)
ssl: OpenSSL 3.6.2 7 Apr 2026
os: Debian 12.0.0 (bookworm) [64-bit]
```

<!-- TRIAGEBOT_START -->

<!-- TRIAGEBOT_ASSIGN_START -->

<!-- TRIAGEBOT_ASSIGN_END -->
<!-- TRIAGEBOT_END -->

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/build_script.rs b/tests/testsuite/build_script.rs
index 16a2ce3db..5689b8c0a 100644
--- a/tests/testsuite/build_script.rs
+++ b/tests/testsuite/build_script.rs
@@ -1422,6 +1422,34 @@ Caused by:
         .run();
 }
 
+#[cargo_test]
+fn build_script_empty() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                [package]
+                name = "foo"
+                version = "0.1.0"
+                edition = "2024"
+                build = ""
+            "#,
+        )
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("check")
+        .with_status(101)
+        .with_stderr_data(str![[r#"
+[ERROR] failed to parse manifest at `[ROOT]/foo/Cargo.toml`
+
+Caused by:
+  invalid `package.build` file name
+
+"#]])
+        .run();
+}
+
 #[cargo_test]
 fn links_duplicates() {
     // this tests that the links_duplicates are caught at resolver time
```
