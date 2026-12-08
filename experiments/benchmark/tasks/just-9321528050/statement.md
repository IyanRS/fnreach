# Add support for RGB and fixed colors to `style()`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/style.rs b/tests/style.rs
index e9dc627e..9854d5ac 100644
--- a/tests/style.rs
+++ b/tests/style.rs
@@ -155,6 +155,40 @@ fn style_last_wins() {
     .success();
 }
 
+#[test]
+fn style_fixed() {
+  #[track_caller]
+  fn case(name: &str, code: &str) {
+    assert_eval_eq(
+      &format!("style('{name}', 'foo')"),
+      &format!("\x1b[{code}mfoo\x1b[0m"),
+    );
+  }
+
+  case("0", "38;5;0");
+  case("255", "38;5;255");
+  case("fg:5", "38;5;5");
+  case("bg:200", "48;5;200");
+}
+
+#[test]
+fn style_rgb() {
+  #[track_caller]
+  fn case(name: &str, code: &str) {
+    assert_eval_eq(
+      &format!("style('{name}', 'foo')"),
+      &format!("\x1b[{code}mfoo\x1b[0m"),
+    );
+  }
+
+  case("#ff8800", "38;2;255;136;0");
+  case("fg:#ff8800", "38;2;255;136;0");
+  case("bg:#04b575", "48;2;4;181;117");
+  case("#abc", "38;2;170;187;204");
+  case("fg:#abc", "38;2;170;187;204");
+  case("bg:#f0a", "48;2;255;0;170");
+}
+
 #[test]
 fn style_prefix_without_text() {
   assert_eval_eq("style('red')", "\x1b[31m");
```
