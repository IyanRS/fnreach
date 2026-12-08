# Allow `--usage` with module path to show usage for all recipes in module

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/completions.rs b/tests/completions.rs
index d98e3a8c..b5e643a7 100644
--- a/tests/completions.rs
+++ b/tests/completions.rs
@@ -423,7 +423,7 @@ fn usage_recipes() {
     .shell(false)
     .env("JUST_COMPLETE", "fish")
     .args(complete_args(&["--usage", ""]))
-    .stdout("bar\nfoo\n")
+    .stdout_regex("bar\nfoo\nbar\nfoo\n.\njustfile\n--.*")
     .success();
 }
 
diff --git a/tests/modules.rs b/tests/modules.rs
index d424a4fa..1cfacf38 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -1024,6 +1024,15 @@ fn show_recipe_in_absent_optional_module_is_error() {
     .failure();
 }
 
+#[test]
+fn show_absent_optional_module_is_error() {
+  Test::new()
+    .justfile("mod? foo")
+    .args(["--show", "foo"])
+    .stderr("error: optional module `foo` is absent\n")
+    .failure();
+}
+
 #[test]
 fn list_absent_optional_module_is_error() {
   Test::new()
@@ -1033,6 +1042,15 @@ fn list_absent_optional_module_is_error() {
     .failure();
 }
 
+#[test]
+fn usage_absent_optional_module_is_error() {
+  Test::new()
+    .justfile("mod? foo")
+    .args(["--usage", "foo"])
+    .stderr("error: optional module `foo` is absent\n")
+    .failure();
+}
+
 #[test]
 fn evaluate_absent_optional_module_is_error() {
   Test::new()
diff --git a/tests/usage.rs b/tests/usage.rs
index bd6aa07b..531b4a72 100644
--- a/tests/usage.rs
+++ b/tests/usage.rs
@@ -1,14 +1,5 @@
 use super::*;
 
-#[test]
-fn search_directory_without_recipe() {
-  Test::new()
-    .justfile("foo:")
-    .args(["--usage", "."])
-    .stderr("error: `--usage` requires recipe\n")
-    .failure();
-}
-
 #[test]
 fn usage_recipe_in_search_directory() {
   Test::new()
@@ -159,3 +150,106 @@ fn flags_have_no_value_placeholder() {
     )
     .success();
 }
+
+#[test]
+fn root_module() {
+  Test::new()
+    .justfile(
+      "
+        # comment
+        foo bar:
+
+        [arg('baz', short='b')]
+        qux baz:
+      ",
+    )
+    .args(["--usage"])
+    .stdout(
+      "
+        Usage:
+            # comment
+            just foo bar
+              bar
+
+            just qux [OPTIONS]
+              -b baz
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn submodule() {
+  Test::new()
+    .justfile("mod foo")
+    .write("foo.just", "bar:")
+    .args(["--usage", "foo"])
+    .stdout(
+      "
+        Usage:
+            just foo bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn module_alias() {
+  Test::new()
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo
+      ",
+    )
+    .write("foo.just", "bar:")
+    .args(["--usage", "f"])
+    .stdout(
+      "
+        Usage:
+            just f bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn multi_line_doc() {
+  Test::new()
+    .justfile(
+      "
+        [doc(\"foo\\nbar\")]
+        baz:
+      ",
+    )
+    .args(["--usage"])
+    .stdout(
+      "
+        Usage:
+            # foo
+            # bar
+            just baz
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn empty_module() {
+  Test::new()
+    .justfile("mod foo")
+    .write("foo.just", "")
+    .args(["--usage", "foo"])
+    .stderr("module contains no recipes\n")
+    .success();
+}
+
+#[test]
+fn empty_module_quiet() {
+  Test::new()
+    .justfile("mod foo")
+    .write("foo.just", "")
+    .args(["--quiet", "--usage", "foo"])
+    .success();
+}
```
