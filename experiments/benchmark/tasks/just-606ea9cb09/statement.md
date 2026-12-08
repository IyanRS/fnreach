# Add extension to cache key

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index 15f4b792..2f23f452 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -245,6 +245,36 @@ fn interpreter_invalidates_cache() {
     .success();
 }
 
+#[test]
+fn extension_invalidates_cache() {
+  Test::new()
+    .justfile(
+      "
+        [cache]
+        [extension('.aaa')]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .unstable()
+    .stdout("bar\n")
+    .success()
+    .test()
+    .justfile(
+      "
+        [cache]
+        [extension('.bbb')]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .unstable()
+    .stdout("bar\n")
+    .success();
+}
+
 #[test]
 fn working_directory_invalidates_cache() {
   Test::new()
@@ -1055,6 +1085,7 @@ fn prints_cache_key() {
               .*
             \]
           \},
+          "extension": null,
           "extra": null,
           "inputs": null,
           "positional": null,
```
