# Blame second recipe for duplicate `[default]` attribute

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/default.rs b/tests/default.rs
index f7b592a9..a0137dd2 100644
--- a/tests/default.rs
+++ b/tests/default.rs
@@ -31,16 +31,41 @@ fn default_attribute_may_only_appear_once_per_justfile() {
     )
     .stderr(
       "
-        error: recipe `foo` has duplicate `[default]` attribute, which may only appear once per module
-         ——▶ justfile:2:1
+        error: recipe `bar` has duplicate `[default]` attribute, which may only appear once per module
+         ——▶ justfile:5:1
           │
-        2 │ foo:
+        5 │ bar:
           │ ^^^
       "
     )
     .failure();
 }
 
+#[test]
+fn duplicate_default_attribute_blames_source_later_recipe() {
+  Test::new()
+    .justfile(
+      "
+        [default]
+        bar:
+
+        [default]
+        foo:
+      ",
+    )
+    .arg("--summary")
+    .stderr(
+      "
+        error: recipe `foo` has duplicate `[default]` attribute, which may only appear once per module
+         ——▶ justfile:5:1
+          │
+        5 │ foo:
+          │ ^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn default_list_lists_recipes() {
   Test::new()
```
