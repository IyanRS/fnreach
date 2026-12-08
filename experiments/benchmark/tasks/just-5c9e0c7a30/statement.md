# Fix line number in error message after multi-line interpolation

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/interpolation.rs b/tests/interpolation.rs
index 24b55f5e..57bca46d 100644
--- a/tests/interpolation.rs
+++ b/tests/interpolation.rs
@@ -128,3 +128,24 @@ fn shebang_line_numbers_are_correct_with_multi_line_interpolations() {
     })
     .success();
 }
+
+#[test]
+fn linewise_error_line_numbers_are_correct_with_multi_line_interpolations() {
+  Test::new()
+    .justfile(
+      "
+        foo:
+          echo {{ (
+            'a' ) }}
+          @exit 7
+      ",
+    )
+    .stdout("a\n")
+    .stderr(
+      "
+        echo a
+        error: recipe `foo` failed on line 4 with exit code 7
+      ",
+    )
+    .status(7);
+}
```
