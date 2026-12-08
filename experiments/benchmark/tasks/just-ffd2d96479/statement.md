# Require unicode paths

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/non_unicode.rs b/tests/non_unicode.rs
index e03427ac..423b7f9f 100644
--- a/tests/non_unicode.rs
+++ b/tests/non_unicode.rs
@@ -1,39 +1,29 @@
 use {super::*, std::os::unix::ffi::OsStrExt};
 
-fn non_unicode_dir_name() -> &'static std::ffi::OsStr {
-  std::ffi::OsStr::from_bytes(b"foo\xff")
-}
-
 #[test]
-fn warn_for_non_unicode_invocation_directory() {
+fn non_unicode_invocation_directory_is_an_error() {
+  let dir = std::ffi::OsStr::from_bytes(b"foo\xff");
   let tempdir = tempdir();
-  let dir = tempdir.path().join(non_unicode_dir_name());
-  fs::create_dir(&dir).unwrap();
-  fs::write(dir.join("justfile"), "default:\n\ttrue\n").unwrap();
+  fs::create_dir(tempdir.path().join(dir)).unwrap();
 
   Test::with_tempdir(tempdir)
-    .current_dir(non_unicode_dir_name())
-    .stderr_regex(
-      ".*The invocation directory path `[^`]+` is not Unicode\\. Just is considering phasing-out \
-      support for non-Unicode paths\\. If you see this warning, please leave a comment on \
-      https://github\\.com/casey/just/issues/3229\\. Thank you!.*",
-    )
-    .success();
+    .current_dir(dir)
+    .stderr_regex("^error: current directory is not valid unicode: `.*/foo\u{FFFD}`\n$")
+    .failure();
 }
 
 #[test]
-fn warn_for_non_unicode_justfile_path() {
+fn non_unicode_sibling_files_are_ignored() {
   let tempdir = tempdir();
-  let dir = tempdir.path().join(non_unicode_dir_name());
-  fs::create_dir(&dir).unwrap();
-  fs::write(dir.join("justfile"), "default:\n\ttrue\n").unwrap();
+  fs::write(
+    tempdir.path().join(std::ffi::OsStr::from_bytes(b"foo\xff")),
+    "",
+  )
+  .unwrap();
 
   Test::with_tempdir(tempdir)
-    .current_dir(non_unicode_dir_name())
-    .stderr_regex(
-      ".*The justfile path `[^`]+` is not Unicode\\. Just is considering phasing-out support for \
-      non-Unicode paths\\. If you see this warning, please leave a comment on \
-      https://github\\.com/casey/just/issues/3229\\. Thank you!.*",
-    )
+    .justfile("foo:\n echo bar")
+    .stdout("bar\n")
+    .stderr("echo bar\n")
     .success();
 }
```
