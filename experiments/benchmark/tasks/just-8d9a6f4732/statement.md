# Format justfile with no items as empty string

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index fe5682aa..0b627867 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1978,3 +1978,11 @@ fn crlf_blank_lines_between_recipes_are_preserved() {
     .expect_file("justfile", "a:\n    echo a\n\nb:\n    echo b\n")
     .success();
 }
+
+#[test]
+fn allow_empty_justfile() {
+  Test::new()
+    .justfile("")
+    .args(["--fmt", "--check"])
+    .success();
+}
```
