# Accept multiple `,`-separated values in `--justfile-name`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/search.rs b/tests/search.rs
index 2884684a..8f17a7e1 100644
--- a/tests/search.rs
+++ b/tests/search.rs
@@ -239,6 +239,38 @@ fn justfile_name_skips_default_justfile() {
     .success();
 }
 
+#[test]
+fn justfile_name_may_be_repeated() {
+  Test::new()
+    .write(
+      "bar",
+      "
+        default:
+        \techo ok
+      ",
+    )
+    .args(["--justfile-name", "foo", "--justfile-name", "bar"])
+    .stderr("echo ok\n")
+    .stdout("ok\n")
+    .success();
+}
+
+#[test]
+fn justfile_name_accepts_comma_separated_values() {
+  Test::new()
+    .write(
+      "bar",
+      "
+        default:
+        \techo ok
+      ",
+    )
+    .args(["--justfile-name", "foo,bar"])
+    .stderr("echo ok\n")
+    .stdout("ok\n")
+    .success();
+}
+
 #[test]
 fn justfile_symlink_parent() {
   Test::new()
```
