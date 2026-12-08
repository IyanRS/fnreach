# Suggest similarly named submodules

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/modules.rs b/tests/modules.rs
index 582ce809..eee7d07c 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -2120,3 +2120,18 @@ fn ignore_files_named_after_module_directory() {
     .stdout("Available recipes:\n    foo ...\n")
     .success();
 }
+
+#[test]
+fn sugest_similarly_named_submodules() {
+  Test::new()
+    .write("foo.just", "bar:\n")
+    .justfile("mod foo")
+    .arg("fo::bar")
+    .stderr(
+      "
+        error: justfile does not contain submodule `fo`
+        Did you mean `foo`?
+      ",
+    )
+    .status(1);
+}
```
