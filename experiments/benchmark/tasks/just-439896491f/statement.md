# Add cache key to verbose output

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index bf74f872..b254fa90 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -1051,3 +1051,49 @@ fn no_cache_does_not_write_cache_entries() {
 
   assert!(!output.tempdir.path().join(".justcache").exists());
 }
+
+#[test]
+fn prints_cache_key() {
+  Test::new()
+    .justfile(
+      "
+        [cache]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("-vv")
+    .stdout("bar\n")
+    .stderr_regex(unindent(
+      r#"
+        ===> running recipe `foo`...
+        ===> cache key [[:xdigit:]]{64}:
+        \{
+          "body": \[
+            .*
+          \],
+          "environment": \{\},
+          "executor": \{
+            "type": "command",
+            "command": ".*",
+            "arguments": \[
+              .*
+            \]
+          \},
+          "extra": null,
+          "inputs": null,
+          "positional": null,
+          "recipe": "foo",
+          "working_directory": ".*"
+        \}
+
+
+
+        echo bar
+
+      "#,
+    ))
+    .success();
+}
```
