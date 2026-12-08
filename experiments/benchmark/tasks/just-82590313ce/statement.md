# Handle unterminated format string

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format_string.rs b/tests/format_string.rs
index 9ca07ab5..eb301faf 100644
--- a/tests/format_string.rs
+++ b/tests/format_string.rs
@@ -290,3 +290,19 @@ fn format_string_followed_by_recipe() {
     )
     .success();
 }
+
+#[test]
+fn unterminated_format_string_error() {
+  Test::new()
+    .justfile("x := f'{{}}")
+    .stderr(
+      "
+        error: unterminated string
+         ——▶ justfile:1:10
+          │
+        1 │ x := f'{{}}
+          │          ^^
+      ",
+    )
+    .failure();
+}
```
