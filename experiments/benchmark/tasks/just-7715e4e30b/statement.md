# Add `--jobs` option to limit parallelism

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/parallel.rs b/tests/parallel.rs
index a5fa2c61..4922ca07 100644
--- a/tests/parallel.rs
+++ b/tests/parallel.rs
@@ -138,3 +138,75 @@ fn dependents_block_on_running_dependencies() {
     )
     .success();
 }
+
+#[test]
+#[ignore]
+fn jobs_limits_concurrent_recipes() {
+  Test::new()
+    .args(["--jobs", "1"])
+    .justfile(
+      "
+        set quiet
+
+        [parallel]
+        foo: a b
+
+        a:
+          echo a
+          sleep 1
+          echo a
+
+        b:
+          echo b
+          sleep 1
+          echo b
+      ",
+    )
+    .stdout_regex("(a\na\nb\nb\n|b\nb\na\na\n)")
+    .success();
+}
+
+#[test]
+#[ignore]
+fn recipes_up_to_job_limit_run_in_parallel() {
+  let start = Instant::now();
+
+  Test::new()
+    .args(["--jobs", "2"])
+    .justfile(
+      "
+        [parallel]
+        foo: a b
+
+        a:
+          sleep 1
+
+        b:
+          sleep 1
+      ",
+    )
+    .stderr(
+      "
+        sleep 1
+        sleep 1
+      ",
+    )
+    .success();
+
+  assert!(start.elapsed() < Duration::from_secs(2));
+}
+
+#[test]
+fn zero_jobs_is_an_error() {
+  Test::new()
+    .args(["--jobs", "0"])
+    .justfile("")
+    .stderr(
+      "
+        error: invalid value '0' for '--jobs <N>': number would be zero for non-zero type
+
+        For more information, try '--help'.
+      ",
+    )
+    .status(2);
+}
```
