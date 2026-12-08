# Allow omitting `assert()` message

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/assertions.rs b/tests/assertions.rs
index 9d3eec16..acd23d31 100644
--- a/tests/assertions.rs
+++ b/tests/assertions.rs
@@ -38,6 +38,42 @@ fn assert_evaluates_to_condition_with_lists() {
   assert_list_eq("assert(['foo', 'bar'], 'fail')", r#"["foo", "bar"]"#);
 }
 
+#[test]
+fn assert_message_may_be_omitted() {
+  Test::new()
+    .justfile("x := assert('a' == 'a')")
+    .args(["--evaluate", "x"])
+    .stdout("")
+    .unindent_stdout(false)
+    .success();
+}
+
+#[test]
+fn assert_without_message_reports_condition() {
+  Test::new()
+    .justfile(
+      "
+        foo:
+          {{ assert('a' != 'a') }}
+      ",
+    )
+    .stderr(
+      "
+        error: assert failed: `'a' != 'a'`
+         ——▶ justfile:2:6
+          │
+        2 │   {{ assert('a' != 'a') }}
+          │      ^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn assert_without_message_evaluates_to_condition_with_lists() {
+  assert_list_eq("assert(['foo', 'bar'])", r#"["foo", "bar"]"#);
+}
+
 #[test]
 fn assert_empty_string_without_lists() {
   Test::new()
```
