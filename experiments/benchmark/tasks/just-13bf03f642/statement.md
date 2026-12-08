# Add format argument to `[timestamp]` attribute

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/timestamps.rs b/tests/timestamps.rs
index b2fb5df1..e51c52e9 100644
--- a/tests/timestamps.rs
+++ b/tests/timestamps.rs
@@ -62,6 +62,38 @@ fn attribute() {
     .success();
 }
 
+#[test]
+fn attribute_format() {
+  Test::new()
+    .justfile(
+      "
+        [timestamp('%H:%M:%S%.3f')]
+        recipe:
+          echo foo
+      ",
+    )
+    .stderr_regex(concat!(r"\[\d\d:\d\d:\d\d\.\d\d\d\] echo foo", "\n"))
+    .stdout("foo\n")
+    .success();
+}
+
+#[test]
+fn attribute_format_expression() {
+  Test::new()
+    .justfile(
+      "
+        format := '%H:%M:%S' + '%.3f'
+
+        [timestamp(format)]
+        recipe:
+          echo foo
+      ",
+    )
+    .stderr_regex(concat!(r"\[\d\d:\d\d:\d\d\.\d\d\d\] echo foo", "\n"))
+    .stdout("foo\n")
+    .success();
+}
+
 #[test]
 fn attribute_script() {
   Test::new()
```
