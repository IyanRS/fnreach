# Handle timestamp formatting errors

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/datetime.rs b/tests/datetime.rs
index 40d52d1b..8083972f 100644
--- a/tests/datetime.rs
+++ b/tests/datetime.rs
@@ -31,6 +31,30 @@ fn invalid_format_string_error() {
   Test::new()
     .justfile("x := datetime('%!')")
     .args(["--evaluate", "x"])
-    .stderr_regex("error: call to function `datetime` failed: invalid format string `%!`: .*\n")
+    .stderr(
+      "
+        error: call to function `datetime` failed: failed to parse time format string `%!`: bad or unsupported format string
+         ——▶ justfile:1:6
+          │
+        1 │ x := datetime('%!')
+          │      ^^^^^^^^
+      ")
+    .failure();
+}
+
+#[test]
+fn parse_only_specifier_error() {
+  Test::new()
+    .justfile("x := datetime('%#z')")
+    .arg("--evaluate")
+    .stderr(
+      "
+        error: call to function `datetime` failed: failed to format time with format string `%#z`
+         ——▶ justfile:1:6
+          │
+        1 │ x := datetime('%#z')
+          │      ^^^^^^^^
+      ",
+    )
     .failure();
 }
diff --git a/tests/timestamps.rs b/tests/timestamps.rs
index 2e6d6ee9..f202c19b 100644
--- a/tests/timestamps.rs
+++ b/tests/timestamps.rs
@@ -61,3 +61,17 @@ fn format_string() {
     .stdout("one\n")
     .success();
 }
+
+#[test]
+fn invalid_format_string_error() {
+  Test::new()
+    .justfile(
+      "
+        foo:
+          @echo bar
+      ",
+    )
+    .args(["--timestamp", "--timestamp-format", "%Q", "foo"])
+    .stderr("error: failed to parse time format string `%Q`: bad or unsupported format string\n")
+    .failure();
+}
```
