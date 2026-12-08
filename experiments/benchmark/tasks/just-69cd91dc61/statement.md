# Allow stable calls to user-defined functions that shadow unstable functions

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/function_definitions.rs b/tests/function_definitions.rs
index 0d42fa9a..0bcbdf4f 100644
--- a/tests/function_definitions.rs
+++ b/tests/function_definitions.rs
@@ -409,3 +409,20 @@ fn may_reference_non_const_assignment() {
     .env("JUST_UNSTABLE", "1")
     .success();
 }
+
+#[test]
+fn shadow_builtin() {
+  #[track_caller]
+  fn case(name: &str) {
+    Test::new()
+      .justfile(format!("{name}(x) := x\na := {name}('bar')"))
+      .args(["--evaluate", "a"])
+      .stdout("bar")
+      .env("JUST_UNSTABLE", "1")
+      .success();
+  }
+
+  case("bool");
+  case("show");
+  case("which");
+}
```
