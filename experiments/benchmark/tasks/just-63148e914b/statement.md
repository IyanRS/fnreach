# Make `which()` require `set lists`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/comparison.rs b/tests/comparison.rs
index 1bbab720..2dcd3754 100644
--- a/tests/comparison.rs
+++ b/tests/comparison.rs
@@ -180,6 +180,33 @@ fn non_comparison_condition_requires_lists_setting() {
     .failure();
 }
 
+#[test]
+fn non_comparison_condition_calling_defined_function_requires_lists_setting() {
+  Test::new()
+    .justfile(
+      r#"
+        foo() := "t"
+
+        x := if foo() { "t" } else { "f" }
+
+        bar:
+          @echo hi
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("bar")
+    .stderr(
+      r#"
+        error: `if` and `assert` conditions other than comparisons require `set lists`
+         ——▶ justfile:3:9
+          │
+        3 │ x := if foo() { "t" } else { "f" }
+          │         ^^^
+      "#,
+    )
+    .failure();
+}
+
 #[test]
 fn comparison_condition_without_lists() {
   Test::new()
diff --git a/tests/which_function.rs b/tests/which_function.rs
index 82c79577..b967cf1c 100644
--- a/tests/which_function.rs
+++ b/tests/which_function.rs
@@ -10,7 +10,12 @@ fn finds_executable() {
   let path = PathBuf::from(tmp.path());
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('hello.exe')")
+    .justfile(
+      "
+        set lists
+        p := which('hello.exe')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("hello.exe", HELLO_SCRIPT)
     .make_executable("hello.exe")
@@ -21,17 +26,23 @@ fn finds_executable() {
 }
 
 #[test]
-fn prints_empty_string_for_missing_executable() {
+fn returns_empty_list_for_missing_executable() {
   let tmp = tempdir();
   let path = PathBuf::from(tmp.path());
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('goodbye.exe')")
+    .justfile(
+      "
+        set lists
+        p := show(which('goodbye.exe'))
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("hello.exe", HELLO_SCRIPT)
     .make_executable("hello.exe")
     .env("PATH", path.to_str().unwrap())
     .env("JUST_UNSTABLE", "1")
+    .stdout("[]")
     .success();
 }
 
@@ -41,7 +52,12 @@ fn skips_non_executable_files() {
   let path = PathBuf::from(tmp.path());
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('hi')")
+    .justfile(
+      "
+        set lists
+        p := which('hi')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("hello.exe", HELLO_SCRIPT)
     .make_executable("hello.exe")
@@ -62,7 +78,12 @@ fn supports_multiple_paths() {
   .unwrap();
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('hello1.exe') + '+' + which('hello2.exe')")
+    .justfile(
+      "
+        set lists
+        p := which('hello1.exe') + '+' + which('hello2.exe')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("subdir1/hello1.exe", HELLO_SCRIPT)
     .make_executable("subdir1/hello1.exe")
@@ -107,7 +128,12 @@ fn supports_shadowed_executables() {
     };
 
     Test::with_tempdir(tmp)
-      .justfile("p := which('shadowed.exe')")
+      .justfile(
+        "
+          set lists
+          p := which('shadowed.exe')
+        ",
+      )
       .args(["--evaluate", "p"])
       .write("dir1/shadowed.exe", HELLO_SCRIPT)
       .make_executable("dir1/shadowed.exe")
@@ -139,7 +165,12 @@ fn ignores_nonexecutable_candidates() {
   };
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('foo.exe')")
+    .justfile(
+      "
+        set lists
+        p := which('foo.exe')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("subdir/foo.exe", HELLO_SCRIPT)
     .make_executable("subdir/foo.exe")
@@ -157,7 +188,13 @@ fn handles_absolute_path() {
   let abspath = path.join("subdir").join("foo.exe");
 
   Test::with_tempdir(tmp)
-    .justfile(format!("p := which('{}')", abspath.display()))
+    .justfile(format!(
+      "
+        set lists
+        p := which('{}')
+      ",
+      abspath.display()
+    ))
     .write("subdir/foo.exe", HELLO_SCRIPT)
     .make_executable("subdir/foo.exe")
     .write("pathdir/foo.exe", HELLO_SCRIPT)
@@ -182,7 +219,12 @@ fn handles_dotslash() {
   };
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('./foo.exe')")
+    .justfile(
+      "
+        set lists
+        p := which('./foo.exe')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("foo.exe", HELLO_SCRIPT)
     .make_executable("foo.exe")
@@ -207,7 +249,12 @@ fn handles_dir_slash() {
   };
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('subdir/foo.exe')")
+    .justfile(
+      "
+        set lists
+        p := which('subdir/foo.exe')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("subdir/foo.exe", HELLO_SCRIPT)
     .make_executable("subdir/foo.exe")
@@ -220,7 +267,7 @@ fn handles_dir_slash() {
 }
 
 #[test]
-fn is_unstable() {
+fn requires_lists_setting() {
   let tmp = tempdir();
   let path = PathBuf::from(tmp.path());
 
@@ -230,7 +277,16 @@ fn is_unstable() {
     .write("hello.exe", HELLO_SCRIPT)
     .make_executable("hello.exe")
     .env("PATH", path.to_str().unwrap())
-    .stderr_regex(r".*the `which\(\)` function is currently unstable,.*")
+    .env("JUST_UNSTABLE", "1")
+    .stderr(
+      "
+        error: the `which()` function requires `set lists`
+         ——▶ justfile:1:6
+          │
+        1 │ p := which('hello.exe')
+          │      ^^^^^
+      ",
+    )
     .failure();
 }
 
@@ -261,7 +317,12 @@ fn finds_executable_via_pathext() {
   let path = PathBuf::from(tmp.path());
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('foo')")
+    .justfile(
+      "
+        set lists
+        p := which('foo')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("foo.exe", HELLO_SCRIPT)
     .make_executable("foo.exe")
@@ -282,7 +343,12 @@ fn pathext_not_applied_when_candidate_has_extension() {
   let path = PathBuf::from(tmp.path());
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('foo.bat')")
+    .justfile(
+      "
+        set lists
+        p := which('foo.bat')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("foo.bat.exe", HELLO_SCRIPT)
     .make_executable("foo.bat.exe")
@@ -302,7 +368,12 @@ fn pathext_custom_extension() {
   let path = PathBuf::from(tmp.path());
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('foo')")
+    .justfile(
+      "
+        set lists
+        p := which('foo')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("foo.bar", HELLO_SCRIPT)
     .env("PATH", path.to_str().unwrap())
@@ -322,7 +393,12 @@ fn pathext_entry_missing_dot_is_error() {
   let path = PathBuf::from(tmp.path());
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('foo')")
+    .justfile(
+      "
+        set lists
+        p := which('foo')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("foo.exe", HELLO_SCRIPT)
     .make_executable("foo.exe")
@@ -343,7 +419,12 @@ fn pathext_ignored_on_non_windows() {
   let path = PathBuf::from(tmp.path());
 
   Test::with_tempdir(tmp)
-    .justfile("p := which('foo')")
+    .justfile(
+      "
+        set lists
+        p := which('foo')
+      ",
+    )
     .args(["--evaluate", "p"])
     .write("foo.exe", HELLO_SCRIPT)
     .make_executable("foo.exe")
```
