# Allow escaping CRLF in strings

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/string.rs b/tests/string.rs
index 3e37195c..8e8118a4 100644
--- a/tests/string.rs
+++ b/tests/string.rs
@@ -132,6 +132,45 @@ a:"#,
     .failure();
 }
 
+#[test]
+fn cooked_string_crlf_line_continuation() {
+  Test::new()
+    .justfile("x := \"a\\\r\nb\"")
+    .args(["--evaluate", "x"])
+    .stdout("ab")
+    .success();
+}
+
+#[test]
+fn escaped_carriage_return_without_line_feed_is_an_error() {
+  Test::new()
+    .justfile("x := \"a\\\rb\"")
+    .stderr(
+      "error: `\\\\r` is not a valid escape sequence
+ ——▶ justfile:1:6
+  │
+1 │ x := \"a\\\rb\"
+  │      ^^^^^
+",
+    )
+    .failure();
+}
+
+#[test]
+fn escaped_carriage_return_at_end_of_string_is_an_error() {
+  Test::new()
+    .justfile("x := \"a\\\r\"")
+    .stderr(
+      "error: `\\\\r` is not a valid escape sequence
+ ——▶ justfile:1:6
+  │
+1 │ x := \"a\\\r\"
+  │      ^^^^
+",
+    )
+    .failure();
+}
+
 #[test]
 fn error_line_after_multiline_raw_string() {
   Test::new()
```
