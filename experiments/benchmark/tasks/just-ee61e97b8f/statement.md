# Forbid format-string backticks

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format_string.rs b/tests/format_string.rs
index 1ba51b16..2d9c0e9b 100644
--- a/tests/format_string.rs
+++ b/tests/format_string.rs
@@ -327,3 +327,19 @@ fn mismatched_closing_delimiter_in_format_string() {
     )
     .failure();
 }
+
+#[test]
+fn format_backticks_are_forbidden() {
+  Test::new()
+    .justfile("foo := f`echo {{ arch() }}`")
+    .stderr(
+      "
+        error: expected '&&', '!=', '!~', '||', comment, end of file, end of line, '==', '=~', '(', '+', '++', or '/', but found backtick
+         ——▶ justfile:1:9
+          │
+        1 │ foo := f`echo {{ arch() }}`
+          │         ^^^^^^^^^^^^^^^^^^^
+      ",
+    )
+    .failure();
+}
```
