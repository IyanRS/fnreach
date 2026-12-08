# Make `[env]` variables visible to `shell()` invocations

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 123aa61f..2a30cb4e 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -472,6 +472,21 @@ fn env_attribute_multiple() {
     .success();
 }
 
+#[test]
+fn env_attribute_is_visible_to_shell_function() {
+  Test::new()
+    .justfile(
+      "
+        [env('FOO', 'bar')]
+        foo:
+          @echo {{ `echo backtick-$FOO` }} {{ shell('echo shell-$FOO') }}
+      ",
+    )
+    .arg("foo")
+    .stdout("backtick-bar shell-bar\n")
+    .success();
+}
+
 #[test]
 fn env_attribute_with_expression() {
   Test::new()
```
