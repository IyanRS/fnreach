# Detect module cycle when path uses `..`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/modules.rs b/tests/modules.rs
index 7a2f3348..d424a4fa 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -335,6 +335,18 @@ fn circular_module_imports_are_detected() {
     .failure();
 }
 
+#[test]
+fn circular_module_through_path_with_parent_is_detected() {
+  Test::new()
+    .write("sub/foo.just", "mod bar '../justfile'")
+    .justfile("mod foo 'sub/foo.just'")
+    .arg("--list")
+    .stderr_regex(path_for_regex(
+      "error: import `.*/justfile` in `.*/sub/foo.just` is circular\n",
+    ))
+    .failure();
+}
+
 #[test]
 fn modules_use_module_settings() {
   Test::new()
```
