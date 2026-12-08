# Forbid `[arg(flag)]` with `[arg(pattern)]`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/options.rs b/tests/options.rs
index bf0c993c..e37b0837 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -1018,6 +1018,27 @@ fn flag_conflicts_with_value() {
     .failure();
 }
 
+#[test]
+fn flag_conflicts_with_pattern() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long, flag, pattern='yes|no')]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: argument `bar` may not have both `flag` and `pattern` attributes
+         ——▶ justfile:1:19
+          │
+        1 │ [arg('bar', long, flag, pattern='yes|no')]
+          │                   ^^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn flag_requires_long_or_short() {
   Test::new()
```
