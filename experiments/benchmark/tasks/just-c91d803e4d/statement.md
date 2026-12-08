# Add `default-script` setting

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/json.rs b/tests/json.rs
index 1634827a..45136667 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -85,6 +85,7 @@ struct Settings<'a> {
   allow_duplicate_recipes: bool,
   allow_duplicate_variables: bool,
   default_list: bool,
+  default_script: bool,
   dotenv_filename: Option<&'a str>,
   dotenv_load: bool,
   dotenv_override: bool,
@@ -680,6 +681,7 @@ fn settings() {
     "
       set allow-duplicate-recipes
       set default-list
+      set default-script
       set dotenv-filename := \"filename\"
       set dotenv-load
       set dotenv-path := \"path\"
@@ -708,6 +710,7 @@ fn settings() {
       settings: Settings {
         allow_duplicate_recipes: true,
         default_list: true,
+        default_script: true,
         dotenv_filename: Some("filename"),
         dotenv_path: Some("path"),
         dotenv_load: true,
diff --git a/tests/script.rs b/tests/script.rs
index a0d35a92..9cd17e73 100644
--- a/tests/script.rs
+++ b/tests/script.rs
@@ -307,6 +307,122 @@ fn no_arguments_with_default_script_interpreter() {
     .success();
 }
 
+#[test]
+fn default_script_makes_recipes_scripts() {
+  Test::new()
+    .justfile(
+      "
+        set default-script
+
+        foo:
+          bar=baz
+          echo $bar
+      ",
+    )
+    .stdout("baz\n")
+    .success();
+}
+
+#[test]
+fn default_script_uses_script_interpreter() {
+  Test::new()
+    .justfile(
+      "
+        set default-script
+        set script-interpreter := ['sh', '-x']
+
+        foo:
+          echo foo
+      ",
+    )
+    .stdout("foo\n")
+    .stderr("+ echo foo\n")
+    .success();
+}
+
+#[test]
+fn default_script_recipe_with_shebang_uses_shebang() {
+  if cfg!(windows) {
+    return;
+  }
+  Test::new()
+    .justfile(
+      "
+        set default-script
+
+        foo:
+          #!/usr/bin/env cat
+          bar
+      ",
+    )
+    .stdout(
+      "
+        #!/usr/bin/env cat
+
+
+
+        bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn default_script_recipe_with_script_attribute() {
+  Test::new()
+    .justfile(
+      "
+        set default-script
+
+        [script('cat')]
+        foo:
+          FOO
+      ",
+    )
+    .stdout(
+      "
+
+
+
+
+        FOO
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn default_script_false_is_linewise() {
+  Test::new()
+    .justfile(
+      "
+        set default-script := false
+
+        foo:
+          echo foo
+      ",
+    )
+    .stdout("foo\n")
+    .stderr("echo foo\n")
+    .success();
+}
+
+#[test]
+fn default_script_allows_extra_leading_whitespace() {
+  Test::new()
+    .justfile(
+      "
+        set default-script
+
+        foo:
+          echo foo
+            echo bar
+      ",
+    )
+    .stdout("foo\nbar\n")
+    .success();
+}
+
 #[test]
 fn no_arguments_with_non_default_script_interpreter() {
   Test::new()
```
