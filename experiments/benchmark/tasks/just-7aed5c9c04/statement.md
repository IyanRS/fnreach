# Allow `--working-directory` without `--justfile`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/init.rs b/tests/init.rs
index b6b39a21..c0a5c87f 100644
--- a/tests/init.rs
+++ b/tests/init.rs
@@ -185,6 +185,17 @@ fn justfile_name_from_search_directory() {
     .success();
 }
 
+#[test]
+fn working_directory_without_justfile() {
+  Test::new()
+    .create_dir(".git")
+    .create_dir("foo")
+    .args(["--init", "--working-directory", "foo"])
+    .stderr_regex(r"wrote justfile to `.*[\\/]foo[\\/]justfile`\n")
+    .expect_file("foo/justfile", INIT_JUSTFILE)
+    .success();
+}
+
 #[test]
 fn fmt_compatibility() {
   Test::new()
diff --git a/tests/working_directory.rs b/tests/working_directory.rs
index 375d56ab..d803fdd1 100644
--- a/tests/working_directory.rs
+++ b/tests/working_directory.rs
@@ -173,6 +173,31 @@ fn search_dir_parent() -> Result<(), Box<dyn Error>> {
   Ok(())
 }
 
+#[test]
+fn working_directory_without_justfile() {
+  Test::new()
+    .justfile(
+      r#"
+        foo:
+          @echo "$(basename "$PWD")"
+      "#,
+    )
+    .create_dir("bar")
+    .args(["--working-directory", "bar", "foo"])
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn working_directory_without_justfile_searches_from_working_directory() {
+  Test::new()
+    .justfile("foo:\n  @echo baz\n")
+    .write("bar/justfile", "foo:\n  @echo bar\n")
+    .args(["--working-directory", "bar", "foo"])
+    .stdout("bar\n")
+    .success();
+}
+
 #[test]
 fn setting() {
   Test::new()
```
