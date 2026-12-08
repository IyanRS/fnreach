# Don't use shebangs as doc comments

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index 412f20aa..4d602647 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1895,3 +1895,32 @@ fn trailing_comments_separated_by_blank_line() {
       ",
   );
 }
+
+#[test]
+fn first_line_shebang_is_not_a_doc_comment() {
+  assert_dump(
+    "
+      #!baz
+      foo:
+    ",
+    "
+      #!baz
+      foo:
+    ",
+  );
+
+  assert_dump(
+    "
+      foo:
+
+      #!baz
+      bar:
+    ",
+    "
+      foo:
+
+      # !baz
+      bar:
+    ",
+  );
+}
```
