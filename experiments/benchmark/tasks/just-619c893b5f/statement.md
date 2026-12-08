# Consider value when checking for setting conflicts

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/working_directory.rs b/tests/working_directory.rs
index 28d1ea0d..375d56ab 100644
--- a/tests/working_directory.rs
+++ b/tests/working_directory.rs
@@ -506,3 +506,20 @@ fn attribute_undefined_variable() {
     )
     .failure();
 }
+
+#[test]
+fn false_no_cd_does_not_conflict_with_working_directory() {
+  Test::new()
+    .justfile(
+      "
+        set no-cd := false
+        set working-directory := 'foo'
+
+        bar:
+          @echo baz
+      ",
+    )
+    .create_dir("foo")
+    .stdout("baz\n")
+    .success();
+}
```
