# Avoid exponential blowup when traversing dependencies

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/run.rs b/tests/run.rs
index 61096bda..dd23bfe1 100644
--- a/tests/run.rs
+++ b/tests/run.rs
@@ -56,3 +56,45 @@ fn time_reports_time_when_specified() {
     .stderr_regex(r"---> foo completed in \d+\.\d+s\n")
     .success();
 }
+
+#[test]
+fn dependency_traversal_is_not_exponential() {
+  let n = 40;
+
+  let mut justfile = String::new();
+
+  for i in 0..n {
+    justfile.push_str(&format!("r{i}: r{} r{}\n", i + 1, i + 1));
+  }
+
+  justfile.push_str(&format!("r{n}:\n"));
+
+  let tempdir = tempdir();
+
+  fs::write(tempdir.path().join("justfile"), justfile).unwrap();
+
+  let mut child = Command::new(JUST)
+    .args(["--dry-run", "r0"])
+    .current_dir(tempdir.path())
+    .stdin(Stdio::null())
+    .stdout(Stdio::null())
+    .stderr(Stdio::null())
+    .spawn()
+    .unwrap();
+
+  let start = Instant::now();
+
+  while start.elapsed() < Duration::from_secs(60) {
+    if let Some(status) = child.try_wait().unwrap() {
+      assert!(status.success());
+      return;
+    }
+
+    thread::sleep(Duration::from_millis(100));
+  }
+
+  child.kill().unwrap();
+  child.wait().unwrap();
+
+  panic!("dependency graph traversal of {n} recipes did not complete within 60 seconds");
+}
```
