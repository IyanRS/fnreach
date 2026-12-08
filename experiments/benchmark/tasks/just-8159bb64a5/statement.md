# Don't execute dotenv commands during dry run

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/dotenv.rs b/tests/dotenv.rs
index c243ce00..6577e0f8 100644
--- a/tests/dotenv.rs
+++ b/tests/dotenv.rs
@@ -927,6 +927,22 @@ fn command_composes_with_dotenv_override_setting() {
     .success();
 }
 
+#[test]
+fn command_is_not_executed_in_dry_run() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-command := 'exit 1'
+
+        foo:
+          echo bar
+      ",
+    )
+    .arg("--dry-run")
+    .stderr("echo bar\n")
+    .success();
+}
+
 #[test]
 fn dotenv_command_exit_code_is_propagated() {
   Test::new()
```
