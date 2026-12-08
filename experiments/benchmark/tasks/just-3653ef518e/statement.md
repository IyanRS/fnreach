# Add `split()` function

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lists.rs b/tests/lists.rs
index 7c43a844..a009c791 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -117,6 +117,11 @@ fn join_list_joins_lists_with_spaces() {
   assert_list_eq("join_list(['bar', 'baz'])", r#""bar baz""#);
 }
 
+#[test]
+fn join_list_joins_with_separator() {
+  assert_list_eq("join_list(['bar', 'baz'], ', ')", r#""bar, baz""#);
+}
+
 #[test]
 fn join_list_requires_lists_setting() {
   Test::new()
@@ -134,6 +139,100 @@ fn join_list_requires_lists_setting() {
     .failure();
 }
 
+#[test]
+fn join_list_separator_must_not_be_a_list() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo:
+          @echo {{ join_list(['bar', 'baz'], [',', ';']) }}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr(
+      r#"
+        error: list value [",", ";"] passed to `join_list()`
+        the behavior of lists with many built-in functions is undecided
+        see https://github.com/casey/just#lists
+         ——▶ justfile:4:12
+          │
+        4 │   @echo {{ join_list(['bar', 'baz'], [',', ';']) }}
+          │            ^^^^^^^^^
+      "#,
+    )
+    .failure();
+}
+
+#[test]
+fn split_splits_string_on_separator() {
+  assert_list_eq("split('foo,bar,baz', ',')", r#"["foo", "bar", "baz"]"#);
+}
+
+#[test]
+fn split_of_string_not_containing_separator_is_single_element() {
+  assert_list_eq("split('foo', ',')", r#""foo""#);
+}
+
+#[test]
+fn split_keeps_empty_elements_with_explicit_separator() {
+  assert_list_eq("split('foo,,bar,', ',')", r#"["foo", "", "bar", ""]"#);
+}
+
+#[test]
+fn split_without_separator_splits_on_whitespace() {
+  assert_list_eq("split('  foo \t bar  baz ')", r#"["foo", "bar", "baz"]"#);
+}
+
+#[test]
+fn split_without_separator_of_whitespace_is_empty() {
+  assert_list_eq("split('  \t ')", "[]");
+}
+
+#[test]
+fn split_requires_lists_setting() {
+  Test::new()
+    .justfile(r#"x := split("foo", ",")"#)
+    .args(["--evaluate", "x"])
+    .stderr(
+      r#"
+        error: the `split()` function requires `set lists`
+         ——▶ justfile:1:6
+          │
+        1 │ x := split("foo", ",")
+          │      ^^^^^
+      "#,
+    )
+    .failure();
+}
+
+#[test]
+fn split_argument_must_not_be_a_list() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo:
+          @echo {{ split(['bar', 'baz'], ',') }}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr(
+      r#"
+        error: list value ["bar", "baz"] passed to `split()`
+        the behavior of lists with many built-in functions is undecided
+        see https://github.com/casey/just#lists
+         ——▶ justfile:4:12
+          │
+        4 │   @echo {{ split(['bar', 'baz'], ',') }}
+          │            ^^^^^
+      "#,
+    )
+    .failure();
+}
+
 #[test]
 fn dependency_arguments_join_lists_without_lists_setting() {
   Test::new()
```
