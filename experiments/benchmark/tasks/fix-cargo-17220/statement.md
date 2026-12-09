# Detect CI-platforms and incremental compilation

### Problem

It seems to be consensus that using incremental compilation on CI platforms outweighs the benefits: A blank build starts from a blank cache, and the bookkeeping for incremental compilation is a cost we pay that never gets amortized, as the next build starts from a blank cache again or trashes the cache. People using GH-actions infrastructure like `dtolnay/rust-toolchain` already have incremental compilation disabled for them automatically due to this (see [also](https://github.com/dtolnay/rust-toolchain/issues/26)).



### Proposed Solution

It seems [easy enough](https://github.com/lukaslueg/built/blob/e565935ef97e9def4798b62c3727670ff70faeda/src/lib.rs#L329-L381) for Cargo to detect CI platforms, issue a warning if incremental compilation is enabled, and suggest to set `CARGO_INCREMENTAL=0`.

### Notes

We should make sure that CI-platforms are detected reliably before issuing a warning. For example, a single `CI`-environment-variable will suffer from false positives and useless warnings.

Also, the warning issued by `cargo` might not reach the user, if the logs on a successful build are never reviewed. Yet, there is no cost to this problem.

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/build.rs b/tests/testsuite/build.rs
index bde019508..7043916c1 100644
--- a/tests/testsuite/build.rs
+++ b/tests/testsuite/build.rs
@@ -201,6 +201,26 @@ fn incremental_config() {
         .run();
 }
 
+#[cargo_test]
+fn ci_implies_no_cargo_incremental() {
+    let p = project()
+        .file("Cargo.toml", &basic_bin_manifest("foo"))
+        .file("src/main.rs", &main_file(r#""i am foo""#, &[]))
+        .build();
+
+    p.cargo("build -v")
+        .env("CI", "1")
+        .env_remove("CARGO_INCREMENTAL")
+        .with_stderr_does_not_contain("[..]C incremental=[..]")
+        .run();
+
+    p.cargo("test -v")
+        .env("CI", "1")
+        .env_remove("CARGO_INCREMENTAL")
+        .with_stderr_does_not_contain("[..]C incremental=[..]")
+        .run();
+}
+
 #[cargo_test]
 fn cargo_compile_with_redundant_default_mode() {
     let p = project()
```
