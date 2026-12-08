# Preserve blank CRLF lines between recipes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index f3a4e349..2016b537 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1938,3 +1938,18 @@ fn empty_doc_comment_has_no_trailing_space() {
     ",
   );
 }
+
+#[test]
+fn crlf_blank_lines_between_recipes_are_preserved() {
+  let test = Test::new();
+  fs::write(
+    test.justfile_path(),
+    "a:\r\n echo a\r\n\r\nb:\r\n echo b\r\n",
+  )
+  .unwrap();
+  test
+    .arg("--fmt")
+    .stderr_regex(".*")
+    .expect_file("justfile", "a:\n    echo a\n\nb:\n    echo b\n")
+    .success();
+}
```
