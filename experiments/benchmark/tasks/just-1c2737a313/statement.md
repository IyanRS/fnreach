# Evaluate assignments in dependency order

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/scope.rs b/tests/scope.rs
index 555d14b2..936a76bb 100644
--- a/tests/scope.rs
+++ b/tests/scope.rs
@@ -100,3 +100,25 @@ fn imported_recipes_run_in_correct_scope() {
     .stdout("A\nB\n")
     .success();
 }
+
+#[test]
+fn assignment_are_not_reevaluated_through_user_defined_functions() {
+  Test::new()
+    .justfile(
+      "
+        set unstable
+
+        c := `echo x >> cnt; wc -l < cnt | tr -d ' '`
+        f(y) := y + c
+        a := f('')
+        b := c
+
+        foo:
+          @echo {{ a }} {{ b }} {{ c }}
+      ",
+    )
+    .arg("foo")
+    .stdout("1 1 1\n")
+    .expect_file("cnt", "x\n")
+    .success();
+}
```
