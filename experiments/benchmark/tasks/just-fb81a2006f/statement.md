# Avoid panic when passed parentless justfile path

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/search.rs b/tests/search.rs
index 40d672c3..2884684a 100644
--- a/tests/search.rs
+++ b/tests/search.rs
@@ -256,3 +256,15 @@ fn justfile_symlink_parent() {
     .stdout("bar\n")
     .success();
 }
+
+#[test]
+fn justfile_with_no_parent_returns_correct_error() {
+  Test::new()
+    .args(["--justfile", "/", "--working-directory", ".", "--list"])
+    .stderr(if cfg!(windows) {
+      "error: justfile path had no parent: C:\\\n"
+    } else {
+      "error: justfile path had no parent: /\n"
+    })
+    .failure();
+}
```
