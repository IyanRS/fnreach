# Only emit byte order mark for Powershell on Windows

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/shebang.rs b/tests/shebang.rs
index 844dab94..84b1a42b 100644
--- a/tests/shebang.rs
+++ b/tests/shebang.rs
@@ -51,6 +51,31 @@ fn powershell_utf8() {
     .success();
 }
 
+#[test]
+fn powershell_shebang_on_unix_has_no_bom() {
+  if cfg!(not(unix)) {
+    return;
+  }
+
+  let tempdir = tempdir();
+
+  let pwsh = tempdir.path().canonicalize().unwrap().join("pwsh");
+
+  #[cfg(unix)]
+  std::os::unix::fs::symlink(which("cat").unwrap(), &pwsh).unwrap();
+
+  Test::with_tempdir(tempdir)
+    .justfile(
+      "
+        foo:
+          #!{{justfile_directory()}}/pwsh
+          echo bar
+      ",
+    )
+    .stdout(format!("#!{}\n\necho bar\n", pwsh.to_str().unwrap()))
+    .success();
+}
+
 #[test]
 fn cmd() {
   if cfg!(not(windows)) {
```
