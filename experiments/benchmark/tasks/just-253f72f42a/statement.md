# Accept override paths containing module aliases

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/overrides.rs b/tests/overrides.rs
index 7e3f51f1..6dc1c4dc 100644
--- a/tests/overrides.rs
+++ b/tests/overrides.rs
@@ -199,6 +199,30 @@ fn override_variable_in_nested_submodule() {
     .success();
 }
 
+#[test]
+fn override_variable_via_module_alias() {
+  Test::new()
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo
+      ",
+    )
+    .write(
+      "foo.just",
+      "
+        x := 'a'
+        bar:
+         @echo {{x}}
+      ",
+    )
+    .arg("f::x=b")
+    .arg("f::bar")
+    .stdout("b\n")
+    .success();
+}
+
 #[test]
 fn override_variable_used_in_setting() {
   Test::new()
```
