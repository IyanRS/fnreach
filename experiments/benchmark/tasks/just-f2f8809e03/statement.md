# Don't reevaluate lazy assignments in user-defined functions

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lazy.rs b/tests/lazy.rs
index 363d5c4b..b345dd25 100644
--- a/tests/lazy.rs
+++ b/tests/lazy.rs
@@ -140,6 +140,27 @@ fn assignment_used_in_dependency_argument_evaluated() {
     .failure();
 }
 
+#[test]
+fn assignment_used_in_function_body_is_only_evaluated_once() {
+  Test::new()
+    .justfile(
+      "
+        set lazy
+        set unstable
+
+        c := `echo x >> cnt; wc -l < cnt | tr -d ' '`
+        f(y) := y + c
+
+        foo:
+          @echo {{ f('') }}{{ f('') }}
+      ",
+    )
+    .arg("foo")
+    .stdout("11\n")
+    .expect_file("cnt", "x\n")
+    .success();
+}
+
 #[test]
 fn assignment_in_body_interpolation_evaluated() {
   Test::new()
```
