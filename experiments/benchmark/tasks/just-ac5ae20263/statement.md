# Use interpreter file name to determine script shell kind

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/script.rs b/tests/script.rs
index 19829406..d933dcde 100644
--- a/tests/script.rs
+++ b/tests/script.rs
@@ -497,3 +497,25 @@ fn script_and_shell_attribute_forbidden() {
     )
     .failure();
 }
+
+#[cfg(unix)]
+#[test]
+fn use_final_path_component_of_script_interpreter_to_determine_shell_kind() {
+  Test::new()
+    .write_executable(
+      "pwsh.exe",
+      "
+        #!/bin/sh
+        basename $1
+      ",
+    )
+    .justfile(
+      "
+        [script('./pwsh.exe')]
+        foo:
+      ",
+    )
+    .arg("foo")
+    .stdout("foo.ps1\n")
+    .success();
+}
```
