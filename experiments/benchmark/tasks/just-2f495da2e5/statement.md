# Reject unexpected arguments to `--completions`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/completions.rs b/tests/completions.rs
index ef6dfb79..3278a43f 100644
--- a/tests/completions.rs
+++ b/tests/completions.rs
@@ -427,6 +427,16 @@ fn usage_recipes() {
     .success();
 }
 
+#[test]
+fn rejects_unexpected_arguments() {
+  Test::new()
+    .justfile("")
+    .args(["--completions", "bash", "extra"])
+    .stdout_regex(".*")
+    .stderr("error: `--completions` used with unexpected argument: `extra`\n")
+    .failure();
+}
+
 #[test]
 fn recipes_with_invalid_config() {
   Test::new()
```
