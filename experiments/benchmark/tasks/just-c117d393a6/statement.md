# Pass arguments to `cmd.exe` without escaping

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/shell.rs b/tests/shell.rs
index d28a4c14..149037af 100644
--- a/tests/shell.rs
+++ b/tests/shell.rs
@@ -32,8 +32,7 @@ fn flag() {
     .output()
     .unwrap();
 
-  let stdout = "-cu -cu EXPRESSION\n-cu -cu DEFAULT\n-cu RECIPE\n";
-  assert_stdout(&output, stdout);
+  assert_stdout(&output, "-cu -cu EXPRESSION\n-cu -cu DEFAULT\n-cu RECIPE\n");
 }
 
 /// Test that we can use `set shell` to use cmd.exe on windows
@@ -60,9 +59,7 @@ recipe:
 
   let output = Command::new(JUST).current_dir(tmp.path()).output().unwrap();
 
-  let stdout = "\\\"ECHO is on.\\\"\r\n";
-
-  assert_stdout(&output, stdout);
+  assert_stdout(&output, "\"ECHO is on.\"\r\n");
 }
 
 /// Test that we can use `set shell` to use cmd.exe on windows
@@ -89,9 +86,7 @@ recipe:
 
   let output = Command::new(JUST).current_dir(tmp.path()).output().unwrap();
 
-  let stdout = "0\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\nHello, world!\n";
-
-  assert_stdout(&output, stdout);
+  assert_stdout(&output, "0\n1\n2\n3\n4\n5\n6\n7\n8\n9\n10\nHello, world!\n");
 }
 
 #[test]
diff --git a/tests/windows.rs b/tests/windows.rs
index ef02321b..1ee19ea0 100644
--- a/tests/windows.rs
+++ b/tests/windows.rs
@@ -1,5 +1,72 @@
 use super::*;
 
+#[test]
+fn cmd_shell_receives_command_verbatim() {
+  #[track_caller]
+  fn case(line: &str, stdout: &str, stderr: &str) {
+    Test::new()
+      .justfile(format!(
+        "set shell := ['cmd.exe', '/c']\n\nfoo:\n @{line}\n"
+      ))
+      .shell(false)
+      .stdout(stdout)
+      .stderr(stderr)
+      .success();
+  }
+
+  case(r#"echo "foo bar""#, "\"foo bar\"\r\n", "");
+  case(r#"echo {{ 'foo "bar" baz' }}"#, "foo \"bar\" baz\r\n", "");
+  case(r#"echo "foo&bar""#, "\"foo&bar\"\r\n", "");
+  case(r#"echo "foo"#, "\"foo\r\n", "");
+  case(r#"echo "^""#, "\"^\"\r\n", "");
+  case("echo foo&echo bar", "foo\r\nbar\r\n", "");
+  case("echo foo&&echo bar", "foo\r\nbar\r\n", "");
+  case("cmd /c exit 1||echo foo", "foo\r\n", "");
+  case("echo ^&", "&\r\n", "");
+  case("(echo foo)", "foo\r\n", "");
+  case(r#"if "foo"=="foo" echo bar"#, "bar\r\n", "");
+  case("for %i in (foo bar) do @echo %i", "foo\r\nbar\r\n", "");
+  case("echo foo!", "foo!\r\n", "");
+  case("echo %qwerty%", "%qwerty%\r\n", "");
+  case("echo foo|findstr foo", "foo\r\n", "");
+  case("echo foo>&2", "", "foo\r\n");
+}
+
+#[test]
+fn cmd_shell_expands_environment_variables() {
+  Test::new()
+    .justfile(
+      "
+        set shell := ['cmd.exe', '/c']
+
+        foo:
+          @echo %BAR%
+      ",
+    )
+    .shell(false)
+    .env("BAR", "baz")
+    .stdout("baz\r\n")
+    .success();
+}
+
+#[test]
+fn cmd_shell_redirection() {
+  Test::new()
+    .justfile(
+      "
+        set shell := ['cmd.exe', '/c']
+
+        foo:
+          @echo bar>baz
+          @type baz
+      ",
+    )
+    .shell(false)
+    .stdout("bar\r\n")
+    .expect_file("baz", "bar\r\n")
+    .success();
+}
+
 #[test]
 fn bare_bash_in_shebang() {
   Test::new()
```
