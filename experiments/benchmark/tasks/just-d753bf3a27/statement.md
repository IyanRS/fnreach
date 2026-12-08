# Compute assignment references for `--evaluate`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/evaluate.rs b/tests/evaluate.rs
index 3d97b9e7..e99ba74c 100644
--- a/tests/evaluate.rs
+++ b/tests/evaluate.rs
@@ -180,6 +180,48 @@ fn evaluate_single_private() {
     .success();
 }
 
+#[test]
+fn evaluate_single_transitive_reference() {
+  Test::new()
+    .args(["--evaluate", "foo"])
+    .justfile(
+      "
+        bar := 'baz'
+        foo := bar
+      ",
+    )
+    .stdout("baz")
+    .success();
+}
+
+#[test]
+fn evaluate_private_transitive_reference() {
+  Test::new()
+    .arg("--evaluate")
+    .justfile(
+      "
+        _bar := 'baz'
+        foo := _bar
+      ",
+    )
+    .stdout("foo := \"baz\"\n")
+    .success();
+}
+
+#[test]
+fn evaluate_overridden_assignment_dependencies_not_evaluated() {
+  Test::new()
+    .args(["--evaluate", "foo=baz", "foo"])
+    .justfile(
+      "
+        bar := `exit 1`
+        foo := bar
+      ",
+    )
+    .stdout("baz")
+    .success();
+}
+
 #[test]
 fn evaluate_variable_chosen_over_submodule() {
   Test::new()
```
