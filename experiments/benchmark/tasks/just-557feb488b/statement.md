# Resolve module aliases in `--show`, `--list`, and `--usage`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/alias.rs b/tests/alias.rs
index 9ab976d1..f3d08943 100644
--- a/tests/alias.rs
+++ b/tests/alias.rs
@@ -116,3 +116,56 @@ fn alias_to_absent_optional_module_is_disabled() {
     .stderr("error: alias `f` depends on absent module `foo`\n")
     .failure();
 }
+
+#[test]
+fn module_alias_resolves_in_show() {
+  Test::new()
+    .write("foo.just", "bar:\n @echo BAR")
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo
+      ",
+    )
+    .args(["--show", "f::bar"])
+    .stdout("bar:\n    @echo BAR\n")
+    .success();
+}
+
+#[test]
+fn module_alias_resolves_in_list() {
+  Test::new()
+    .write("foo.just", "bar:\n @echo BAR")
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo
+      ",
+    )
+    .args(["--list", "f"])
+    .stdout(
+      "
+        Available recipes:
+            bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn module_alias_resolves_in_usage() {
+  Test::new()
+    .write("foo.just", "bar:\n @echo BAR")
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo
+      ",
+    )
+    .args(["--usage", "f::bar"])
+    .stdout("Usage: just f::bar\n")
+    .success();
+}
```
