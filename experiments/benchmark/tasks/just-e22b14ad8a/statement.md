# Truncate cache entry before writing

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index 2f23f452..0fb666ae 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -981,6 +981,35 @@ fn clean_path_removes_empty_entries() {
   assert!(!output.tempdir.path().join(".justcache").exists());
 }
 
+#[test]
+fn cache_save_truncates_stale_entry() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(outputs = 'foo')]
+        [script]
+        bar:
+          touch foo
+      ",
+    )
+    .unstable()
+    .success();
+
+  let entry = fs::read_dir(output.tempdir.path().join(".justcache"))
+    .unwrap()
+    .next()
+    .unwrap()
+    .unwrap()
+    .path();
+
+  fs::remove_file(output.tempdir.path().join("foo")).unwrap();
+  fs::write(&entry, "x".repeat(100)).unwrap();
+
+  let _output = output.test().unstable().success();
+
+  assert_eq!(fs::read_to_string(entry).unwrap(), r#"{"recipe":"bar"}"#);
+}
+
 #[test]
 fn hit_prints_verbose_message() {
   Test::new()
```
