# Visit modules in order in `--choose`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/choose.rs b/tests/choose.rs
index d92955d5..a6b82b5a 100644
--- a/tests/choose.rs
+++ b/tests/choose.rs
@@ -357,3 +357,19 @@ fn skip_recipes_in_private_modules() {
     .stdout("bar\n")
     .success();
 }
+
+#[test]
+fn visit_modules_in_alphabetical_order() {
+  Test::new()
+    .justfile(
+      "
+        mod bar
+        mod foo
+      ",
+    )
+    .write("bar.just", "baz:\n  @echo bar\n")
+    .write("foo.just", "baz:\n  @echo foo\n")
+    .args(["--choose", "--chooser", "head -n1"])
+    .stdout("bar\n")
+    .success();
+}
```
