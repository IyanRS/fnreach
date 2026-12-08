# Print formatted justfile to stdout when source is stdin

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index be8dc9ab..20f64269 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -37,6 +37,38 @@ fn check_ok() {
     .success();
 }
 
+#[test]
+fn from_stdin() {
+  Test::new()
+    .no_justfile()
+    .args(["--fmt", "--justfile", "-"])
+    .stdin("x:=``\n")
+    .stdout("x := ``\n")
+    .test_round_trip(false)
+    .success();
+}
+
+#[test]
+fn check_from_stdin() {
+  Test::new()
+    .no_justfile()
+    .args(["--fmt", "--check", "--justfile", "-"])
+    .stdin("x:=``\n")
+    .stdout(
+      "
+        -x:=``
+        +x := ``
+      ",
+    )
+    .stderr(
+      "
+        error: formatted justfile differs from original
+      ",
+    )
+    .test_round_trip(false)
+    .failure();
+}
+
 #[test]
 fn check_found_diff() {
   Test::new()
```
