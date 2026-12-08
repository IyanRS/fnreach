# Avoid panic in ambiguous module file error

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/modules.rs b/tests/modules.rs
index a3e02e6f..7a2f3348 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -638,6 +638,26 @@ fn modules_require_unambiguous_file() {
     .failure();
 }
 
+#[test]
+fn modules_outside_justfile_directory_require_unambiguous_file() {
+  let test = Test::new()
+    .create_dir("root")
+    .write("external/justfile", "")
+    .write("external/.justfile", "");
+
+  let external = test.tempdir.path().join("external");
+
+  test
+    .write(
+      "root/justfile",
+      &format!("mod foo '{}'\n", external.display()),
+    )
+    .current_dir("root")
+    .arg("--summary")
+    .stderr_regex("error: found multiple source files for module `foo`:.*")
+    .failure();
+}
+
 #[test]
 fn missing_module_file_error() {
   Test::new()
```
