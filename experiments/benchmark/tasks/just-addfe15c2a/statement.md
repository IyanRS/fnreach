# Improve absent optional module error messages

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/modules.rs b/tests/modules.rs
index 06b80c12..33229f8d 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -728,6 +728,52 @@ fn nested_absent_optional_module_disables_dependent() {
     .failure();
 }
 
+#[test]
+fn recipe_in_absent_optional_module_is_error() {
+  Test::new()
+    .justfile("mod? foo")
+    .arg("foo::bar")
+    .stderr("error: optional module `foo` is absent\n")
+    .failure();
+}
+
+#[test]
+fn recipe_in_nested_absent_optional_module_is_error() {
+  Test::new()
+    .justfile("mod a")
+    .write("a/mod.just", "mod? b")
+    .arg("a::b::c")
+    .stderr("error: optional module `a::b` is absent\n")
+    .failure();
+}
+
+#[test]
+fn show_recipe_in_absent_optional_module_is_error() {
+  Test::new()
+    .justfile("mod? foo")
+    .args(["--show", "foo::bar"])
+    .stderr("error: optional module `foo` is absent\n")
+    .failure();
+}
+
+#[test]
+fn list_absent_optional_module_is_error() {
+  Test::new()
+    .justfile("mod? foo")
+    .args(["--list", "foo"])
+    .stderr("error: optional module `foo` is absent\n")
+    .failure();
+}
+
+#[test]
+fn evaluate_absent_optional_module_is_error() {
+  Test::new()
+    .justfile("mod? foo")
+    .args(["--evaluate", "foo::bar"])
+    .stderr("error: optional module `foo` is absent\n")
+    .failure();
+}
+
 #[test]
 fn root_dotenv_is_available_to_submodules() {
   Test::new()
```
