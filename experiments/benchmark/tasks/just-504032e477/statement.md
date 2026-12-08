# Remove `!include` error

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/imports.rs b/tests/imports.rs
index 949ac471..7bf1f8ac 100644
--- a/tests/imports.rs
+++ b/tests/imports.rs
@@ -156,22 +156,6 @@ fn listed_recipes_in_imports_are_in_load_order() {
     .success();
 }
 
-#[test]
-fn include_error() {
-  Test::new()
-    .justfile("!include foo")
-    .stderr(
-      "
-        error: the `!include` directive has been stabilized as `import`
-         ——▶ justfile:1:1
-          │
-        1 │ !include foo
-          │ ^
-      ",
-    )
-    .failure();
-}
-
 #[test]
 fn recipes_in_import_are_overridden_by_recipes_in_parent() {
   Test::new()
diff --git a/tests/negation.rs b/tests/negation.rs
index dab9b3d8..897252d6 100644
--- a/tests/negation.rs
+++ b/tests/negation.rs
@@ -34,3 +34,21 @@ fn requires_lists_setting() {
     )
     .failure();
 }
+
+#[test]
+fn negate_include() {
+  Test::new()
+    .justfile(
+      "
+        set unstable
+        set lists
+
+        include := []
+
+        x := !include
+      ",
+    )
+    .args(["--evaluate", "x"])
+    .stdout("true")
+    .success();
+}
```
