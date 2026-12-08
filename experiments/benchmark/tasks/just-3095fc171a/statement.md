# Use consistent spacing in `--usage` output

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/usage.rs b/tests/usage.rs
index 52cc5d20..bd6aa07b 100644
--- a/tests/usage.rs
+++ b/tests/usage.rs
@@ -66,6 +66,76 @@ foo a b c='abc' d e f='xyz' g='bar' *h:
     .success();
 }
 
+#[test]
+fn no_sections() {
+  Test::new()
+    .justfile("foo:")
+    .args(["--usage", "foo"])
+    .stdout("Usage: just foo\n")
+    .success();
+}
+
+#[test]
+fn arguments_only() {
+  Test::new()
+    .justfile("foo bar:")
+    .args(["--usage", "foo"])
+    .stdout(
+      "
+        Usage: just foo bar
+
+        Arguments:
+          bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn options_only() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', short='b')]
+        foo bar:
+      ",
+    )
+    .args(["--usage", "foo"])
+    .stdout(
+      "
+        Usage: just foo [OPTIONS]
+
+        Options:
+          -b bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn arguments_and_options() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', short='b')]
+        foo bar baz:
+      ",
+    )
+    .args(["--usage", "foo"])
+    .stdout(
+      "
+        Usage: just foo [OPTIONS] baz
+
+        Arguments:
+          baz
+
+        Options:
+          -b bar
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn flags_have_no_value_placeholder() {
   Test::new()
@@ -82,6 +152,7 @@ fn flags_have_no_value_placeholder() {
     .stdout(
       "
         Usage: just foo [OPTIONS]
+
         Options:
               --bar a flag
       ",
```
