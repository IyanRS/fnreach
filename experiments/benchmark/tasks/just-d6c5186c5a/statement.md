# Preserve `eager` keyword in `--dump` and `--fmt`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lazy.rs b/tests/lazy.rs
index 2d0e177d..363d5c4b 100644
--- a/tests/lazy.rs
+++ b/tests/lazy.rs
@@ -336,3 +336,19 @@ fn eager_assignments_are_evaluated() {
     )
     .failure();
 }
+
+#[test]
+fn eager_assignment_dump() {
+  assert_dump(
+    "
+      set lazy
+
+      eager foo := 'bar'
+    ",
+    "
+      set lazy
+
+      eager foo := 'bar'
+    ",
+  );
+}
```
