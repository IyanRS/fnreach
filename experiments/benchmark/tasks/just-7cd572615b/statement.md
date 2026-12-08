# Export `[env]` variables to recipe bodies

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 221f2e42..2572a78d 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -921,3 +921,17 @@ fn positional_arguments_cannot_follow_keyword_arguments() {
     )
     .failure();
 }
+
+#[test]
+fn env_attribute_visible_to_backticks_in_body() {
+  Test::new()
+    .justfile(
+      "
+        [env('MY_VAR', 'my_value')]
+        foo:
+          @echo {{ `echo $MY_VAR` }}
+      ",
+    )
+    .stdout("my_value\n")
+    .success();
+}
```
