# Ignore sigils on continuation lines

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/guards.rs b/tests/guards.rs
index 4a8c5083..fb3b6020 100644
--- a/tests/guards.rs
+++ b/tests/guards.rs
@@ -81,3 +81,45 @@ fn guard_lines_are_ignored_without_setting() {
     .stdout("bar\n")
     .success();
 }
+
+#[test]
+fn sigils_are_ignored_on_continuation_lines() {
+  Test::new()
+    .justfile(
+      "
+        set guards
+
+        foo:
+          echo a \\
+          -?bar
+      ",
+    )
+    .stdout("a -?bar\n")
+    .stderr("echo a -?bar\n")
+    .success();
+}
+
+#[test]
+fn sigils_are_recognized_after_ignored_comments() {
+  Test::new()
+    .justfile(
+      "
+        set guards
+        set ignore-comments
+
+        foo:
+          # comment \\
+          -?bar
+      ",
+    )
+    .stderr(
+      "
+        error: the guard `?` and infallible `-` sigils may not be used together
+         ——▶ justfile:6:3
+          │
+        6 │   -?bar
+          │   ^^^^^
+      ",
+    )
+    .failure();
+}
```
