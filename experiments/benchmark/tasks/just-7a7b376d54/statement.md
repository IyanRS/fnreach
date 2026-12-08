# Fix `is_dependency()` in `[confirm]` expressions

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/confirm.rs b/tests/confirm.rs
index b8b97f3b..84dd827a 100644
--- a/tests/confirm.rs
+++ b/tests/confirm.rs
@@ -214,3 +214,39 @@ fn confirm_expression_dump() {
     )
     .success();
 }
+
+#[test]
+fn confirm_expression_is_dependency_is_false_for_direct_invocation() {
+  Test::new()
+    .justfile(
+      "
+        [confirm(if is_dependency() == 'true' { 'dep?' } else { 'direct?' })]
+        foo:
+            @echo ran
+      ",
+    )
+    .arg("foo")
+    .stdin("y\n")
+    .stderr("direct? ")
+    .stdout("ran\n")
+    .success();
+}
+
+#[test]
+fn confirm_expression_is_dependency_is_true_for_dependency_invocation() {
+  Test::new()
+    .justfile(
+      "
+        [confirm(if is_dependency() == 'true' { 'dep?' } else { 'direct?' })]
+        foo:
+            @echo ran
+
+        bar: foo
+      ",
+    )
+    .arg("bar")
+    .stdin("y\n")
+    .stderr("dep? ")
+    .stdout("ran\n")
+    .success();
+}
```
