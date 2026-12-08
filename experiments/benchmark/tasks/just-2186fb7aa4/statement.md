# Report correct final recipe in circular dependencies

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/misc.rs b/tests/misc.rs
index d868a76a..b63af390 100644
--- a/tests/misc.rs
+++ b/tests/misc.rs
@@ -1565,6 +1565,28 @@ fn long_circular_recipe_dependency() {
     .failure();
 }
 
+#[test]
+fn circular_recipe_dependency_entered_from_outside() {
+  Test::new()
+    .justfile(
+      "
+        a: b
+        b: c
+        c: b
+      ",
+    )
+    .stderr(
+      "
+        error: recipe `c` has circular dependency `b -> c -> b`
+         ——▶ justfile:3:4
+          │
+        3 │ c: b
+          │    ^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn variable_self_dependency() {
   Test::new()
```
