# Don't print parenthesis around dependencies without arguments

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/show.rs b/tests/show.rs
index dc429a61..c427276e 100644
--- a/tests/show.rs
+++ b/tests/show.rs
@@ -294,6 +294,28 @@ fn show_prints_doc_attribute_without_doc_comment() {
     .success();
 }
 
+#[test]
+fn show_prints_bare_dependency_on_parameterized_recipe_without_parentheses() {
+  Test::new()
+    .justfile(
+      "
+        foo bar='baz':
+            @echo {{ bar }}
+
+        baz: foo
+            @echo baz
+      ",
+    )
+    .args(["--show", "baz"])
+    .stdout(
+      "
+        baz: foo
+            @echo baz
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn show_recipe_disabled_by_absent_module() {
   Test::new()
```
