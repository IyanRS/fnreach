# Skip private variables when calculating `--evaluate` padding

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/evaluate.rs b/tests/evaluate.rs
index db7e35b2..b6573c0c 100644
--- a/tests/evaluate.rs
+++ b/tests/evaluate.rs
@@ -376,3 +376,23 @@ fn format_shell_dashes_in_variables_are_replaced_with_underscores() {
     )
     .success();
 }
+
+#[test]
+fn evaluate_width_ignores_private_variables() {
+  Test::new()
+    .arg("--evaluate")
+    .justfile(
+      "
+        foo := _some_long_private_name
+        _some_long_private_name := 'one'
+        bar := 'two'
+      ",
+    )
+    .stdout(
+      r#"
+        bar := "two"
+        foo := "one"
+      "#,
+    )
+    .success();
+}
```
