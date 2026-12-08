# Handle invalid shebang lines

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/shebang.rs b/tests/shebang.rs
index b420a5db..844dab94 100644
--- a/tests/shebang.rs
+++ b/tests/shebang.rs
@@ -169,3 +169,17 @@ fn run_shebang() {
     .stderr("error: recipe `a` failed with exit code 200\n")
     .status(200);
 }
+
+#[test]
+fn invalid_shebang_error() {
+  Test::new()
+    .justfile(
+      "
+        foo:
+          #!{{ '' }}
+          echo bar
+      ",
+    )
+    .stderr_regex("error: recipe `foo` has invalid shebang `#!`\n")
+    .failure();
+}
```
