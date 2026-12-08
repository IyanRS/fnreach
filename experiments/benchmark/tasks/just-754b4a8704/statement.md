# Reject extra arguments to `--groups`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/groups.rs b/tests/groups.rs
index 581dadf5..9b8844aa 100644
--- a/tests/groups.rs
+++ b/tests/groups.rs
@@ -392,3 +392,17 @@ fn list_group_with_submodules() {
     )
     .success();
 }
+
+#[test]
+fn reject_extra_arguments() {
+  Test::new()
+    .justfile(
+      "
+        [group('foo')]
+        bar:
+      ",
+    )
+    .args(["--groups", "baz"])
+    .stderr("error: `--groups` used with unexpected argument: `baz`\n")
+    .failure();
+}
```
