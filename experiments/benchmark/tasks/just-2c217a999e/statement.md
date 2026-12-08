# Preserve variadic arguments as lists of strings

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/parameters.rs b/tests/parameters.rs
index 84e8960c..9b323735 100644
--- a/tests/parameters.rs
+++ b/tests/parameters.rs
@@ -49,3 +49,76 @@ fn star_may_follow_default() {
     .stdout("hello goodbye\n")
     .success();
 }
+
+#[test]
+fn variadic_arguments_are_joined_when_passed_to_functions() {
+  Test::new()
+    .justfile(
+      "
+        foo *args:
+          @printf '%s\\n' {{ quote(args) }}
+      ",
+    )
+    .args(["foo", "bar", "baz bob"])
+    .stdout("bar baz bob\n")
+    .success();
+}
+
+#[test]
+fn empty_star_parameter_is_equal_to_empty_string() {
+  Test::new()
+    .justfile(
+      "
+        foo *args:
+          @echo {{ if args == '' { 'empty' } else { 'nonempty' } }}
+      ",
+    )
+    .args(["foo"])
+    .stdout("empty\n")
+    .success();
+}
+
+#[test]
+fn empty_star_parameter_is_falsy() {
+  Test::new()
+    .justfile(
+      "
+        foo *args:
+          @echo {{ args || 'fallback' }}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo"])
+    .stdout("fallback\n")
+    .success();
+}
+
+#[test]
+fn exported_variadic_parameter_is_joined_with_spaces() {
+  Test::new()
+    .justfile(
+      "
+        foo +$args:
+          @echo $args
+      ",
+    )
+    .args(["foo", "bar", "baz"])
+    .stdout("bar baz\n")
+    .success();
+}
+
+#[test]
+fn variadic_parameter_passed_to_dependency_is_joined_with_spaces() {
+  Test::new()
+    .justfile(
+      "
+        foo *args: (bar args)
+
+        bar first *rest:
+          @echo first={{ quote(first) }} rest={{ quote(rest) }}
+      ",
+    )
+    .args(["foo", "bar", "baz"])
+    .stdout("first=bar baz rest=\n")
+    .success();
+}
```
