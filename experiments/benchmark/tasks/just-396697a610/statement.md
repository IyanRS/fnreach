# Make `path_exists('')` return false

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/functions.rs b/tests/functions.rs
index 361889d9..eb193837 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -917,6 +917,11 @@ fn path_exists_subdir() {
     .success();
 }
 
+#[test]
+fn path_exists_empty_path() {
+  assert_eval("path_exists('')", "false");
+}
+
 #[test]
 fn uuid() {
   Test::new()
```
