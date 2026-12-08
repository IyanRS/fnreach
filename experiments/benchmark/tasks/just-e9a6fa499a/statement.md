# Add `[continue]` attribute

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 2dc34ff2..dddbbb13 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -46,6 +46,27 @@ fn duplicate_attributes_are_disallowed() {
     .failure();
 }
 
+#[test]
+fn continue_attribute_rejects_invalid_signal() {
+  Test::new()
+    .justfile(
+      "
+        [continue('SIGTERM')]
+        foo:
+      ",
+    )
+    .stderr(
+      "
+        error: invalid signal `SIGTERM`: expected `SIGHUP`, `SIGINT`, or `SIGQUIT`
+         ——▶ justfile:1:11
+          │
+        1 │ [continue('SIGTERM')]
+          │           ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn multiple_attributes_one_line() {
   Test::new()
diff --git a/tests/json.rs b/tests/json.rs
index 99ad8f3e..f88a65be 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -931,6 +931,54 @@ fn attribute() {
   );
 }
 
+#[test]
+fn continue_attribute_default() {
+  case(
+    "
+      [continue]
+      foo:
+    ",
+    Module {
+      first: Some("foo"),
+      recipes: [(
+        "foo",
+        Recipe {
+          attributes: [json!({"continue": []})].into(),
+          name: "foo",
+          namepath: "foo",
+          ..default()
+        },
+      )]
+      .into(),
+      ..default()
+    },
+  );
+}
+
+#[test]
+fn continue_attribute_signals() {
+  case(
+    "
+      [continue('SIGINT', 'SIGHUP')]
+      foo:
+    ",
+    Module {
+      first: Some("foo"),
+      recipes: [(
+        "foo",
+        Recipe {
+          attributes: [json!({"continue": ["SIGHUP", "SIGINT"]})].into(),
+          name: "foo",
+          namepath: "foo",
+          ..default()
+        },
+      )]
+      .into(),
+      ..default()
+    },
+  );
+}
+
 #[test]
 fn single_metadata_attribute() {
   case(
diff --git a/tests/signals.rs b/tests/signals.rs
index cc6829ff..2d65b798 100644
--- a/tests/signals.rs
+++ b/tests/signals.rs
@@ -5,6 +5,16 @@ fn kill(child: &Child, signal: Signal) {
 }
 
 fn interrupt_test(arguments: &[&str], justfile: &str) {
+  signal_test(arguments, justfile, Signal::SIGINT, 130, "");
+}
+
+fn signal_test(
+  arguments: &[&str],
+  justfile: &str,
+  signal: Signal,
+  expected_code: i32,
+  expected_stdout: &str,
+) {
   let tmp = tempdir();
   let mut justfile_path = tmp.path().to_path_buf();
   justfile_path.push("justfile");
@@ -12,7 +22,7 @@ fn interrupt_test(arguments: &[&str], justfile: &str) {
 
   let start = Instant::now();
 
-  let mut child = Command::new(JUST)
+  let child = Command::new(JUST)
     .current_dir(&tmp)
     .args(arguments)
     .stdout(Stdio::piped())
@@ -22,9 +32,9 @@ fn interrupt_test(arguments: &[&str], justfile: &str) {
 
   while start.elapsed() < Duration::from_millis(500) {}
 
-  kill(&child, Signal::SIGINT);
+  kill(&child, signal);
 
-  let status = child.wait().unwrap();
+  let output = child.wait_with_output().unwrap();
 
   let elapsed = start.elapsed();
 
@@ -38,7 +48,9 @@ fn interrupt_test(arguments: &[&str], justfile: &str) {
     "process returned too early : {elapsed:?}"
   );
 
-  assert_eq!(status.code(), Some(130));
+  assert_eq!(output.status.code(), Some(expected_code));
+
+  assert_eq!(str::from_utf8(&output.stdout).unwrap(), expected_stdout);
 }
 
 #[test]
@@ -86,6 +98,123 @@ fn interrupt_command() {
   interrupt_test(&["--command", "sleep", "1"], "");
 }
 
+#[test]
+#[ignore]
+fn continue_default_line() {
+  signal_test(
+    &[],
+    "
+        [continue]
+        default:
+          @trap 'exit 0' INT; sleep 1
+      ",
+    Signal::SIGINT,
+    0,
+    "",
+  );
+}
+
+#[test]
+#[ignore]
+fn continue_default_shebang() {
+  signal_test(
+    &[],
+    "
+        [continue]
+        default:
+          #!/usr/bin/env sh
+          trap 'exit 0' INT
+          sleep 1
+      ",
+    Signal::SIGINT,
+    0,
+    "",
+  );
+}
+
+#[test]
+#[ignore]
+fn continue_default_excludes_quit() {
+  signal_test(
+    &[],
+    "
+        [continue]
+        default:
+          @trap 'exit 0' QUIT; sleep 1
+      ",
+    Signal::SIGQUIT,
+    131,
+    "",
+  );
+}
+
+#[test]
+#[ignore]
+fn continue_runs_subsequents() {
+  signal_test(
+    &[],
+    "
+        [continue]
+        default: && cleanup
+          @trap 'exit 0' INT; sleep 1
+
+        cleanup:
+          @echo cleanup
+      ",
+    Signal::SIGINT,
+    0,
+    "cleanup\n",
+  );
+}
+
+#[test]
+#[ignore]
+fn continue_default_excludes_hangup() {
+  signal_test(
+    &[],
+    "
+        [continue]
+        default:
+          @trap 'exit 0' HUP; sleep 1
+      ",
+    Signal::SIGHUP,
+    129,
+    "",
+  );
+}
+
+#[test]
+#[ignore]
+fn continue_hangup_opt_in() {
+  signal_test(
+    &[],
+    "
+        [continue('SIGHUP')]
+        default:
+          @trap 'exit 0' HUP; sleep 1
+      ",
+    Signal::SIGHUP,
+    0,
+    "",
+  );
+}
+
+#[test]
+#[ignore]
+fn continue_explicit_excludes_unlisted() {
+  signal_test(
+    &[],
+    "
+        [continue('SIGINT')]
+        default:
+          @trap 'exit 0' QUIT; sleep 1
+      ",
+    Signal::SIGQUIT,
+    131,
+    "",
+  );
+}
+
 // This test is ignored because it is sensitive to the process signal mask.
 // Programs like `watchexec` and `cargo-watch` change the signal mask to ignore
 // `SIGHUP`, which causes this test to fail.
```
