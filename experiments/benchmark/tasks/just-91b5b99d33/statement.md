# Don't re-evaluate assignments in user-defined functions

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/function_definitions.rs b/tests/function_definitions.rs
index 696d5c17..c224f9e0 100644
--- a/tests/function_definitions.rs
+++ b/tests/function_definitions.rs
@@ -426,3 +426,22 @@ fn shadow_builtin() {
   case("show");
   case("which");
 }
+
+#[test]
+fn assignments_are_not_reevaluated() {
+  Test::new()
+    .justfile(
+      "
+        set unstable
+
+        x := `echo bar >> foo; wc -l < foo | tr -d ' '`
+
+        f() := x
+
+        bar:
+          @echo {{ x }} {{ f() }} {{ x }}
+      ",
+    )
+    .stdout("1 1 1\n")
+    .success();
+}
```
