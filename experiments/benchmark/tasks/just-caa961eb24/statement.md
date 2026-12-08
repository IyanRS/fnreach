# Fix working directory cache key

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index bf69a629..c36d1e5b 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -667,6 +667,32 @@ fn dry_run_skips_output_checking() {
     .success();
 }
 
+#[test]
+fn current_directory_invalidates_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache]
+        [no-cd]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .create_dir("a")
+    .create_dir("b")
+    .current_dir("a")
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .current_dir("b")
+    .stdout("bar\n")
+    .success();
+}
+
 #[test]
 fn hit_prints_verbose_message() {
   let output = Test::new()
```
