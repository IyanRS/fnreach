# Preserve CRLF when unindenting blank lines

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/string.rs b/tests/string.rs
index 8e8118a4..83e4b21e 100644
--- a/tests/string.rs
+++ b/tests/string.rs
@@ -686,3 +686,18 @@ fn unicode_escape_unterminated() {
     )
     .failure();
 }
+
+#[test]
+fn indented_string_crlf_blank_lines_keep_crlf() {
+  let test = Test::new();
+  fs::write(
+    test.justfile_path(),
+    "x := '''\r\nfoo\r\n\r\nbar\r\n'''\r\n",
+  )
+  .unwrap();
+  test
+    .args(["--evaluate", "x"])
+    .unindent_stdout(false)
+    .stdout("foo\r\n\r\nbar\r\n")
+    .success();
+}
```
