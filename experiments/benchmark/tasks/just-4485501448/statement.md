# Add extra user-supplied cache key

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index cd679c3f..9cc8c18b 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -598,6 +598,34 @@ fn env_attribute_overrides_export_in_script() {
     .success();
 }
 
+#[test]
+fn cache_extra_dump() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [cache(extra = 'a', inputs = ['foo'], outputs = ['bar'])]
+        [script]
+        baz:
+          echo baz
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("--dump")
+    .stdout(
+      "
+        set lists
+
+        [cache(extra='a', inputs=['foo'], outputs=['bar'])]
+        [script]
+        baz:
+            echo baz
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn cache_inputs_dump() {
   Test::new()
diff --git a/tests/cache.rs b/tests/cache.rs
index c36d1e5b..e4039676 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -282,6 +282,36 @@ fn working_directory_invalidates_cache() {
     .success();
 }
 
+#[test]
+fn extra_invalidates_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        value := 'default'
+
+        [cache(extra = value)]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["value=a", "foo"])
+    .stdout("bar\n")
+    .success();
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .args(["value=a", "foo"])
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .args(["value=b", "foo"])
+    .stdout("bar\n")
+    .success();
+}
+
 #[test]
 fn input_invalidates_cache() {
   let output = Test::new()
```
