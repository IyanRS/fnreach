# Check structural equality in `!=` and `==`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/comparison.rs b/tests/comparison.rs
index 15d39f3c..e27b117e 100644
--- a/tests/comparison.rs
+++ b/tests/comparison.rs
@@ -20,6 +20,26 @@ fn inequality_false() {
   assert_list_eq(r#""foo" != "foo""#, FALSE);
 }
 
+#[test]
+fn list_equality_is_structural() {
+  assert_list_eq(r#"["foo", "bar"] == ["foo", "bar"]"#, TRUE);
+}
+
+#[test]
+fn equality_distinguishes_element_boundaries() {
+  assert_list_eq(r#"["foo", "bar"] == ["foo bar"]"#, FALSE);
+}
+
+#[test]
+fn inequality_distinguishes_element_boundaries() {
+  assert_list_eq(r#"["foo", "bar"] != ["foo bar"]"#, TRUE);
+}
+
+#[test]
+fn empty_list_does_not_equal_empty_string() {
+  assert_list_eq(r#"[] == """#, FALSE);
+}
+
 #[test]
 fn regex_match() {
   assert_list_eq(r#""foo" =~ "f.""#, TRUE);
```
