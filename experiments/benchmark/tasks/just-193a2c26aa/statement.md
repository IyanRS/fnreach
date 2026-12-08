# Reject shell-expanded string identifier in format string interpolation

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format_string.rs b/tests/format_string.rs
index 2d9c0e9b..e02fd936 100644
--- a/tests/format_string.rs
+++ b/tests/format_string.rs
@@ -343,3 +343,26 @@ fn format_backticks_are_forbidden() {
     )
     .failure();
 }
+
+#[test]
+fn stray_identifier_in_interpolation_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        a := 'A'
+        x := f'{{ a x }}plain'
+      ",
+    )
+    .args(["--evaluate", "x"])
+    .stderr(
+      "
+        error: expected '&&', '!=', '!~', '||', '==', '=~', format string continue, format string end, '(', '+', '++', or \
+       '/', but found identifier
+         ——▶ justfile:2:13
+          │
+        2 │ x := f'{{ a x }}plain'
+          │             ^
+      ",
+    )
+    .failure();
+}
```
