# Ignore files with module directory name

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/modules.rs b/tests/modules.rs
index 9d228d61..582ce809 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -2109,3 +2109,14 @@ fn submodule_function_bodies_are_not_shadowed_by_parent_variables() {
     .stdout("sub sub\n")
     .success();
 }
+
+#[test]
+fn ignore_files_named_after_module_directory() {
+  Test::new()
+    .write("foo.just", "bar:\n")
+    .write("foo", "baz\n")
+    .justfile("mod foo")
+    .arg("--list")
+    .stdout("Available recipes:\n    foo ...\n")
+    .success();
+}
```
