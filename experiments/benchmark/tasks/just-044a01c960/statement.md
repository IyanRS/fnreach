# Return search errors other than `NotFound` during fallback

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/fallback.rs b/tests/fallback.rs
index b36bc02e..6238825b 100644
--- a/tests/fallback.rs
+++ b/tests/fallback.rs
@@ -361,3 +361,22 @@ fn works_with_modules() {
     .stdout("BAZ\n")
     .success();
 }
+
+#[test]
+fn report_non_not_found_errors() {
+  Test::new()
+    .justfile(
+      "
+        bar:
+          @echo bar
+      ",
+    )
+    .write(".justfile", "bar:\n")
+    .write("sub/justfile", "set fallback\n\nfoo:\n")
+    .current_dir("sub")
+    .arg("bar")
+    .stderr_regex(
+      r"error: multiple candidate justfiles found in `.*`: `\.justfile` and `justfile`\n",
+    )
+    .status(1);
+}
```
