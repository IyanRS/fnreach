# Resolve references in module `[doc]` attributes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/modules.rs b/tests/modules.rs
index c86baf0a..344d9c1a 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -1623,6 +1623,29 @@ fn doc_attribute_on_module_may_be_expression() {
     .success();
 }
 
+#[test]
+fn variables_in_doc_attributes_are_resolved() {
+  Test::new()
+    .write("foo.just", "")
+    .justfile(
+      "
+        [doc(bar)]
+        mod foo
+      ",
+    )
+    .arg("--list")
+    .stderr(
+      "
+        error: variable `bar` not defined
+         ——▶ justfile:1:6
+          │
+        1 │ [doc(bar)]
+          │      ^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn group_attribute_on_module() {
   Test::new()
```
