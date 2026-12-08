# Do not run `shell()` commands during dry run

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/functions.rs b/tests/functions.rs
index eb193837..a7815aa2 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -1636,3 +1636,35 @@ fn num_jobs_requires_lists() {
     )
     .failure();
 }
+
+#[test]
+fn dry_run_does_not_execute_shell_function() {
+  Test::new()
+    .justfile(
+      "
+        foo:
+          echo {{ shell('exit 1') }}
+      ",
+    )
+    .arg("--dry-run")
+    .stderr("echo shell(\"exit 1\")\n")
+    .success();
+}
+
+#[test]
+fn dry_run_shell_function_output_is_escaped() {
+  Test::new()
+    .justfile(
+      r#"
+        foo:
+          echo {{ shell('exit 1', '"') }}
+      "#,
+    )
+    .arg("--dry-run")
+    .stderr(
+      r#"
+        echo shell("exit 1", "\"")
+      "#,
+    )
+    .success();
+}
```
