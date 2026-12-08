# Preserve trailing comments on attributes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index 5adb188e..5655e4d9 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1891,6 +1891,20 @@ fn trailing_comment_recipe_with_dependencies_and_body() {
   );
 }
 
+#[test]
+fn trailing_comment_attribute() {
+  assert_dump(
+    "
+        [no-cd] # foo
+        bar:
+      ",
+    "
+        [no-cd] # foo
+        bar:
+      ",
+  );
+}
+
 #[test]
 fn multiple_trailing_comments() {
   assert_dump(
```
