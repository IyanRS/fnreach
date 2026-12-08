# Include path in `canonicalize()` error message

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/functions.rs b/tests/functions.rs
index a7815aa2..ac42bf30 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -1105,6 +1105,17 @@ fn canonicalize() {
     .success();
 }
 
+#[test]
+fn canonicalize_error_omits_path() {
+  Test::new()
+    .justfile("x := canonicalize('foo')")
+    .args(["--evaluate", "x"])
+    .stderr_regex(
+      "error: call to function `canonicalize` failed: I/O error canonicalizing `foo`: .*",
+    )
+    .failure();
+}
+
 #[test]
 fn encode_uri_component() {
   assert_eval(
```
