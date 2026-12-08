# Respect `--no-highlight` when echoing script recipes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/misc.rs b/tests/misc.rs
index b63af390..e939225d 100644
--- a/tests/misc.rs
+++ b/tests/misc.rs
@@ -1950,6 +1950,28 @@ fn no_highlight() {
     .success();
 }
 
+#[test]
+fn no_highlight_is_respected_for_script_echoing() {
+  Test::new()
+    .justfile(
+      "
+        [script]
+        @foo:
+          echo foo
+      ",
+    )
+    .args([
+      "--color",
+      "always",
+      "--no-highlight",
+      "--command-color",
+      "red",
+    ])
+    .stdout("foo\n")
+    .stderr("echo foo\n")
+    .success();
+}
+
 #[test]
 fn trailing_flags() {
   Test::new()
```
