# Fix panic when empty path is passed to `--show` and `--usage`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/show.rs b/tests/show.rs
index ff6bf830..037c50ba 100644
--- a/tests/show.rs
+++ b/tests/show.rs
@@ -1,5 +1,14 @@
 use super::*;
 
+#[test]
+fn search_directory_without_recipe() {
+  Test::new()
+    .justfile("foo:")
+    .args(["--show", "."])
+    .stderr("error: `--show` requires recipe\n")
+    .failure();
+}
+
 #[test]
 fn show() {
   Test::new()
diff --git a/tests/usage.rs b/tests/usage.rs
index 8168057e..d00c51e5 100644
--- a/tests/usage.rs
+++ b/tests/usage.rs
@@ -1,5 +1,14 @@
 use super::*;
 
+#[test]
+fn search_directory_without_recipe() {
+  Test::new()
+    .justfile("foo:")
+    .args(["--usage", "."])
+    .stderr("error: `--usage` requires recipe\n")
+    .failure();
+}
+
 #[test]
 fn usage_recipe_in_search_directory() {
   Test::new()
```
