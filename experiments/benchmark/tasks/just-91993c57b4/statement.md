# Add stream gates to `style()`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/style.rs b/tests/style.rs
index 0675bd27..4db890ab 100644
--- a/tests/style.rs
+++ b/tests/style.rs
@@ -189,6 +189,37 @@ fn style_rgb() {
   case("bg:#f0a", "48;2;255;0;170");
 }
 
+#[test]
+fn style_stream() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        x := style(['red', 'stdout'], 'foo')
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--color", "always", "--evaluate", "x"])
+    .stdout("\x1b[31mfoo\x1b[0m")
+    .unindent_stdout(false)
+    .success();
+
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        x := style(['red', 'stdout'], 'foo')
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--color", "never", "--evaluate", "x"])
+    .stdout("foo")
+    .unindent_stdout(false)
+    .success();
+}
+
 #[test]
 fn style_prefix_without_text() {
   assert_eval("style('red')", "\x1b[31m");
```
