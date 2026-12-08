# Allow lists as regex operands of `=~` and `!~`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/comparison.rs b/tests/comparison.rs
index 855bb9c9..1bbab720 100644
--- a/tests/comparison.rs
+++ b/tests/comparison.rs
@@ -80,6 +80,41 @@ fn regex_mismatch_of_empty_list_is_true() {
   assert_list_eq(r#"[] !~ ".""#, TRUE);
 }
 
+#[test]
+fn regex_match_with_list_is_true_if_any_pattern_matches() {
+  assert_list_eq(r#""foo" =~ ["x", "f."]"#, TRUE);
+}
+
+#[test]
+fn regex_match_with_list_is_false_if_no_pattern_matches() {
+  assert_list_eq(r#""foo" =~ ["x", "y"]"#, FALSE);
+}
+
+#[test]
+fn regex_match_with_empty_pattern_list_is_false() {
+  assert_list_eq(r#""foo" =~ []"#, FALSE);
+}
+
+#[test]
+fn regex_mismatch_with_list_is_true_if_no_pattern_matches() {
+  assert_list_eq(r#""foo" !~ ["x", "y"]"#, TRUE);
+}
+
+#[test]
+fn regex_mismatch_with_list_is_false_if_any_pattern_matches() {
+  assert_list_eq(r#""foo" !~ ["x", "f."]"#, FALSE);
+}
+
+#[test]
+fn regex_mismatch_with_empty_pattern_list_is_true() {
+  assert_list_eq(r#""foo" !~ []"#, TRUE);
+}
+
+#[test]
+fn regex_match_both_operands_lists() {
+  assert_list_eq(r#"["foo", "bar"] =~ ["z", "b."]"#, TRUE);
+}
+
 #[test]
 fn combined_with_and() {
   assert_list_eq(r#""foo" == "foo" && "bar" == "bar""#, TRUE);
```
