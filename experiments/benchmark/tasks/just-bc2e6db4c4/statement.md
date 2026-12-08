# Display correct mismatched delimiter in format string

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format_string.rs b/tests/format_string.rs
index eb301faf..1ba51b16 100644
--- a/tests/format_string.rs
+++ b/tests/format_string.rs
@@ -306,3 +306,24 @@ fn unterminated_format_string_error() {
     )
     .failure();
 }
+
+#[test]
+fn mismatched_closing_delimiter_in_format_string() {
+  Test::new()
+    .justfile(
+      "
+        foo := f'{{ )
+        bar:
+      ",
+    )
+    .stderr(
+      "
+        error: mismatched closing delimiter `)`, did you mean to close the `{{` on line 1?
+         ——▶ justfile:1:13
+          │
+        1 │ foo := f'{{ )
+          │             ^
+      ",
+    )
+    .failure();
+}
```
