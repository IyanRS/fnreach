# Don't add trailing space to empty doc comments

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index 4d602647..f3a4e349 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1924,3 +1924,17 @@ fn first_line_shebang_is_not_a_doc_comment() {
     ",
   );
 }
+
+#[test]
+fn empty_doc_comment_has_no_trailing_space() {
+  assert_dump(
+    "
+      #
+      foo:
+    ",
+    "
+      #
+      foo:
+    ",
+  );
+}
```
