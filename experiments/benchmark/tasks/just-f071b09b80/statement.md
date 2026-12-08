# Forbid option names beginning with `-`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/options.rs b/tests/options.rs
index 35493b9f..f4a200f5 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -1354,3 +1354,45 @@ fn recipe_with_flag_parameter_may_be_used_as_dependency() {
     .stdout("bar=[]\n")
     .success();
 }
+
+#[test]
+fn short_option_may_not_start_with_dash() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', short='-')]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: option name for parameter `bar` starts with dash
+         ——▶ justfile:1:19
+          │
+        1 │ [arg('bar', short='-')]
+          │                   ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn long_option_may_not_start_with_dash() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long='-')]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: option name for parameter `bar` starts with dash
+         ——▶ justfile:1:18
+          │
+        1 │ [arg('bar', long='-')]
+          │                  ^^^
+      ",
+    )
+    .failure();
+}
```
