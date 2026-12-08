# Remove debug assert in `Recipe::group_arguments()`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/options.rs b/tests/options.rs
index 7060b8ae..bf0c993c 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -1283,3 +1283,23 @@ fn multiple_option_below_min_is_an_error() {
     .stderr("error: recipe `foo` parameter `bar` got 1 value but takes at least 2\n")
     .failure();
 }
+
+#[test]
+fn recipe_with_flag_parameter_may_be_used_as_dependency() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, flag)]
+        @foo bar:
+          echo bar={{show(bar)}}
+
+        baz: foo
+      ",
+    )
+    .unstable()
+    .args(["baz"])
+    .stdout("bar=[]\n")
+    .success();
+}
```
