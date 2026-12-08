# Trim non-cycle prefix from circular variable dependency errors

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/misc.rs b/tests/misc.rs
index e939225d..4c7fe086 100644
--- a/tests/misc.rs
+++ b/tests/misc.rs
@@ -1643,6 +1643,28 @@ fn variable_circular_dependency_with_additional_variable() {
     .failure();
 }
 
+#[test]
+fn exclude_non_cycle_prefix_from_circular_variable_dependency_error() {
+  Test::new()
+    .justfile(
+      "
+        a := b
+        b := c
+        c := b
+      ",
+    )
+    .stderr(
+      "
+        error: variable `b` depends on its own value: `b -> c -> b`
+         ——▶ justfile:2:1
+          │
+        2 │ b := c
+          │ ^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn plus_variadic_recipe() {
   Test::new()
```
