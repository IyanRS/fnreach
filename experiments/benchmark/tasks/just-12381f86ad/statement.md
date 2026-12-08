# Make `=~` and `!~` work with lists

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/comparison.rs b/tests/comparison.rs
index e27b117e..855bb9c9 100644
--- a/tests/comparison.rs
+++ b/tests/comparison.rs
@@ -50,6 +50,36 @@ fn regex_mismatch() {
   assert_list_eq(r#""foo" !~ "b.""#, TRUE);
 }
 
+#[test]
+fn regex_match_is_true_if_any_element_matches() {
+  assert_list_eq(r#"["foo", "bar"] =~ "b.""#, TRUE);
+}
+
+#[test]
+fn regex_match_is_false_if_no_element_matches() {
+  assert_list_eq(r#"["foo", "bar"] =~ "z""#, FALSE);
+}
+
+#[test]
+fn regex_match_of_empty_list_is_false() {
+  assert_list_eq(r#"[] =~ ".""#, FALSE);
+}
+
+#[test]
+fn regex_mismatch_is_true_if_no_element_matches() {
+  assert_list_eq(r#"["foo", "bar"] !~ "z""#, TRUE);
+}
+
+#[test]
+fn regex_mismatch_is_false_if_any_element_matches() {
+  assert_list_eq(r#"["foo", "bar"] !~ "b.""#, FALSE);
+}
+
+#[test]
+fn regex_mismatch_of_empty_list_is_true() {
+  assert_list_eq(r#"[] !~ ".""#, TRUE);
+}
+
 #[test]
 fn combined_with_and() {
   assert_list_eq(r#""foo" == "foo" && "bar" == "bar""#, TRUE);
```
