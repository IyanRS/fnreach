# Propagate `is_dependency` to defined function evaluators

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/function_definitions.rs b/tests/function_definitions.rs
index ddb0abe6..a78636e1 100644
--- a/tests/function_definitions.rs
+++ b/tests/function_definitions.rs
@@ -356,6 +356,26 @@ fn may_reference_overrides() {
     .success();
 }
 
+#[test]
+fn inherits_is_dependency() {
+  Test::new()
+    .justfile(
+      "
+        foo() := is_dependency()
+
+        bar: baz
+          @echo 'bar {{foo()}}'
+
+        baz:
+          @echo 'baz {{foo()}}'
+      ",
+    )
+    .arg("bar")
+    .stdout("baz true\nbar false\n")
+    .env("JUST_UNSTABLE", "1")
+    .success();
+}
+
 #[test]
 fn may_reference_non_const_assignment() {
   Test::new()
```
