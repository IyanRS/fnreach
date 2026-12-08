# Print full recipe path for alias targets in `--show` and `--usage`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/show.rs b/tests/show.rs
index 767d8656..dc429a61 100644
--- a/tests/show.rs
+++ b/tests/show.rs
@@ -229,6 +229,31 @@ fn show_cross_module_dependencies() {
     .success();
 }
 
+#[test]
+fn show_prints_full_recipe_path_for_cross_module_alias() {
+  Test::new()
+    .write("foo.just", "bar:\n  @echo SUB\n")
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo::bar
+
+        bar:
+          @echo ROOT
+      ",
+    )
+    .args(["--show", "f"])
+    .stdout(
+      "
+        alias f := foo::bar
+        bar:
+            @echo SUB
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn show_prints_doc_comment_and_attributes() {
   Test::new()
```
