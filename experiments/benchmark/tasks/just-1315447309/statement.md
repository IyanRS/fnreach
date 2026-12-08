# Make `assert()` evaluate to `"true"` when `set lists` is enabled

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/assertions.rs b/tests/assertions.rs
index e1e7ce7a..0dd74483 100644
--- a/tests/assertions.rs
+++ b/tests/assertions.rs
@@ -32,3 +32,36 @@ fn assert_fail() {
     )
     .failure();
 }
+
+#[test]
+fn assert_true_with_lists() {
+  assert_list_eq("assert('a' == 'a', 'fail')", TRUE);
+}
+
+#[test]
+fn assert_empty_string_without_lists() {
+  Test::new()
+    .justfile("x := assert('a' == 'a', 'fail')")
+    .args(["--evaluate", "x"])
+    .stdout("")
+    .unindent_stdout(false)
+    .success();
+}
+
+#[test]
+fn assert_true_in_setting_with_lists() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-filename := assert('a' == 'a', 'fail')
+
+        foo:
+          @echo $KEY
+      ",
+    )
+    .write("true", "KEY=VAR\n")
+    .env("JUST_UNSTABLE", "1")
+    .stdout("VAR\n")
+    .success();
+}
```
