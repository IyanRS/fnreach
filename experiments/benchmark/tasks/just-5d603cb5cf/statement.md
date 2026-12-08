# Add `--clean` subcommand for clearing recipe cache

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index f8353c24..ee589d2e 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -726,6 +726,78 @@ fn current_directory_invalidates_cache() {
     .success();
 }
 
+#[test]
+fn clean_removes_cache_directory() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+
+  let cache = output.tempdir.path().join(".justcache");
+  assert!(cache.exists());
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .arg("--clean")
+    .success();
+
+  assert!(!output.tempdir.path().join(".justcache").exists());
+}
+
+#[test]
+fn clean_removes_entries_but_leaves_unexpected_entries() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .write(".justcache/foo", "bar")
+    .arg("--clean")
+    .success();
+
+  let cache = output.tempdir.path().join(".justcache");
+
+  let entries = fs::read_dir(&cache)
+    .unwrap()
+    .map(|entry| entry.unwrap().path())
+    .collect::<Vec<PathBuf>>();
+
+  assert_eq!(entries, &[cache.join("foo")]);
+}
+
+#[test]
+fn clean_succeeds_without_cache_directory() {
+  let output = Test::new()
+    .justfile(
+      "
+        foo:
+          echo bar
+      ",
+    )
+    .arg("--clean")
+    .success();
+
+  assert!(!output.tempdir.path().join(".justcache").exists());
+}
+
 #[test]
 fn hit_prints_verbose_message() {
   let output = Test::new()
```
