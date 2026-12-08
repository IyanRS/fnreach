# Add `set dry-run`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/choose.rs b/tests/choose.rs
index da24578c..fda6f30b 100644
--- a/tests/choose.rs
+++ b/tests/choose.rs
@@ -309,14 +309,16 @@ fn default() {
   let tmp = tempdir();
   fs::write(tmp.path().join("justfile"), "foo:\n echo foo\n").unwrap();
 
-  let cat = which("cat").unwrap();
   let fzf = tmp.path().join(format!("fzf{EXE_SUFFIX}"));
 
   #[cfg(unix)]
-  std::os::unix::fs::symlink(cat, fzf).unwrap();
+  {
+    fs::write(&fzf, "#!/bin/sh\nexec cat \"$@\"\n").unwrap();
+    fs::set_permissions(&fzf, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
+  }
 
   #[cfg(windows)]
-  std::os::windows::fs::symlink_file(cat, fzf).unwrap();
+  std::os::windows::fs::symlink_file(which("cat").unwrap(), fzf).unwrap();
 
   let path = env::join_paths(
     iter::once(tmp.path().to_owned()).chain(env::split_paths(&env::var_os("PATH").unwrap())),
diff --git a/tests/dry_run.rs b/tests/dry_run.rs
new file mode 100644
index 00000000..6b1a7198
--- /dev/null
+++ b/tests/dry_run.rs
@@ -0,0 +1,101 @@
+use super::*;
+
+#[test]
+fn all_skips_backticks() {
+  Test::new()
+    .justfile(
+      "
+        set dry-run := 'all'
+
+        foo:
+          echo {{ `echo bar` }}
+      ",
+    )
+    .arg("--dry-run")
+    .stderr("echo `echo bar`\n")
+    .success();
+}
+
+#[test]
+fn recipes_evaluates_backticks() {
+  Test::new()
+    .justfile(
+      "
+        set dry-run := 'recipes'
+
+        x := `echo bar`
+
+        foo baz=`echo baz`:
+          cat foo
+          echo {{ x }} {{ baz }}
+      ",
+    )
+    .arg("--dry-run")
+    .stderr("cat foo\necho bar baz\n")
+    .success();
+}
+
+#[test]
+fn recipes_evaluates_shell_function() {
+  Test::new()
+    .justfile(
+      "
+        set dry-run := 'recipes'
+
+        foo:
+          echo {{ shell('echo bar') }}
+      ",
+    )
+    .arg("--dry-run")
+    .stderr("echo bar\n")
+    .success();
+}
+
+#[test]
+fn recipes_runs_dotenv_command() {
+  Test::new()
+    .justfile(
+      "
+        set dry-run := 'recipes'
+        set dotenv-command := 'exit 1'
+
+        foo:
+          echo bar
+      ",
+    )
+    .arg("--dry-run")
+    .stderr("error: dotenv command `exit 1` failed: process exited with status code 1\n")
+    .status(1);
+}
+
+#[test]
+fn must_be_string_literal() {
+  Test::new()
+    .justfile("set dry-run := ('rec' + 'ipes')")
+    .stderr(
+      "
+        error: `dry-run` setting must be a plain string literal
+         ——▶ justfile:1:5
+          │
+        1 │ set dry-run := ('rec' + 'ipes')
+          │     ^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn invalid_value() {
+  Test::new()
+    .justfile("set dry-run := 'foo'")
+    .stderr(
+      "
+        error: invalid `dry-run` setting `foo`: expected `all` or `recipes`
+         ——▶ justfile:1:16
+          │
+        1 │ set dry-run := 'foo'
+          │                ^^^^^
+      ",
+    )
+    .failure();
+}
diff --git a/tests/edit.rs b/tests/edit.rs
index 093511fc..e086d62b 100644
--- a/tests/edit.rs
+++ b/tests/edit.rs
@@ -113,14 +113,16 @@ fn editor_precedence() {
 
   assert_stdout(&output, JUSTFILE);
 
-  let cat = which("cat").unwrap();
   let vim = tmp.path().join(format!("vim{EXE_SUFFIX}"));
 
   #[cfg(unix)]
-  std::os::unix::fs::symlink(cat, vim).unwrap();
+  {
+    fs::write(&vim, "#!/bin/sh\nexec cat \"$@\"\n").unwrap();
+    fs::set_permissions(&vim, std::os::unix::fs::PermissionsExt::from_mode(0o700)).unwrap();
+  }
 
   #[cfg(windows)]
-  std::os::windows::fs::symlink_file(cat, vim).unwrap();
+  std::os::windows::fs::symlink_file(which("cat").unwrap(), vim).unwrap();
 
   let path = env::join_paths(
     iter::once(tmp.path().to_owned()).chain(env::split_paths(&env::var_os("PATH").unwrap())),
diff --git a/tests/evaluate.rs b/tests/evaluate.rs
index e99ba74c..e3dd0cd1 100644
--- a/tests/evaluate.rs
+++ b/tests/evaluate.rs
@@ -12,7 +12,7 @@ fn evaluate() {
         ab := foo + bar + hello
 
         wut:
-          touch /this/is/not/a/file
+          cat foo
       "#,
     )
     .stdout(
diff --git a/tests/json.rs b/tests/json.rs
index df952a12..4a92f9b1 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -91,6 +91,14 @@ enum Dotenv<'a> {
   One(&'a str),
 }
 
+#[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
+#[serde(rename_all = "kebab-case")]
+enum DryRun {
+  #[default]
+  All,
+  Recipes,
+}
+
 #[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
 #[serde(deny_unknown_fields)]
 struct Settings<'a> {
@@ -104,6 +112,7 @@ struct Settings<'a> {
   dotenv_override: bool,
   dotenv_path: Option<Dotenv<'a>>,
   dotenv_required: bool,
+  dry_run: DryRun,
   export: bool,
   fallback: bool,
   guards: bool,
@@ -701,6 +710,7 @@ fn settings() {
       set dotenv-filename := \"filename\"
       set dotenv-load
       set dotenv-path := \"path\"
+      set dry-run := \"recipes\"
       set export
       set fallback
       set ignore-comments
@@ -731,6 +741,7 @@ fn settings() {
         dotenv_filename: Some(Dotenv::One("filename")),
         dotenv_path: Some(Dotenv::One("path")),
         dotenv_load: true,
+        dry_run: DryRun::Recipes,
         export: true,
         fallback: true,
         ignore_comments: true,
diff --git a/tests/lib.rs b/tests/lib.rs
index 4f4de57c..f89b1658 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -118,6 +118,7 @@ mod delimiters;
 mod dependencies;
 mod directories;
 mod dotenv;
+mod dry_run;
 mod dump;
 mod edit;
 mod equals;
diff --git a/tests/misc.rs b/tests/misc.rs
index 4c7fe086..09b6d0bb 100644
--- a/tests/misc.rs
+++ b/tests/misc.rs
@@ -594,22 +594,22 @@ fn dry_run() {
 var := `echo stderr 1>&2; echo backtick`
 
 command:
-  @touch /this/is/not/a/file
+  @cat foo
   {{var}}
   echo {{`echo command interpolation`}}
 
 shebang:
   #!/bin/sh
-  touch /this/is/not/a/file
+  cat foo
   {{var}}
   echo {{`echo shebang interpolation`}}",
     )
     .stderr(
       "#!/bin/sh
-touch /this/is/not/a/file
+cat foo
 `echo stderr 1>&2; echo backtick`
 echo `echo shebang interpolation`
-touch /this/is/not/a/file
+cat foo
 `echo stderr 1>&2; echo backtick`
 echo `echo command interpolation`
 ",
diff --git a/tests/shebang.rs b/tests/shebang.rs
index 84b1a42b..f30fb38e 100644
--- a/tests/shebang.rs
+++ b/tests/shebang.rs
@@ -59,10 +59,8 @@ fn powershell_shebang_on_unix_has_no_bom() {
 
   let tempdir = tempdir();
 
-  let pwsh = tempdir.path().canonicalize().unwrap().join("pwsh");
-
   #[cfg(unix)]
-  std::os::unix::fs::symlink(which("cat").unwrap(), &pwsh).unwrap();
+  std::os::unix::fs::symlink(which("bash").unwrap(), tempdir.path().join("pwsh")).unwrap();
 
   Test::with_tempdir(tempdir)
     .justfile(
@@ -72,7 +70,7 @@ fn powershell_shebang_on_unix_has_no_bom() {
           echo bar
       ",
     )
-    .stdout(format!("#!{}\n\necho bar\n", pwsh.to_str().unwrap()))
+    .stdout("bar\n")
     .success();
 }
```
