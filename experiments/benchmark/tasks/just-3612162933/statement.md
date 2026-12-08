# Use recipe path in usage hint

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/modules.rs b/tests/modules.rs
index eee7d07c..a3e02e6f 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -2135,3 +2135,19 @@ fn sugest_similarly_named_submodules() {
     )
     .status(1);
 }
+
+#[test]
+fn argument_count_mismatch_usage_hint_includes_module_path() {
+  Test::new()
+    .write("foo.just", "bar baz:\n  @echo {{ baz }}\n")
+    .justfile("mod foo")
+    .arg("foo::bar")
+    .stderr(
+      "
+        error: recipe `bar` got 0 positional arguments but takes 1
+        usage:
+            just foo::bar baz
+      ",
+    )
+    .failure();
+}
```
