# Don't accept option arguments starting with `-=` or `--=`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/options.rs b/tests/options.rs
index e37b0837..35493b9f 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -646,6 +646,36 @@ fn unknown_options_are_an_error() {
     .failure();
 }
 
+#[test]
+fn dash_equals_argument_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long='bar')]
+        @foo bar='baz' *rest:
+          echo bar={{bar}} rest={{rest}}
+      ",
+    )
+    .args(["foo", "-=qux"])
+    .stderr("error: argument `-=qux` is not a valid option\n")
+    .failure();
+}
+
+#[test]
+fn dash_dash_equals_argument_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long='bar')]
+        @foo bar='baz' *rest:
+          echo bar={{bar}} rest={{rest}}
+      ",
+    )
+    .args(["foo", "--=qux"])
+    .stderr("error: argument `--=qux` is not a valid option\n")
+    .failure();
+}
+
 #[test]
 fn missing_required_options_are_an_error() {
   Test::new()
```
