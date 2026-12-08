# Ignore absent optional modules under `--allow-missing`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/allow_missing.rs b/tests/allow_missing.rs
index a6cb9c96..99faaa9c 100644
--- a/tests/allow_missing.rs
+++ b/tests/allow_missing.rs
@@ -53,3 +53,11 @@ fn allow_missing_does_not_apply_to_other_subcommands() {
     .stderr("error: justfile does not contain recipe `foo`\n")
     .failure();
 }
+
+#[test]
+fn allow_missing_ignores_absent_optional_module() {
+  Test::new()
+    .justfile("mod? foo")
+    .args(["--allow-missing", "foo::bar"])
+    .success();
+}
```
