# Only accept overrides, a search directory, or arguments when they are used

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/completions.rs b/tests/completions.rs
index 31e4aa14..d7276f0a 100644
--- a/tests/completions.rs
+++ b/tests/completions.rs
@@ -432,9 +432,16 @@ fn rejects_unexpected_arguments() {
   Test::new()
     .justfile("")
     .args(["--completions", "bash", "extra"])
-    .stdout_regex(".*")
-    .stderr("error: `--completions` used with unexpected argument: `extra`\n")
-    .failure();
+    .stderr(
+      "
+        error: the argument '--completions <SHELL>' cannot be used with '[ARGUMENTS]...'
+
+        Usage: just --shell <SHELL> --completions <SHELL> [ARGUMENTS]...
+
+        For more information, try '--help'.
+      ",
+    )
+    .status(2);
 }
 
 #[test]
```
