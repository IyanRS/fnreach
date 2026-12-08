# Add `recipe_name()` function

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/function_definitions.rs b/tests/function_definitions.rs
index a78636e1..0d42fa9a 100644
--- a/tests/function_definitions.rs
+++ b/tests/function_definitions.rs
@@ -376,6 +376,22 @@ fn inherits_is_dependency() {
     .success();
 }
 
+#[test]
+fn inherits_recipe_name() {
+  Test::new()
+    .justfile(
+      "
+        foo() := recipe_name()
+
+        bar:
+          @echo {{foo()}}
+      ",
+    )
+    .stdout("bar\n")
+    .env("JUST_UNSTABLE", "1")
+    .success();
+}
+
 #[test]
 fn may_reference_non_const_assignment() {
   Test::new()
diff --git a/tests/functions.rs b/tests/functions.rs
index 3df13937..3da2ccd6 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -1275,6 +1275,84 @@ fn is_dependency() {
     .success();
 }
 
+#[test]
+fn recipe_name() {
+  Test::new()
+    .justfile(
+      "
+        foo: bar
+          @echo 'foo {{recipe_name()}}'
+
+        bar:
+          @echo 'bar {{recipe_name()}}'
+      ",
+    )
+    .args(["foo"])
+    .stdout("bar bar\nfoo foo\n")
+    .success();
+}
+
+#[test]
+fn recipe_name_in_parameter_default() {
+  Test::new()
+    .justfile(
+      "
+        foo x=recipe_name():
+          @echo {{x}}
+      ",
+    )
+    .stdout("foo\n")
+    .success();
+}
+
+#[test]
+fn recipe_name_in_dependency_argument() {
+  Test::new()
+    .justfile(
+      "
+        foo: (bar recipe_name())
+
+        bar x:
+          @echo {{x}}
+      ",
+    )
+    .stdout("foo\n")
+    .success();
+}
+
+#[test]
+fn recipe_name_ignores_alias() {
+  Test::new()
+    .justfile(
+      "
+        alias f := foo
+
+        foo:
+          @echo {{recipe_name()}}
+      ",
+    )
+    .args(["f"])
+    .stdout("foo\n")
+    .success();
+}
+
+#[test]
+fn recipe_name_in_assignment_is_an_error() {
+  Test::new()
+    .justfile("x := recipe_name()")
+    .args(["--evaluate"])
+    .stderr(
+      "
+        error: call to function `recipe_name` failed: `recipe_name()` can only be used within a recipe
+         ——▶ justfile:1:6
+          │
+        1 │ x := recipe_name()
+          │      ^^^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn unary_argument_count_mismatch_error_message() {
   Test::new()
```
