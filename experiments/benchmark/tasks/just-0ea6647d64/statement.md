# Resolve variables in `[cache]` expressions

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index 6218a42b..15f4b792 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -1070,3 +1070,75 @@ fn prints_cache_key() {
     ))
     .success();
 }
+
+#[test]
+fn cache_extra_variables_are_resolved() {
+  Test::new()
+    .justfile(
+      "
+        [cache(extra = undefined)]
+        [script('sh')]
+        foo:
+          echo bar
+      ",
+    )
+    .unstable()
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:1:16
+          │
+        1 │ [cache(extra = undefined)]
+          │                ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn cache_inputs_variables_are_resolved() {
+  Test::new()
+    .justfile(
+      "
+        [cache(inputs = undefined)]
+        [script('sh')]
+        foo:
+          echo bar
+      ",
+    )
+    .unstable()
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:1:17
+          │
+        1 │ [cache(inputs = undefined)]
+          │                 ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn cache_outputs_variables_are_resolved() {
+  Test::new()
+    .justfile(
+      "
+        [cache(outputs = undefined)]
+        [script('sh')]
+        foo:
+          echo bar
+      ",
+    )
+    .unstable()
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:1:18
+          │
+        1 │ [cache(outputs = undefined)]
+          │                  ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
```
