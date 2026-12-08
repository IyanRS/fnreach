# Reject search-path-prefixes with `--global-justfile`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/global.rs b/tests/global.rs
index 5c3dfe07..13a76372 100644
--- a/tests/global.rs
+++ b/tests/global.rs
@@ -105,3 +105,20 @@ fn case_insensitive() {
     .stdout("foo\n")
     .success();
 }
+
+#[test]
+fn forbid_search_path_prefix() {
+  let tempdir = tempdir();
+
+  let path = tempdir.path().to_owned();
+
+  Test::with_tempdir(tempdir)
+    .write(".config/just/justfile", "foo:\n  @echo global\n")
+    .env("HOME", path.to_str().unwrap())
+    .args(["--global-justfile", "sub/foo"])
+    .stderr(
+      "error: path-prefixed recipes may not be used with `--global-justfile`, \
+      `--working-directory`, or `--justfile`\n",
+    )
+    .status(1);
+}
```
