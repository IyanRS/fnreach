# Disable aliases that depend on absent modules

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/modules.rs b/tests/modules.rs
index 33229f8d..31ac1447 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -728,6 +728,103 @@ fn nested_absent_optional_module_disables_dependent() {
     .failure();
 }
 
+#[test]
+fn alias_to_disabled_recipe_is_disabled() {
+  Test::new()
+    .justfile(
+      "
+        mod? foo
+
+        build: foo::setup
+          @echo BUILD
+
+        alias b := build
+      ",
+    )
+    .arg("b")
+    .stderr("error: alias `b` depends on absent module `foo`\n")
+    .failure();
+}
+
+#[test]
+fn disabled_alias_is_hidden_from_list() {
+  Test::new()
+    .justfile(
+      "
+        mod? foo
+
+        build: foo::setup
+          @echo BUILD
+
+        alias b := build
+
+        hello:
+          @echo HELLO
+      ",
+    )
+    .arg("--list")
+    .stdout(
+      "
+        Available recipes:
+            hello
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn disabled_alias_runs_once_module_is_present() {
+  Test::new()
+    .justfile(
+      "
+        mod? foo
+
+        build: foo::setup
+          @echo BUILD
+
+        alias b := build
+      ",
+    )
+    .write("foo.just", "setup:\n @echo SETUP")
+    .arg("b")
+    .stdout("SETUP\nBUILD\n")
+    .success();
+}
+
+#[test]
+fn alias_disabled_by_multiple_modules() {
+  Test::new()
+    .justfile(
+      "
+        mod? bar
+        mod? foo
+
+        build: foo::setup bar::ship
+          @echo BUILD
+
+        alias b := build
+      ",
+    )
+    .arg("b")
+    .stderr("error: alias `b` depends on absent modules `bar` and `foo`\n")
+    .failure();
+}
+
+#[test]
+fn alias_to_recipe_in_absent_module_is_disabled() {
+  Test::new()
+    .justfile(
+      "
+        mod? foo
+
+        alias b := foo::build
+      ",
+    )
+    .arg("b")
+    .stderr("error: alias `b` depends on absent module `foo`\n")
+    .failure();
+}
+
 #[test]
 fn recipe_in_absent_optional_module_is_error() {
   Test::new()
```
