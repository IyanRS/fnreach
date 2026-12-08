# Add output files to cached recipes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index f5ec2501..66845505 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -626,6 +626,34 @@ fn cache_inputs_dump() {
     .success();
 }
 
+#[test]
+fn cache_outputs_dump() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [cache(inputs = ['foo'], outputs = ['bar'])]
+        [script]
+        baz:
+          echo baz
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("--dump")
+    .stdout(
+      "
+        set lists
+
+        [cache(inputs=['foo'], outputs=['bar'])]
+        [script]
+        baz:
+            echo baz
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn cache_unknown_keyword() {
   Test::new()
diff --git a/tests/cache.rs b/tests/cache.rs
index 7a524df6..bf69a629 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -455,6 +455,218 @@ fn dry_run_skips_input_checking() {
     .success();
 }
 
+#[test]
+fn missing_output_invalidates_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(outputs = 'foo')]
+        [script]
+        bar:
+          echo bar
+          touch foo
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .success();
+
+  fs::remove_file(output.tempdir.path().join("foo")).unwrap();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn output_expression_evaluated_with_arguments() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(outputs = file)]
+        [script]
+        bar file:
+          echo bar
+          touch {{file}}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["bar", "foo"])
+    .stdout("bar\n")
+    .success();
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .args(["bar", "foo"])
+    .success();
+
+  fs::remove_file(output.tempdir.path().join("foo")).unwrap();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .args(["bar", "foo"])
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn multiple_outputs() {
+  let output = Test::new()
+    .justfile(
+      "
+        set lists
+
+        [cache(outputs = ['foo', 'baz'])]
+        [script]
+        bar:
+          echo bar
+          touch foo baz
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .success();
+
+  fs::remove_file(output.tempdir.path().join("baz")).unwrap();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn output_directory_is_allowed() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(outputs = 'foo')]
+        [script]
+        bar:
+          echo bar
+          mkdir -p foo
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .success();
+}
+
+#[test]
+fn outputs_resolve_against_working_directory() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(outputs = 'foo')]
+        [working-directory('sub')]
+        [script]
+        bar:
+          echo bar
+          touch foo
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .create_dir("sub")
+    .stdout("bar\n")
+    .success();
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .success();
+
+  fs::remove_file(output.tempdir.path().join("sub/foo")).unwrap();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+}
+
+#[cfg(unix)]
+#[test]
+fn dangling_symlink_output_invalidates_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(outputs = 'link')]
+        [script]
+        bar:
+          echo bar
+          touch foo
+          ln -sf foo link
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .success();
+
+  fs::remove_file(output.tempdir.path().join("foo")).unwrap();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn missing_output_after_run_is_an_error() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(outputs = 'foo')]
+        [script]
+        bar:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .stderr_regex(r"error: recipe `bar` failed to create cache output `foo`\n")
+    .failure();
+
+  let entries = fs::read_dir(output.tempdir.path().join(".justcache"))
+    .unwrap()
+    .map(|entry| entry.unwrap().path())
+    .collect::<Vec<PathBuf>>();
+
+  assert_eq!(entries.len(), 1);
+  assert_eq!(fs::read_to_string(&entries[0]).unwrap(), "");
+}
+
+#[test]
+fn dry_run_skips_output_checking() {
+  Test::new()
+    .justfile(
+      "
+        [cache(outputs = 'foo')]
+        [script]
+        bar:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("--dry-run")
+    .stderr("echo bar\n")
+    .success();
+}
+
 #[test]
 fn hit_prints_verbose_message() {
   let output = Test::new()
```
