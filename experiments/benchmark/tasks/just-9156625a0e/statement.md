# Resolve module aliases in `--evaluate` paths

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/evaluate.rs b/tests/evaluate.rs
index b6573c0c..3d97b9e7 100644
--- a/tests/evaluate.rs
+++ b/tests/evaluate.rs
@@ -396,3 +396,19 @@ fn evaluate_width_ignores_private_variables() {
     )
     .success();
 }
+
+#[test]
+fn evaluate_resolves_module_alias() {
+  Test::new()
+    .write("foo.just", "x := 'bar'\n")
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo
+      ",
+    )
+    .args(["--evaluate", "f::x"])
+    .stdout("bar")
+    .success();
+}
```
