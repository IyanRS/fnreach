# Don't unindent format strings twice

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format_string.rs b/tests/format_string.rs
index e02fd936..7b8c93ed 100644
--- a/tests/format_string.rs
+++ b/tests/format_string.rs
@@ -366,3 +366,10 @@ fn stray_identifier_in_interpolation_is_an_error() {
     )
     .failure();
 }
+
+#[test]
+fn indented_format_strings_are_unindented_once() {
+  assert_eval("f'''\n\n  foo\n'''", "\nfoo\n");
+  assert_eval("'''\n\n  foo\n'''", "\nfoo\n");
+  assert_eval("f'''\n\n  foo {{ 'bar' }}\n'''", "\nfoo bar\n");
+}
```
