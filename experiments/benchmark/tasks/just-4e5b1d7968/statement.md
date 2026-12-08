# Add `show()` function

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/functions.rs b/tests/functions.rs
index 3da2ccd6..1f9166c0 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -746,6 +746,48 @@ fn prepend() {
   );
 }
 
+#[test]
+fn show_string() {
+  assert_eval_eq(r#"show("foo")"#, r#""foo""#);
+}
+
+#[test]
+fn show_escapes_contents() {
+  assert_eval_eq(r#"show("a\tb\"c")"#, r#""a\tb\"c""#);
+}
+
+#[test]
+fn show_list() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        x := show(["foo", "bar baz", "qux"])
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--evaluate", "x"])
+    .stdout(r#"["foo", "bar baz", "qux"]"#)
+    .success();
+}
+
+#[test]
+fn show_empty_list() {
+  Test::new()
+    .justfile(
+      r"
+        set lists
+
+        x := show([])
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--evaluate", "x"])
+    .stdout("[]")
+    .success();
+}
+
 #[test]
 fn join_unix() {
   if cfg!(windows) {
```
