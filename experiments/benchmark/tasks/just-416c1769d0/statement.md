# Format multiple files with `--fmt-files`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/completions.rs b/tests/completions.rs
index b5e643a7..31e4aa14 100644
--- a/tests/completions.rs
+++ b/tests/completions.rs
@@ -552,3 +552,15 @@ fn clean_aliases() {
     .stdout_regex("bar\nb\nf\nfoo\nbar\nb\n.\nfoo.just\njustfile\n--.*")
     .success();
 }
+
+#[test]
+fn fmt_files() {
+  Test::new()
+    .justfile("")
+    .write("foo", "")
+    .shell(false)
+    .env("JUST_COMPLETE", "fish")
+    .args(complete_args(&["--fmt-files", ""]))
+    .stdout("foo\njustfile\n")
+    .success();
+}
diff --git a/tests/format.rs b/tests/format.rs
index 80063358..f2ea8ba0 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -6,9 +6,9 @@ fn check_without_fmt() {
     .arg("--check")
     .justfile("")
     .stderr_regex(
-      "error: the following required arguments were not provided:
-  --fmt
-(.|\\n)+",
+      r"error: the following required arguments were not provided:
+  <--fmt\|--fmt-files <FILE>\.\.\.>
+(.|\n)+",
     )
     .status(2);
 }
@@ -2024,3 +2024,58 @@ fn allow_empty_justfile() {
     .args(["--fmt", "--check"])
     .success();
 }
+
+#[test]
+fn format_files() {
+  Test::new()
+    .write("foo", "x   := 'foo'")
+    .write("bar", "y :=  'bar'")
+    .args(["--fmt-files", "foo", "bar"])
+    .expect_file("foo", "x := 'foo'\n")
+    .expect_file("bar", "y := 'bar'\n")
+    .stderr(
+      "
+        wrote justfile to `foo`
+        wrote justfile to `bar`
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn format_file_in_subdirectory() {
+  Test::new()
+    .write("foo/bar", "x   := 'baz'")
+    .args(["--fmt-files", "foo/bar"])
+    .expect_file("foo/bar", "x := 'baz'\n")
+    .stderr("wrote justfile to `foo/bar`\n")
+    .success();
+}
+
+#[test]
+fn format_file_with_equals_sign() {
+  Test::new()
+    .write("foo=bar", "x   := 'baz'")
+    .args(["--fmt-files", "foo=bar"])
+    .expect_file("foo=bar", "x := 'baz'\n")
+    .stderr("wrote justfile to `foo=bar`\n")
+    .success();
+}
+
+#[test]
+fn format_files_check() {
+  Test::new()
+    .write("foo", "")
+    .args(["--fmt-files", "foo", "--check"])
+    .success();
+}
+
+#[test]
+fn search_directory_after_check() {
+  Test::new()
+    .justfile("")
+    .write("foo/justfile", "x   := 'bar'")
+    .current_dir("foo")
+    .args(["--fmt", "--check", ".."])
+    .success();
+}
```
