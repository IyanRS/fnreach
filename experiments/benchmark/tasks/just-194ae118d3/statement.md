# Allow passing `--dotenv-command` multiple times

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/dotenv.rs b/tests/dotenv.rs
index 7380ab01..8bfbe3d4 100644
--- a/tests/dotenv.rs
+++ b/tests/dotenv.rs
@@ -758,6 +758,25 @@ fn command_option() {
     .success();
 }
 
+#[test]
+fn command_option_multiple() {
+  Test::new()
+    .justfile(
+      "
+        @foo:
+          echo $FOO $BAZ
+      ",
+    )
+    .args([
+      "--dotenv-command",
+      "echo FOO=bar",
+      "--dotenv-command",
+      "echo BAZ=qux",
+    ])
+    .stdout("bar qux\n")
+    .success();
+}
+
 #[test]
 fn command_list_runs_each_and_merges() {
   Test::new()
```
