# Add `[timestamp]` recipe attribute

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/timestamps.rs b/tests/timestamps.rs
index f202c19b..b2fb5df1 100644
--- a/tests/timestamps.rs
+++ b/tests/timestamps.rs
@@ -47,6 +47,37 @@ fn script() {
     .success();
 }
 
+#[test]
+fn attribute() {
+  Test::new()
+    .justfile(
+      "
+        [timestamp]
+        recipe:
+          echo foo
+      ",
+    )
+    .stderr_regex(concat!(r"\[\d\d:\d\d:\d\d\] echo foo", "\n"))
+    .stdout("foo\n")
+    .success();
+}
+
+#[test]
+fn attribute_script() {
+  Test::new()
+    .justfile(
+      "
+        [timestamp]
+        recipe:
+          #!/bin/sh
+          echo foo
+      ",
+    )
+    .stderr_regex(concat!(r"\[\d\d:\d\d:\d\d\] recipe", "\n"))
+    .stdout("foo\n")
+    .success();
+}
+
 #[test]
 fn format_string() {
   Test::new()
```
