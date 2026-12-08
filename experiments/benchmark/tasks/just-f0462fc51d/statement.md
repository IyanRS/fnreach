# Only run `dotenv-command` in root module

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/dotenv.rs b/tests/dotenv.rs
index ae378799..c243ce00 100644
--- a/tests/dotenv.rs
+++ b/tests/dotenv.rs
@@ -940,3 +940,29 @@ fn dotenv_command_exit_code_is_propagated() {
     .stderr("error: dotenv command `exit 42` failed: process exited with status code 42\n")
     .status(42);
 }
+
+#[test]
+fn command_only_runs_in_root_module() {
+  Test::new()
+    .write(
+      "foo.just",
+      "set dotenv-command := 'echo KEY=submodule'\nbaz:\n  @echo $KEY\n",
+    )
+    .write("bar.env", "KEY=value\n")
+    .justfile(
+      "
+        mod foo
+
+        bar:
+          @echo $KEY
+      ",
+    )
+    .args(["--dotenv-command", "echo KEY=root", "bar", "foo::baz"])
+    .stdout(
+      "
+        root
+        submodule
+      ",
+    )
+    .success();
+}
```
