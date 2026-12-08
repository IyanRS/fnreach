# Reject duplicate function parameters

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/function_definitions.rs b/tests/function_definitions.rs
index c224f9e0..25077908 100644
--- a/tests/function_definitions.rs
+++ b/tests/function_definitions.rs
@@ -30,6 +30,31 @@ fn redefinition() {
     .failure();
 }
 
+#[test]
+fn duplicate_parameter() {
+  Test::new()
+    .justfile(
+      "
+        f(a, a) := a
+
+        foo:
+          @echo {{ f('1', '2') }}
+      ",
+    )
+    .stderr(
+      "
+        error: function `f` has duplicate parameter `a`
+         ——▶ justfile:1:6
+          │
+        1 │ f(a, a) := a
+          │      ^
+      ",
+    )
+    .unstable()
+    .arg("foo")
+    .failure();
+}
+
 #[test]
 fn wrong_argument_count() {
   Test::new()
```
