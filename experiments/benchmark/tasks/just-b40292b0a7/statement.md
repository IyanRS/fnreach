# Preserve bare `[arg]` long key when formatting

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index c3caa547..5b81ef31 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1591,6 +1591,25 @@ fn arg_attribute_long() {
     .success();
 }
 
+#[test]
+fn arg_attribute_long_bare() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long)]
+        @foo bar:
+      ",
+    )
+    .arg("--dump")
+    .stdout(
+      "
+        [arg('bar', long)]
+        @foo bar:
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn arg_attribute_pattern() {
   Test::new()
```
