# Add additional cache keys

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index 454d1acc..660a0803 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -46,11 +46,11 @@ fn entry_is_created_with_empty_object() {
         [cache]
         [script]
         foo:
-          echo bar >> count
+          echo bar
       ",
     )
     .env("JUST_UNSTABLE", "1")
-    .expect_file("count", "bar\n")
+    .stdout("bar\n")
     .success();
 
   let entries = fs::read_dir(output.tempdir.path().join(".justcache"))
@@ -65,21 +65,21 @@ fn entry_is_created_with_empty_object() {
 
 #[test]
 fn hit_skips_execution() {
-  let justfile = "
-    [cache]
-    [script]
-    foo:
-      echo bar
-  ";
-
   let output = Test::new()
-    .justfile(justfile)
+    .justfile(
+      "
+        [cache]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
     .env("JUST_UNSTABLE", "1")
     .stdout("bar\n")
     .success();
 
   Test::with_tempdir(output.tempdir)
-    .justfile(justfile)
+    .no_justfile()
     .env("JUST_UNSTABLE", "1")
     .success();
 }
@@ -145,21 +145,165 @@ fn different_recipes_do_not_share_entries() {
 }
 
 #[test]
-fn hit_prints_verbose_message() {
-  let justfile = "
-    [cache]
-    [script]
-    foo:
-      echo bar >> count
-  ";
+fn positional_arguments_invalidate_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache]
+        [positional-arguments]
+        [script]
+        foo *args:
+          echo $1
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "bar"])
+    .stdout("bar\n")
+    .success();
 
+  Test::with_tempdir(output.tempdir)
+    .no_justfile()
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "baz"])
+    .stdout("baz\n")
+    .success();
+}
+
+#[test]
+fn environment_invalidates_cache() {
   let output = Test::new()
-    .justfile(justfile)
+    .justfile(
+      "
+        export value := 'default'
+
+        [cache]
+        [script]
+        foo:
+          echo $value
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["value=bar", "foo"])
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .no_justfile()
+    .env("JUST_UNSTABLE", "1")
+    .args(["value=baz", "foo"])
+    .stdout("baz\n")
+    .success();
+}
+
+#[test]
+fn unexported_variable_does_not_invalidate_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        value := 'default'
+
+        [cache]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
     .env("JUST_UNSTABLE", "1")
+    .args(["value=bar", "foo"])
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .no_justfile()
+    .env("JUST_UNSTABLE", "1")
+    .args(["value=baz", "foo"])
+    .stdout("")
+    .success();
+}
+
+#[test]
+fn interpreter_invalidates_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        set script-interpreter := ['sh', '-eu']
+
+        [cache]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .justfile(
+      "
+        set script-interpreter := ['sh', '-u']
+
+        [cache]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn working_directory_invalidates_cache() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache]
+        [working-directory('a')]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .create_dir("a")
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .justfile(
+      "
+        [cache]
+        [working-directory('b')]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .create_dir("b")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn hit_prints_verbose_message() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache]
+        [script]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
     .success();
 
   Test::with_tempdir(output.tempdir)
-    .justfile(justfile)
+    .no_justfile()
     .env("JUST_UNSTABLE", "1")
     .arg("--verbose")
     .stderr(
```
