# Add `bool()` function

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/booleans.rs b/tests/booleans.rs
index bf4a469c..0591cfc8 100644
--- a/tests/booleans.rs
+++ b/tests/booleans.rs
@@ -1,5 +1,84 @@
 use super::*;
 
+#[test]
+fn bool_true_values() {
+  assert_list_eq(r#"bool("1")"#, TRUE);
+  assert_list_eq(r#"bool("true")"#, TRUE);
+}
+
+#[test]
+fn bool_false_values() {
+  assert_list_eq("bool([])", FALSE);
+  assert_list_eq(r#"bool("")"#, FALSE);
+  assert_list_eq(r#"bool("0")"#, FALSE);
+  assert_list_eq(r#"bool("false")"#, FALSE);
+}
+
+#[test]
+fn bool_invalid_value() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        x := bool('foo')
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--evaluate", "x"])
+    .stderr(
+      "
+        error: call to function `bool` failed: `foo` is not a valid boolean string
+         ——▶ justfile:3:6
+          │
+        3 │ x := bool('foo')
+          │      ^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn bool_requires_lists_setting() {
+  Test::new()
+    .justfile("x := bool('true')")
+    .args(["--evaluate", "x"])
+    .stderr(
+      "
+        error: the `bool()` function requires `set lists`
+         ——▶ justfile:1:6
+          │
+        1 │ x := bool('true')
+          │      ^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn bool_multiple_elements() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        x := bool(['foo', 'bar'])
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--evaluate", "x"])
+    .stderr(
+      "
+        error: call to function `bool` failed: multi-element lists cannot be converted into booleans
+         ——▶ justfile:3:6
+          │
+        3 │ x := bool(['foo', 'bar'])
+          │      ^^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn path_exists_true_is_true_string() {
   assert_list_eq("path_exists(justfile())", TRUE);
```
