# Add `[shell]` attribute to override `default-script` setting

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 179caf5f..2dc34ff2 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -263,7 +263,7 @@ fn extension() {
 }
 
 #[test]
-fn extension_on_linewise_error() {
+fn extension_on_shell_error() {
   Test::new()
     .justfile(
       "
diff --git a/tests/modules.rs b/tests/modules.rs
index 31ac1447..b8e1b1c5 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -1083,7 +1083,7 @@ fn recipes_may_be_named_mod() {
 }
 
 #[test]
-fn submodule_linewise_recipes_run_in_submodule_directory() {
+fn submodule_shell_recipes_run_in_submodule_directory() {
   Test::new()
     .write("foo/bar", "BAR")
     .write("foo/mod.just", "foo:\n @cat bar")
diff --git a/tests/no_cd.rs b/tests/no_cd.rs
index 1df33361..0a3e29d9 100644
--- a/tests/no_cd.rs
+++ b/tests/no_cd.rs
@@ -1,7 +1,7 @@
 use super::*;
 
 #[test]
-fn linewise() {
+fn shell() {
   Test::new()
     .justfile(
       "
diff --git a/tests/positional_arguments.rs b/tests/positional_arguments.rs
index ca2121ba..5eb583d2 100644
--- a/tests/positional_arguments.rs
+++ b/tests/positional_arguments.rs
@@ -1,7 +1,7 @@
 use super::*;
 
 #[test]
-fn linewise() {
+fn shell() {
   Test::new()
     .arg("foo")
     .arg("hello")
@@ -37,7 +37,7 @@ fn linewise() {
 }
 
 #[test]
-fn linewise_with_attribute() {
+fn shell_with_attribute() {
   Test::new()
     .arg("foo")
     .arg("hello")
@@ -72,7 +72,7 @@ fn linewise_with_attribute() {
 }
 
 #[test]
-fn variadic_linewise() {
+fn variadic_shell() {
   Test::new()
     .args(["foo", "a", "b", "c"])
     .justfile(
diff --git a/tests/script.rs b/tests/script.rs
index 9cd17e73..19829406 100644
--- a/tests/script.rs
+++ b/tests/script.rs
@@ -392,7 +392,7 @@ fn default_script_recipe_with_script_attribute() {
 }
 
 #[test]
-fn default_script_false_is_linewise() {
+fn default_script_false_is_shell() {
   Test::new()
     .justfile(
       "
@@ -443,3 +443,57 @@ fn no_arguments_with_non_default_script_interpreter() {
     )
     .success();
 }
+
+#[test]
+fn shell_attribute_overrides_default_script() {
+  Test::new()
+    .justfile(
+      "
+        set default-script
+
+        [shell]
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
+fn shell_attribute_overrides_shebang() {
+  Test::new()
+    .justfile(
+      "
+        [shell]
+        foo:
+          #!/bin/sh
+          echo foo
+      ",
+    )
+    .stdout("foo\n")
+    .stderr("#!/bin/sh\necho foo\n")
+    .success();
+}
+
+#[test]
+fn script_and_shell_attribute_forbidden() {
+  Test::new()
+    .justfile(
+      "
+        [script, shell]
+        bar:
+      ",
+    )
+    .stderr(
+      "
+        error: recipe `bar` has both `[script]` and `[shell]` attributes
+         ——▶ justfile:2:1
+          │
+        2 │ bar:
+          │ ^^^
+      ",
+    )
+    .failure();
+}
diff --git a/tests/timestamps.rs b/tests/timestamps.rs
index 384ed0a7..2e6d6ee9 100644
--- a/tests/timestamps.rs
+++ b/tests/timestamps.rs
@@ -17,7 +17,7 @@ fn quiet() {
 }
 
 #[test]
-fn linewise() {
+fn shell() {
   Test::new()
     .justfile(
       "
diff --git a/tests/unexport.rs b/tests/unexport.rs
index 795d3c2f..1cf2cf4e 100644
--- a/tests/unexport.rs
+++ b/tests/unexport.rs
@@ -1,7 +1,7 @@
 use super::*;
 
 #[test]
-fn unexport_environment_variable_linewise() {
+fn unexport_environment_variable_shell() {
   Test::new()
     .justfile(
       "
diff --git a/tests/working_directory.rs b/tests/working_directory.rs
index f61b8d6d..ea5d2fc3 100644
--- a/tests/working_directory.rs
+++ b/tests/working_directory.rs
@@ -3,10 +3,10 @@ use super::*;
 const JUSTFILE: &str = "
 foo := `cat data`
 
-linewise bar=`cat data`: shebang
+shell bar=`cat data`: shebang
   echo expression: {{foo}}
   echo default: {{bar}}
-  echo linewise: `cat data`
+  echo shell: `cat data`
 
 shebang:
   #!/usr/bin/env sh
@@ -15,7 +15,7 @@ shebang:
 
 const DATA: &str = "OK";
 
-const WANT: &str = "shebang: OK\nexpression: OK\ndefault: OK\nlinewise: OK\n";
+const WANT: &str = "shebang: OK\nexpression: OK\ndefault: OK\nshell: OK\n";
 
 /// Test that just runs with the correct working directory when invoked with
 /// `--justfile` but not `--working-directory`
```
