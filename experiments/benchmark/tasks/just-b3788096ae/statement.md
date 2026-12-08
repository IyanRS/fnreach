# Skip private modules when choosing

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/choose.rs b/tests/choose.rs
index 494d350e..d92955d5 100644
--- a/tests/choose.rs
+++ b/tests/choose.rs
@@ -333,3 +333,27 @@ fn default() {
 
   assert_stdout(&output, "foo\n");
 }
+
+#[test]
+fn skip_recipes_in_private_modules() {
+  Test::new()
+    .args(["--choose", "--chooser", "sort"])
+    .justfile(
+      "
+        [private]
+        mod foo
+
+        bar:
+          @echo bar
+      ",
+    )
+    .write(
+      "foo.just",
+      "
+        baz:
+          @echo baz
+      ",
+    )
+    .stdout("bar\n")
+    .success();
+}
```
