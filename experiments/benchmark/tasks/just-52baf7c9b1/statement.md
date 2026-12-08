# Add `--dotenv-command` and `set dotenv-command`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/dotenv.rs b/tests/dotenv.rs
index a649cd84..7380ab01 100644
--- a/tests/dotenv.rs
+++ b/tests/dotenv.rs
@@ -728,3 +728,176 @@ fn multiple_arguments_require_lists_setting() {
     )
     .failure();
 }
+
+#[test]
+fn command_setting() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-command := 'echo KEY=command'
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .stdout("command\n")
+    .success();
+}
+
+#[test]
+fn command_option() {
+  Test::new()
+    .justfile(
+      "
+        @foo:
+          echo $KEY
+      ",
+    )
+    .args(["--dotenv-command", "echo KEY=command"])
+    .stdout("command\n")
+    .success();
+}
+
+#[test]
+fn command_list_runs_each_and_merges() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-command := ['echo FOO=bar', 'echo BAZ=qux']
+
+        @foo:
+          echo $FOO $BAZ
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar qux\n")
+    .success();
+}
+
+#[test]
+fn command_list_last_wins() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-command := ['echo KEY=foo', 'echo KEY=bar']
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn command_does_not_override_environment() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-command := 'echo KEY=command'
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("KEY", "environment")
+    .stdout("environment\n")
+    .success();
+}
+
+#[test]
+fn command_with_override() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-command := 'echo KEY=command'
+        set dotenv-override := true
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("KEY", "environment")
+    .stdout("command\n")
+    .success();
+}
+
+#[test]
+fn command_failure() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-command := 'exit 1'
+
+        foo:
+      ",
+    )
+    .stderr("error: dotenv command `exit 1` failed: process exited with status code 1\n")
+    .failure();
+}
+
+#[test]
+fn command_conflicts_with_dotenv_path_setting() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-command := 'true'
+        set dotenv-path := 'foo'
+
+        foo:
+      ",
+    )
+    .stderr(
+      "
+        error: `dotenv-command` set on line 1 is incompatible with `dotenv-path`
+         ——▶ justfile:2:5
+          │
+        2 │ set dotenv-path := 'foo'
+          │     ^^^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn command_conflicts_with_dotenv_required_setting() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-required
+        set dotenv-command := 'true'
+
+        foo:
+      ",
+    )
+    .stderr(
+      "
+        error: `dotenv-required` set on line 1 is incompatible with `dotenv-command`
+         ——▶ justfile:2:5
+          │
+        2 │ set dotenv-command := 'true'
+          │     ^^^^^^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn command_composes_with_dotenv_override_setting() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-override := true
+        set dotenv-command := 'echo KEY=command'
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("KEY", "environment")
+    .stdout("command\n")
+    .success();
+}
diff --git a/tests/json.rs b/tests/json.rs
index 70b11a74..99ad8f3e 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -95,6 +95,7 @@ struct Settings<'a> {
   allow_duplicate_variables: bool,
   default_list: bool,
   default_script: bool,
+  dotenv_command: Vec<String>,
   dotenv_filename: Option<Dotenv<'a>>,
   dotenv_load: bool,
   dotenv_override: bool,
@@ -783,6 +784,45 @@ fn dotenv_filename_list() {
   pretty_assertions::assert_eq!(actual, expected);
 }
 
+#[test]
+fn dotenv_command() {
+  let test = Test::new()
+    .justfile(
+      "
+        set dotenv-command := 'echo FOO=bar'
+
+        foo:
+      ",
+    )
+    .args(["--dump", "--dump-format", "json"])
+    .stdout_regex(".*");
+
+  let mut expected = Module {
+    first: Some("foo"),
+    recipes: [(
+      "foo",
+      Recipe {
+        name: "foo",
+        namepath: "foo",
+        ..default()
+      },
+    )]
+    .into(),
+    settings: Settings {
+      dotenv_command: vec!["echo FOO=bar".into()],
+      ..default()
+    },
+    ..default()
+  };
+
+  fix_source(test.tempdir.path(), &mut expected);
+
+  let stdout = test.success().stdout;
+  let actual = serde_json::from_str::<Module>(&stdout).unwrap();
+
+  pretty_assertions::assert_eq!(actual, expected);
+}
+
 #[test]
 fn list_concatenation() {
   let test = Test::new()
diff --git a/tests/settings.rs b/tests/settings.rs
index 80eaa662..319f8f58 100644
--- a/tests/settings.rs
+++ b/tests/settings.rs
@@ -86,6 +86,26 @@ fn undefined_variable_in_dotenv_path() {
     .failure();
 }
 
+#[test]
+fn undefined_variable_in_dotenv_command() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-command := foo
+      ",
+    )
+    .stderr(
+      "
+        error: variable `foo` not defined
+         ——▶ justfile:1:23
+          │
+        1 │ set dotenv-command := foo
+          │                       ^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn undefined_variable_in_tempdir() {
   Test::new()
diff --git a/tests/test.rs b/tests/test.rs
index 6effd87a..bf6a9457 100644
--- a/tests/test.rs
+++ b/tests/test.rs
@@ -281,14 +281,14 @@ impl Test {
     let output_stdout = str::from_utf8(&output.stdout).unwrap();
     let output_stderr = str::from_utf8(&output.stderr).unwrap();
 
-    if let Some(ref stdout_regex) = self.stdout_regex {
+    if let Some(stdout_regex) = &self.stdout_regex {
       assert!(
         stdout_regex.is_match(output_stdout),
         "Stdout regex mismatch:\n{output_stdout:?}\n!~=\n/{stdout_regex:?}/",
       );
     }
 
-    if let Some(ref stderr_regex) = self.stderr_regex {
+    if let Some(stderr_regex) = &self.stderr_regex {
       assert!(
         stderr_regex.is_match(output_stderr),
         "Stderr regex mismatch:\n{output_stderr:?}\n!~=\n/{stderr_regex:?}/",
@@ -302,7 +302,7 @@ impl Test {
       panic!("Output mismatch.");
     }
 
-    if let Some(ref response) = self.response {
+    if let Some(response) = &self.response {
       assert_eq!(
         &serde_json::from_str::<Response>(output_stdout)
           .expect("failed to deserialize stdout as response"),
```
