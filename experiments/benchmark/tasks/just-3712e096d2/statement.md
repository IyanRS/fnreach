# Fix variable shadowing

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/assignment.rs b/tests/assignment.rs
index f1aac188..b1db316e 100644
--- a/tests/assignment.rs
+++ b/tests/assignment.rs
@@ -61,3 +61,55 @@ fn invalid_attributes_are_an_error() {
     )
     .failure();
 }
+
+#[test]
+fn local_variables_can_shadow_constants() {
+  Test::new()
+    .justfile(
+      "
+        a := HEX
+
+        HEX := 'foo'
+      ",
+    )
+    .args(["--evaluate", "a"])
+    .stdout("foo")
+    .success();
+}
+
+#[test]
+fn non_const_variables_shadowing_constants_are_an_error_in_const_contexts() {
+  Test::new()
+    .justfile(
+      "
+        HEX := `echo foo`
+
+        set tempdir := HEX
+      ",
+    )
+    .stderr(
+      "
+        error: cannot access non-const variable `HEX` in const context
+         ——▶ justfile:3:16
+          │
+        3 │ set tempdir := HEX
+          │                ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn variables_shadowing_constants_can_be_overridden() {
+  Test::new()
+    .justfile(
+      "
+        a := HEX
+
+        HEX := 'foo'
+      ",
+    )
+    .args(["--set", "HEX", "bar", "--evaluate", "a"])
+    .stdout("bar")
+    .success();
+}
```
