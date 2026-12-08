# Don't show flag placeholders in `--usage`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/usage.rs b/tests/usage.rs
index d00c51e5..52cc5d20 100644
--- a/tests/usage.rs
+++ b/tests/usage.rs
@@ -65,3 +65,26 @@ foo a b c='abc' d e f='xyz' g='bar' *h:
     )
     .success();
 }
+
+#[test]
+fn flags_have_no_value_placeholder() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, flag, help = 'a flag')]
+        foo bar:
+      ",
+    )
+    .args(["--usage", "foo"])
+    .unstable()
+    .stdout(
+      "
+        Usage: just foo [OPTIONS]
+        Options:
+              --bar a flag
+      ",
+    )
+    .success();
+}
```
