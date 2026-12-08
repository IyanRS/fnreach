# Add file inputs to cached recipes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index dddbbb13..f5ec2501 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -598,6 +598,58 @@ fn env_attribute_overrides_export_in_script() {
     .success();
 }
 
+#[test]
+fn cache_inputs_dump() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [cache(inputs = ['foo', 'bar'])]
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
+        [cache(inputs=['foo', 'bar'])]
+        [script]
+        baz:
+            echo baz
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn cache_unknown_keyword() {
+  Test::new()
+    .justfile(
+      "
+        [cache(input = 'foo')]
+        [script]
+        baz:
+          echo baz
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr(
+      "
+        error: unknown keyword `input` for `cache` attribute
+         ——▶ justfile:1:8
+          │
+        1 │ [cache(input = 'foo')]
+          │        ^^^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn env_attribute_duplicate_last_wins() {
   Test::new()
diff --git a/tests/cache.rs b/tests/cache.rs
index db5bbbbc..7a524df6 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -213,7 +213,6 @@ fn unexported_variable_does_not_invalidate_cache() {
   Test::with_tempdir(output.tempdir)
     .env("JUST_UNSTABLE", "1")
     .args(["value=baz", "foo"])
-    .stdout("")
     .success();
 }
 
@@ -283,6 +282,179 @@ fn working_directory_invalidates_cache() {
     .success();
 }
 
+#[test]
+fn input_invalidates_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(inputs = 'foo')]
+        [script]
+        bar:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write("foo", "a")
+    .stdout("bar\n")
+    .success();
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .write("foo", "b")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn multiple_inputs_invalidate_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        set lists
+
+        [cache(inputs = ['foo', 'baz'])]
+        [script]
+        bar:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write("foo", "a")
+    .write("baz", "a")
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .write("baz", "b")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn input_expression_evaluated_with_arguments() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(inputs = file)]
+        [script]
+        bar file:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write("foo", "a")
+    .args(["bar", "foo"])
+    .stdout("bar\n")
+    .success();
+
+  let output = Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .args(["bar", "foo"])
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .write("foo", "b")
+    .args(["bar", "foo"])
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn symlink_to_file_is_followed() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache(inputs = 'link')]
+        [script]
+        bar:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write("foo", "a")
+    .symlink("foo", "link")
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .env("JUST_UNSTABLE", "1")
+    .success();
+}
+
+#[test]
+fn missing_input_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        [cache(inputs = 'foo')]
+        [script]
+        bar:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr_regex(r"error: cache input does not exist: `.*foo`\n")
+    .failure();
+}
+
+#[test]
+fn directory_input_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        [cache(inputs = 'foo')]
+        [script]
+        bar:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .create_dir("foo")
+    .stderr_regex(r"error: cache input is directory: `.*foo`\n")
+    .failure();
+}
+
+#[test]
+fn symlink_to_directory_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        [cache(inputs = 'link')]
+        [script]
+        bar:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .create_dir("foo")
+    .symlink("foo", "link")
+    .stderr_regex(r"error: cache input is directory: `.*link`\n")
+    .failure();
+}
+
+#[test]
+fn dry_run_skips_input_checking() {
+  Test::new()
+    .justfile(
+      "
+        [cache(inputs = 'foo')]
+        [script]
+        bar:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("--dry-run")
+    .stderr("echo bar\n")
+    .success();
+}
+
 #[test]
 fn hit_prints_verbose_message() {
   let output = Test::new()
```
