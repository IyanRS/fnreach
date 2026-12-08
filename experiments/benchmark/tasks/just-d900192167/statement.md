# Ignore broken pipe errors when printing to standard output

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lib.rs b/tests/lib.rs
index bda43a33..5b160fa0 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -11,7 +11,7 @@ use {
     error::Error,
     fmt::Debug,
     fs,
-    io::Write,
+    io::{self, Write},
     iter,
     path::{MAIN_SEPARATOR, MAIN_SEPARATOR_STR, Path, PathBuf},
     process::{Command, Stdio},
@@ -159,6 +159,7 @@ mod parallel;
 mod parameters;
 mod parser;
 mod positional_arguments;
+mod print;
 mod private;
 mod quiet;
 mod quote;
diff --git a/tests/print.rs b/tests/print.rs
new file mode 100644
index 00000000..8c410ecb
--- /dev/null
+++ b/tests/print.rs
@@ -0,0 +1,24 @@
+use super::*;
+
+#[test]
+fn broken_pipe_is_ignored() {
+  let tempdir = tempdir();
+
+  fs::write(tempdir.path().join("justfile"), "foo:\n").unwrap();
+
+  let (reader, writer) = io::pipe().unwrap();
+
+  drop(reader);
+
+  let output = Command::new(JUST)
+    .arg("--list")
+    .current_dir(tempdir.path())
+    .stdin(Stdio::null())
+    .stdout(writer)
+    .stderr(Stdio::piped())
+    .output()
+    .unwrap();
+
+  assert!(output.status.success());
+  assert!(output.stderr.is_empty());
+}
```
