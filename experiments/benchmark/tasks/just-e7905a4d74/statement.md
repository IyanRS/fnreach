# Propagate more exit codes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/choose.rs b/tests/choose.rs
index a6b82b5a..f397fb58 100644
--- a/tests/choose.rs
+++ b/tests/choose.rs
@@ -373,3 +373,13 @@ fn visit_modules_in_alphabetical_order() {
     .stdout("bar\n")
     .success();
 }
+
+#[cfg(unix)]
+#[test]
+fn chooser_signal_exit_code_is_propagated() {
+  Test::new()
+    .justfile("foo:\n")
+    .args(["--choose", "--chooser", "kill -TERM $$"])
+    .stderr("error: chooser `kill -TERM $$` failed: signal: 15 (SIGTERM)\n")
+    .status(143);
+}
diff --git a/tests/command.rs b/tests/command.rs
index a8d2779d..d26bf228 100644
--- a/tests/command.rs
+++ b/tests/command.rs
@@ -203,3 +203,20 @@ fn dont_evaluate_unnecessary_variables() {
     .stdout("FOO\n")
     .success();
 }
+
+#[test]
+fn command_exit_code_is_propagated() {
+  Test::new()
+    .justfile(
+      "
+        foo:
+      ",
+    )
+    .args(["--command", "sh", "-c", "exit 42"])
+    .stderr(if cfg!(windows) {
+      "error: command `sh` `-c` `exit 42` failed: exit code: 42\n"
+    } else {
+      "error: command `sh` `-c` `exit 42` failed: exit status: 42\n"
+    })
+    .status(42);
+}
diff --git a/tests/dotenv.rs b/tests/dotenv.rs
index 348b375e..ae378799 100644
--- a/tests/dotenv.rs
+++ b/tests/dotenv.rs
@@ -926,3 +926,17 @@ fn command_composes_with_dotenv_override_setting() {
     .stdout("command\n")
     .success();
 }
+
+#[test]
+fn dotenv_command_exit_code_is_propagated() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-command := 'exit 42'
+
+        foo:
+      ",
+    )
+    .stderr("error: dotenv command `exit 42` failed: process exited with status code 42\n")
+    .status(42);
+}
```
