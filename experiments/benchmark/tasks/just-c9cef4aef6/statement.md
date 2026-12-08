# Report disabled recipes and aliases in `--show` and `--usage`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/show.rs b/tests/show.rs
index 79be1322..767d8656 100644
--- a/tests/show.rs
+++ b/tests/show.rs
@@ -268,3 +268,37 @@ fn show_prints_doc_attribute_without_doc_comment() {
     )
     .success();
 }
+
+#[test]
+fn show_recipe_disabled_by_absent_module() {
+  Test::new()
+    .justfile(
+      "
+        mod? foo
+
+        bar: foo::baz
+          @echo bar
+      ",
+    )
+    .args(["--show", "bar"])
+    .stderr("error: recipe `bar` depends on absent module `foo`\n")
+    .failure();
+}
+
+#[test]
+fn show_alias_disabled_by_absent_module() {
+  Test::new()
+    .justfile(
+      "
+        mod? foo
+
+        alias b := bar
+
+        bar: foo::baz
+          @echo bar
+      ",
+    )
+    .args(["--show", "b"])
+    .stderr("error: alias `b` depends on absent module `foo`\n")
+    .failure();
+}
```
