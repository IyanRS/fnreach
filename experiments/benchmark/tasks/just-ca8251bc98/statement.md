# Fix forwarded dependency flag value

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/options.rs b/tests/options.rs
index fed120b9..9889ce1c 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -832,6 +832,25 @@ fn value_omitted_uses_default() {
     .success();
 }
 
+#[test]
+fn value_uses_forwarded_dependency_argument() {
+  Test::new()
+    .justfile(
+      "
+        BAZ := 'baz'
+
+        [arg('bar', long='bar', value=BAZ)]
+        @foo bar='qux':
+          echo bar={{bar}}
+
+        caller: (foo 'forwarded')
+      ",
+    )
+    .args(["caller"])
+    .stdout("bar=forwarded\n")
+    .success();
+}
+
 #[test]
 fn options_arg_passed_as_positional_arguments() {
   Test::new()
```
