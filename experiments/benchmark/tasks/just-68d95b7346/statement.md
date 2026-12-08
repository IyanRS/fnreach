# Add cached recipes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
new file mode 100644
index 00000000..454d1acc
--- /dev/null
+++ b/tests/cache.rs
@@ -0,0 +1,172 @@
+use super::*;
+
+#[test]
+fn cache_attribute_is_unstable() {
+  Test::new()
+    .justfile(
+      "
+        [cache]
+        [script('sh')]
+        foo:
+          echo bar
+      ",
+    )
+    .stderr_regex("error: cached recipes are currently unstable.*")
+    .failure();
+}
+
+#[test]
+fn cache_attribute_requires_script_recipe() {
+  Test::new()
+    .justfile(
+      "
+        [cache]
+        foo:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr(
+      "
+        error: recipe `foo` has invalid attribute `cache`
+         ——▶ justfile:2:1
+          │
+        2 │ foo:
+          │ ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn entry_is_created_with_empty_object() {
+  let output = Test::new()
+    .justfile(
+      "
+        [cache]
+        [script]
+        foo:
+          echo bar >> count
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .expect_file("count", "bar\n")
+    .success();
+
+  let entries = fs::read_dir(output.tempdir.path().join(".justcache"))
+    .unwrap()
+    .map(|entry| entry.unwrap().path())
+    .collect::<Vec<PathBuf>>();
+
+  assert_eq!(entries.len(), 1);
+  assert_eq!(entries[0].extension().unwrap(), "json");
+  assert_eq!(fs::read_to_string(&entries[0]).unwrap(), "{}");
+}
+
+#[test]
+fn hit_skips_execution() {
+  let justfile = "
+    [cache]
+    [script]
+    foo:
+      echo bar
+  ";
+
+  let output = Test::new()
+    .justfile(justfile)
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .justfile(justfile)
+    .env("JUST_UNSTABLE", "1")
+    .success();
+}
+
+#[test]
+fn body_change_invalidates_cache() {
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
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .justfile(
+      "
+        [cache]
+        [script]
+        foo:
+          echo baz
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("baz\n")
+    .success();
+}
+
+#[test]
+fn different_recipes_do_not_share_entries() {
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
+    .arg("foo")
+    .stdout("bar\n")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .justfile(
+      "
+        [cache]
+        [script]
+        bob:
+          echo bar
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("bob")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn hit_prints_verbose_message() {
+  let justfile = "
+    [cache]
+    [script]
+    foo:
+      echo bar >> count
+  ";
+
+  let output = Test::new()
+    .justfile(justfile)
+    .env("JUST_UNSTABLE", "1")
+    .success();
+
+  Test::with_tempdir(output.tempdir)
+    .justfile(justfile)
+    .env("JUST_UNSTABLE", "1")
+    .arg("--verbose")
+    .stderr(
+      "
+        ===> running recipe `foo`...
+        ===> cache hit, skipping invocation
+      ",
+    )
+    .success();
+}
diff --git a/tests/fallback.rs b/tests/fallback.rs
index 200e4cf4..5f18ed50 100644
--- a/tests/fallback.rs
+++ b/tests/fallback.rs
@@ -59,7 +59,7 @@ fn fallback_from_subdir_verbose_message() {
     .stderr(path(
       "
       Trying ../justfile
-      ===> Running recipe `bar`...
+      ===> running recipe `bar`...
       echo bar
       ",
     ))
diff --git a/tests/lib.rs b/tests/lib.rs
index 1f590d07..c64c14d8 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -53,6 +53,7 @@ mod attributes;
 mod backticks;
 mod booleans;
 mod byte_order_mark;
+mod cache;
 mod ceiling;
 mod changelog;
 mod choose;
diff --git a/tests/misc.rs b/tests/misc.rs
index ec954612..c9f4a7fa 100644
--- a/tests/misc.rs
+++ b/tests/misc.rs
@@ -235,7 +235,7 @@ fn verbose() {
     .arg("--verbose")
     .justfile("default:\n @echo hello")
     .stdout("hello\n")
-    .stderr("===> Running recipe `default`...\necho hello\n")
+    .stderr("===> running recipe `default`...\necho hello\n")
     .success();
 }
 
@@ -1904,7 +1904,7 @@ fn run_colors() {
       ",
     )
     .stdout("hi\n")
-    .stderr("\u{1b}[1;36m===> Running recipe `a`...\u{1b}[0m\n\u{1b}[1mecho hi\u{1b}[0m\n")
+    .stderr("\u{1b}[1;36m===> running recipe `a`...\u{1b}[0m\n\u{1b}[1mecho hi\u{1b}[0m\n")
     .success();
 }
 
@@ -1924,7 +1924,7 @@ fn no_highlight() {
       ",
     )
     .stdout("hi\n")
-    .stderr("\u{1b}[1;36m===> Running recipe `a`...\u{1b}[0m\necho hi\n")
+    .stderr("\u{1b}[1;36m===> running recipe `a`...\u{1b}[0m\necho hi\n")
     .success();
 }
 
diff --git a/tests/modules.rs b/tests/modules.rs
index b8e1b1c5..c2d48997 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -1646,7 +1646,7 @@ fn verbose_message_includes_module_path() {
       ",
     )
     .args(["--verbose", "foo::bar"])
-    .stderr("===> Running recipe `foo::bar`...\necho BAR\n")
+    .stderr("===> running recipe `foo::bar`...\necho BAR\n")
     .stdout("BAR\n")
     .success();
 }
```
