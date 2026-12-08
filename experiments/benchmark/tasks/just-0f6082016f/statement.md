# `split('')` splits into characters

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lists.rs b/tests/lists.rs
index 6effab64..eb848bd8 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -180,6 +180,11 @@ fn split_keeps_empty_elements_with_explicit_separator() {
   assert_list("split('foo,,bar,', ',')", r#"["foo", "", "bar", ""]"#);
 }
 
+#[test]
+fn split_on_empty_separator_splits_into_characters() {
+  assert_list("split('abc', '')", r#"["a", "b", "c"]"#);
+}
+
 #[test]
 fn split_without_separator_splits_on_whitespace() {
   assert_list("split('  foo \t bar  baz ')", r#"["foo", "bar", "baz"]"#);
```
