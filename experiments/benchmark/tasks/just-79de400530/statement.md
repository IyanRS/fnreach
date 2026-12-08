# Remove empty cache entries with `just --clean`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index 4d627b65..caa98c54 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -943,6 +943,39 @@ fn clean_path_removes_exact_recipe() {
   assert_eq!(entries, &[r#"{"recipe":"bar"}"#]);
 }
 
+#[test]
+fn clean_path_removes_empty_entries() {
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
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .args(["--clean", "bar"])
+    .stderr("removed 1 cache entry\n")
+    .success();
+
+  assert!(!output.tempdir.path().join(".justcache").exists());
+}
+
 #[test]
 fn hit_prints_verbose_message() {
   let output = Test::new()
```
