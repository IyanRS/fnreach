# Report undefined variables in order

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/undefined_variables.rs b/tests/undefined_variables.rs
index e2cb5126..c9047a47 100644
--- a/tests/undefined_variables.rs
+++ b/tests/undefined_variables.rs
@@ -96,6 +96,23 @@ fn unknown_variable_in_ternary_call() {
     .failure();
 }
 
+#[test]
+fn conditional_reports_first_undefined_variable() {
+  Test::new()
+    .justfile("x := if foo == bar { baz } else { qux }")
+    .arg("--evaluate")
+    .stderr(
+      "
+        error: variable `foo` not defined
+         ——▶ justfile:1:9
+          │
+        1 │ x := if foo == bar { baz } else { qux }
+          │         ^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn undefined_variable_in_confirm_expression() {
   Test::new()
```
