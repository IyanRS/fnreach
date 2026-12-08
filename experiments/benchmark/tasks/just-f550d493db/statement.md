# Add `len()` function

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lists.rs b/tests/lists.rs
index eb848bd8..da6c7690 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -1091,3 +1091,22 @@ fn list_in_setting_value_points_at_setting_name() {
     )
     .failure();
 }
+
+#[test]
+fn len() {
+  #[track_caller]
+  fn case(expression: &str, expected: &str) {
+    Test::new()
+      .justfile(format!("set lists\nx := len({expression})"))
+      .unstable()
+      .args(["--evaluate", "x"])
+      .stdout(expected)
+      .success();
+  }
+
+  case("[]", "0");
+  case("''", "1");
+  case("'foo'", "1");
+  case("['foo']", "1");
+  case("['foo', 'bar']", "2");
+}
```
