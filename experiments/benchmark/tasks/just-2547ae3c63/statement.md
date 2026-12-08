# Show dependency paths

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/show.rs b/tests/show.rs
index 037c50ba..b78cf7ae 100644
--- a/tests/show.rs
+++ b/tests/show.rs
@@ -200,3 +200,31 @@ fn show_recipe_in_search_directory() {
     .stdout("foo:\n    @echo ROOT\n")
     .success();
 }
+
+#[test]
+fn show_cross_module_dependencies() {
+  Test::new()
+    .justfile(
+      "
+        mod sub
+
+        foo: sub::deep
+            @echo foo
+      ",
+    )
+    .write(
+      "sub.just",
+      "
+        deep:
+            @echo deep
+      ",
+    )
+    .args(["--show", "foo"])
+    .stdout(
+      "
+        foo: sub::deep
+            @echo foo
+      ",
+    )
+    .success();
+}
```
