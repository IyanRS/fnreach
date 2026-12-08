# Trim and ignore empty doc comments

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/list.rs b/tests/list.rs
index 0aaecd40..6d12fca0 100644
--- a/tests/list.rs
+++ b/tests/list.rs
@@ -604,3 +604,41 @@ fn doc_above_wide_signature() {
     )
     .success();
 }
+
+#[test]
+fn empty_doc_comments_are_ignored() {
+  Test::new()
+    .justfile(
+      "
+        #\t
+        foo bar:
+      ",
+    )
+    .arg("--list")
+    .stdout(
+      "
+        Available recipes:
+            foo bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn empty_doc_attributes_are_ignored() {
+  Test::new()
+    .justfile(
+      "
+        [doc(' ')]
+        foo bar:
+      ",
+    )
+    .arg("--list")
+    .stdout(
+      "
+        Available recipes:
+            foo bar
+      ",
+    )
+    .success();
+}
```
