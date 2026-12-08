# Include doc comments and attributes in `--show`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/show.rs b/tests/show.rs
index b78cf7ae..79be1322 100644
--- a/tests/show.rs
+++ b/tests/show.rs
@@ -228,3 +228,43 @@ fn show_cross_module_dependencies() {
     )
     .success();
 }
+
+#[test]
+fn show_prints_doc_comment_and_attributes() {
+  Test::new()
+    .justfile(
+      "
+        # baz
+        [no-cd]
+        foo:
+      ",
+    )
+    .args(["--show", "foo"])
+    .stdout(
+      "
+        # baz
+        [no-cd]
+        foo:
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn show_prints_doc_attribute_without_doc_comment() {
+  Test::new()
+    .justfile(
+      "
+        [doc('bar')]
+        foo:
+      ",
+    )
+    .args(["--show", "foo"])
+    .stdout(
+      "
+        [doc('bar')]
+        foo:
+      ",
+    )
+    .success();
+}
```
