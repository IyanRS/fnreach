# Error on end-of-file after backslash

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/parser.rs b/tests/parser.rs
index d60b48ae..c41c3bcc 100644
--- a/tests/parser.rs
+++ b/tests/parser.rs
@@ -44,3 +44,19 @@ fn attribute_without_item() {
     )
     .failure();
 }
+
+#[test]
+fn backslash_eof() {
+  Test::new()
+    .justfile("foo:\n\\")
+    .stderr(
+      "
+        error: expected escape sequence but found end-of-file
+         ——▶ justfile:2:1
+          │
+        2 │ \\
+          │ ^
+      ",
+    )
+    .failure();
+}
```
