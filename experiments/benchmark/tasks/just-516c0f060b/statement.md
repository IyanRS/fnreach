# Clear signal handler when infallible line catches signal

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/signals.rs b/tests/signals.rs
index 2d65b798..a2c9280d 100644
--- a/tests/signals.rs
+++ b/tests/signals.rs
@@ -215,6 +215,22 @@ fn continue_explicit_excludes_unlisted() {
   );
 }
 
+#[test]
+#[ignore]
+fn infallible_line_clears_caught_signal() {
+  signal_test(
+    &[],
+    "
+        default:
+          -@sleep 1
+          @echo foo
+      ",
+    Signal::SIGINT,
+    0,
+    "foo\n",
+  );
+}
+
 // This test is ignored because it is sensitive to the process signal mask.
 // Programs like `watchexec` and `cargo-watch` change the signal mask to ignore
 // `SIGHUP`, which causes this test to fail.
```
