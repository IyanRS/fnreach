# Add module aliases

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/alias.rs b/tests/alias.rs
index c71f4d50..9ab976d1 100644
--- a/tests/alias.rs
+++ b/tests/alias.rs
@@ -84,3 +84,35 @@ fn alias_in_submodule() {
     .stdout("BAR\n")
     .success();
 }
+
+#[test]
+fn module_alias() {
+  Test::new()
+    .write("foo.just", "bar:\n @echo BAR")
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo
+      ",
+    )
+    .arg("f")
+    .arg("bar")
+    .stdout("BAR\n")
+    .success();
+}
+
+#[test]
+fn alias_to_absent_optional_module_is_disabled() {
+  Test::new()
+    .justfile(
+      "
+        mod? foo
+
+        alias f := foo
+      ",
+    )
+    .arg("f")
+    .stderr("error: alias `f` depends on absent module `foo`\n")
+    .failure();
+}
```
