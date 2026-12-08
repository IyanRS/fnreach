# Use kebab-case for subcommand names

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index f2ea8ba0..f7896f88 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -2070,6 +2070,14 @@ fn format_files_check() {
     .success();
 }
 
+#[test]
+fn format_files_overrides() {
+  Test::new()
+    .args(["--set", "foo", "bar", "--fmt-files", "baz"])
+    .stderr("error: `--format-files` used with unexpected overrides: `foo=bar`\n")
+    .failure();
+}
+
 #[test]
 fn search_directory_after_check() {
   Test::new()
```
