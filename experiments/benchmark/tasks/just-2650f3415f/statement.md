# Allow search directory with more subcommands

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/list.rs b/tests/list.rs
index bcbfebfe..7a2f22f8 100644
--- a/tests/list.rs
+++ b/tests/list.rs
@@ -1,5 +1,21 @@
 use super::*;
 
+#[test]
+fn list_recipes_in_search_directory() {
+  Test::new()
+    .justfile("root-recipe:")
+    .write("child/justfile", "child-recipe:")
+    .current_dir("child")
+    .args(["--list", ".."])
+    .stdout(
+      "
+        Available recipes:
+            root-recipe
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn modules_unsorted() {
   Test::new()
diff --git a/tests/show.rs b/tests/show.rs
index 92146592..96e8825b 100644
--- a/tests/show.rs
+++ b/tests/show.rs
@@ -166,3 +166,14 @@ fn show_space_separated_path() {
     .stdout("bar:\n    @echo MODULE\n")
     .success();
 }
+
+#[test]
+fn show_recipe_in_search_directory() {
+  Test::new()
+    .justfile("foo:\n @echo ROOT")
+    .write("child/justfile", "foo:\n @echo CHILD")
+    .current_dir("child")
+    .args(["--show", "../foo"])
+    .stdout("foo:\n    @echo ROOT\n")
+    .success();
+}
diff --git a/tests/usage.rs b/tests/usage.rs
index d189f90b..ac7289d5 100644
--- a/tests/usage.rs
+++ b/tests/usage.rs
@@ -1,5 +1,23 @@
 use super::*;
 
+#[test]
+fn usage_recipe_in_search_directory() {
+  Test::new()
+    .justfile("foo bar:")
+    .write("child/justfile", "foo:")
+    .current_dir("child")
+    .args(["--usage", "../foo"])
+    .stdout(
+      "
+        Usage: just foo bar
+
+        Arguments:
+          bar
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn usage() {
   Test::new()
```
