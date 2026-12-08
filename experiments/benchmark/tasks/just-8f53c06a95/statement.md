# `assert(condition)` evaluates to `condition`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/assertions.rs b/tests/assertions.rs
index 0dd74483..9d3eec16 100644
--- a/tests/assertions.rs
+++ b/tests/assertions.rs
@@ -34,8 +34,8 @@ fn assert_fail() {
 }
 
 #[test]
-fn assert_true_with_lists() {
-  assert_list_eq("assert('a' == 'a', 'fail')", TRUE);
+fn assert_evaluates_to_condition_with_lists() {
+  assert_list_eq("assert(['foo', 'bar'], 'fail')", r#"["foo", "bar"]"#);
 }
 
 #[test]
```
