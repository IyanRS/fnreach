# Add `indentation` setting

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/ceiling.rs b/tests/ceiling.rs
index 5e6999b1..aec731ed 100644
--- a/tests/ceiling.rs
+++ b/tests/ceiling.rs
@@ -76,9 +76,9 @@ fn justfile_init_search_stops_at_ceiling_dir() {
     .current_dir("foo/bar")
     .args(["--init", "--ceiling", ceiling.to_str().unwrap()])
     .stderr_regex(if cfg!(windows) {
-      r"Wrote justfile to `.*\\foo\\bar\\justfile`\n"
+      r"wrote justfile to `.*\\foo\\bar\\justfile`\n"
     } else {
-      "Wrote justfile to `.*/foo/bar/justfile`\n"
+      "wrote justfile to `.*/foo/bar/justfile`\n"
     })
     .success();
 
diff --git a/tests/format.rs b/tests/format.rs
index 7e0f1f86..412f20aa 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1577,6 +1577,159 @@ fn indentation_env() {
     .success();
 }
 
+#[test]
+fn indentation_setting_dump() {
+  Test::new()
+    .arg("--dump")
+    .justfile(
+      "
+        set indentation := ' '
+
+        foo:
+            echo bar
+      ",
+    )
+    .stdout(
+      "
+        set indentation := ' '
+
+        foo:
+         echo bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn indentation_setting_format() {
+  let output = Test::new()
+    .arg("--fmt")
+    .justfile(
+      "
+        set indentation := ' '
+
+        foo:
+            echo bar
+      ",
+    )
+    .stderr_regex("wrote justfile to `.*justfile`\n")
+    .success();
+
+  assert_eq!(
+    fs::read_to_string(output.tempdir.path().join("justfile")).unwrap(),
+    "set indentation := ' '
+
+foo:
+ echo bar
+",
+  );
+}
+
+#[test]
+fn indentation_flag_overrides_setting_dump() {
+  Test::new()
+    .args(["--dump", "--indentation", "      "])
+    .justfile(
+      "
+        set indentation := ' '
+
+        foo:
+          echo bar
+      ",
+    )
+    .stdout(
+      "
+        set indentation := ' '
+
+        foo:
+              echo bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn indentation_flag_overrides_setting_format() {
+  let output = Test::new()
+    .args(["--fmt", "--indentation", "      "])
+    .justfile(
+      "
+        set indentation := ' '
+
+        foo:
+          echo bar
+      ",
+    )
+    .stderr_regex("wrote justfile to `.*justfile`\n")
+    .success();
+
+  assert_eq!(
+    fs::read_to_string(output.tempdir.path().join("justfile")).unwrap(),
+    "set indentation := ' '
+
+foo:
+      echo bar
+",
+  );
+}
+
+#[test]
+fn indentation_setting_must_be_string_literal() {
+  Test::new()
+    .justfile("set indentation := ('  ' + '  ')")
+    .stderr(
+      "
+        error: `indentation` setting must be a plain string literal
+         ——▶ justfile:1:5
+          │
+        1 │ set indentation := ('  ' + '  ')
+          │     ^^^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn indentation_setting_invalid_values() {
+  #[track_caller]
+  fn case(justfile: &str, stderr: &str) {
+    Test::new().justfile(justfile).stderr(stderr).failure();
+  }
+
+  case(
+    "set indentation := ''",
+    "
+      error: indentation must not be empty
+       ——▶ justfile:1:20
+        │
+      1 │ set indentation := ''
+        │                    ^^
+    ",
+  );
+
+  case(
+    "set indentation := 'x'",
+    "
+      error: indentation must be spaces or tabs
+       ——▶ justfile:1:20
+        │
+      1 │ set indentation := 'x'
+        │                    ^^^
+    ",
+  );
+
+  case(
+    "set indentation := \" \\t\"",
+    "
+      error: indentation may not be mixed
+       ——▶ justfile:1:20
+        │
+      1 │ set indentation := \" \\t\"
+        │                    ^^^^^
+    ",
+  );
+}
+
 #[test]
 fn multi_line_comments_before_recipes_are_not_broken_up() {
   assert_dump(
diff --git a/tests/init.rs b/tests/init.rs
index d2e8f4ad..b6b39a21 100644
--- a/tests/init.rs
+++ b/tests/init.rs
@@ -22,7 +22,7 @@ fn current_dir() {
 fn exists() {
   Test::new()
     .arg("--init")
-    .stderr_regex("Wrote justfile to `.*`\n")
+    .stderr_regex("wrote justfile to `.*`\n")
     .success()
     .test()
     .arg("--init")
@@ -55,7 +55,7 @@ fn invocation_directory() {
   let justfile_path = test.justfile_path();
 
   let _tmp = test
-    .stderr_regex("Wrote justfile to `.*`\n")
+    .stderr_regex("wrote justfile to `.*`\n")
     .arg("--init")
     .success();
 
@@ -170,7 +170,7 @@ fn justfile_name_from_invocation_directory() {
   Test::new()
     .create_dir(".git")
     .args(["--init", "--justfile-name", "foo"])
-    .stderr_regex("Wrote justfile to `.*`\n")
+    .stderr_regex("wrote justfile to `.*`\n")
     .expect_file("foo", INIT_JUSTFILE)
     .success();
 }
@@ -180,7 +180,7 @@ fn justfile_name_from_search_directory() {
   Test::new()
     .create_dir("sub/.git")
     .args(["--init", "--justfile-name", "foo", "sub/"])
-    .stderr_regex("Wrote justfile to `.*`\n")
+    .stderr_regex("wrote justfile to `.*`\n")
     .expect_file("sub/foo", INIT_JUSTFILE)
     .success();
 }
@@ -189,7 +189,7 @@ fn justfile_name_from_search_directory() {
 fn fmt_compatibility() {
   Test::new()
     .arg("--init")
-    .stderr_regex("Wrote justfile to `.*`\n")
+    .stderr_regex("wrote justfile to `.*`\n")
     .success()
     .test()
     .arg("--unstable")
diff --git a/tests/json.rs b/tests/json.rs
index b9c43d5c..106366aa 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -107,6 +107,7 @@ struct Settings<'a> {
   fallback: bool,
   guards: bool,
   ignore_comments: bool,
+  indentation: Option<&'a str>,
   lazy: bool,
   lists: bool,
   no_cd: bool,
@@ -702,6 +703,7 @@ fn settings() {
       set export
       set fallback
       set ignore-comments
+      set indentation := \"  \"
       set positional-arguments
       set quiet
       set shell := ['a', 'b', 'c']
@@ -731,6 +733,7 @@ fn settings() {
         export: true,
         fallback: true,
         ignore_comments: true,
+        indentation: Some("  "),
         positional_arguments: true,
         quiet: true,
         shell: Some(Interpreter {
diff --git a/tests/unstable.rs b/tests/unstable.rs
index e3995382..f40292b9 100644
--- a/tests/unstable.rs
+++ b/tests/unstable.rs
@@ -7,7 +7,7 @@ fn set_unstable_true_with_env_var() {
       .justfile("# hello")
       .args(["--fmt"])
       .env("JUST_UNSTABLE", val)
-      .stderr_regex("Wrote justfile to `.*`\n")
+      .stderr_regex("wrote justfile to `.*`\n")
       .success();
   }
 }
@@ -38,7 +38,7 @@ fn set_unstable_with_setting() {
   Test::new()
     .justfile("set unstable")
     .arg("--fmt")
-    .stderr_regex("Wrote justfile to .*")
+    .stderr_regex("wrote justfile to .*")
     .success();
 }
```
