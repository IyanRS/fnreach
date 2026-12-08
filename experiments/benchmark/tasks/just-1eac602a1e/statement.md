# Remove temptree dependency

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/choose.rs b/tests/choose.rs
index f5d0e7a7..494d350e 100644
--- a/tests/choose.rs
+++ b/tests/choose.rs
@@ -183,10 +183,13 @@ fn status_error() {
   if cfg!(windows) {
     return;
   }
-  let tmp = temptree! {
-    justfile: "foo:\n echo foo\nbar:\n echo bar\n",
-    "exit-2": "#!/usr/bin/env bash\nexit 2\n",
-  };
+  let tmp = tempdir();
+  fs::write(
+    tmp.path().join("justfile"),
+    "foo:\n echo foo\nbar:\n echo bar\n",
+  )
+  .unwrap();
+  fs::write(tmp.path().join("exit-2"), "#!/usr/bin/env bash\nexit 2\n").unwrap();
 
   let output = Command::new("chmod")
     .arg("+x")
@@ -225,10 +228,17 @@ fn cancelled_by_user() {
     return;
   }
 
-  let tmp = temptree! {
-    justfile: "foo:\n echo foo\nbar:\n echo bar\n",
-    chooser: "#!/usr/bin/env bash\nexit 130\n",
-  };
+  let tmp = tempdir();
+  fs::write(
+    tmp.path().join("justfile"),
+    "foo:\n echo foo\nbar:\n echo bar\n",
+  )
+  .unwrap();
+  fs::write(
+    tmp.path().join("chooser"),
+    "#!/usr/bin/env bash\nexit 130\n",
+  )
+  .unwrap();
 
   let output = Command::new("chmod")
     .arg("+x")
@@ -296,9 +306,8 @@ fn filter_by_group() {
 
 #[test]
 fn default() {
-  let tmp = temptree! {
-    justfile: "foo:\n echo foo\n",
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), "foo:\n echo foo\n").unwrap();
 
   let cat = which("cat").unwrap();
   let fzf = tmp.path().join(format!("fzf{EXE_SUFFIX}"));
diff --git a/tests/dotenv.rs b/tests/dotenv.rs
index 2835f5bc..835139df 100644
--- a/tests/dotenv.rs
+++ b/tests/dotenv.rs
@@ -107,11 +107,7 @@ fn path_resolves() {
           @echo $JUST_TEST_VARIABLE
       ",
     )
-    .tree(tree! {
-      subdir: {
-        ".env": "JUST_TEST_VARIABLE=bar"
-      }
-    })
+    .write("subdir/.env", "JUST_TEST_VARIABLE=bar")
     .args(["--dotenv-path", "subdir/.env"])
     .stdout("bar\n")
     .success();
@@ -126,9 +122,7 @@ fn filename_resolves() {
           @echo $JUST_TEST_VARIABLE
       ",
     )
-    .tree(tree! {
-      ".env.special": "JUST_TEST_VARIABLE=bar"
-    })
+    .write(".env.special", "JUST_TEST_VARIABLE=bar")
     .args(["--dotenv-filename", ".env.special"])
     .stdout("bar\n")
     .success();
@@ -145,9 +139,7 @@ fn filename_flag_overwrites_no_load() {
           @echo $JUST_TEST_VARIABLE
       ",
     )
-    .tree(tree! {
-      ".env.special": "JUST_TEST_VARIABLE=bar"
-    })
+    .write(".env.special", "JUST_TEST_VARIABLE=bar")
     .args(["--dotenv-filename", ".env.special"])
     .stdout("bar\n")
     .success();
@@ -164,11 +156,7 @@ fn path_flag_overwrites_no_load() {
           @echo $JUST_TEST_VARIABLE
       ",
     )
-    .tree(tree! {
-      subdir: {
-        ".env": "JUST_TEST_VARIABLE=bar"
-      }
-    })
+    .write("subdir/.env", "JUST_TEST_VARIABLE=bar")
     .args(["--dotenv-path", "subdir/.env"])
     .stdout("bar\n")
     .success();
@@ -185,9 +173,7 @@ fn can_set_dotenv_filename_from_justfile() {
           @echo $JUST_TEST_VARIABLE
       ",
     )
-    .tree(tree! {
-      ".env.special": "JUST_TEST_VARIABLE=bar"
-    })
+    .write(".env.special", "JUST_TEST_VARIABLE=bar")
     .stdout("bar\n")
     .success();
 }
@@ -203,11 +189,7 @@ fn can_set_dotenv_path_from_justfile() {
           @echo $JUST_TEST_VARIABLE
       ",
     )
-    .tree(tree! {
-      subdir: {
-        ".env": "JUST_TEST_VARIABLE=bar"
-      }
-    })
+    .write("subdir/.env", "JUST_TEST_VARIABLE=bar")
     .stdout("bar\n")
     .success();
 }
@@ -223,10 +205,8 @@ fn program_argument_has_priority_for_dotenv_filename() {
           @echo $JUST_TEST_VARIABLE
       ",
     )
-    .tree(tree! {
-      ".env.special": "JUST_TEST_VARIABLE=bar",
-      ".env.superspecial": "JUST_TEST_VARIABLE=baz"
-    })
+    .write(".env.special", "JUST_TEST_VARIABLE=bar")
+    .write(".env.superspecial", "JUST_TEST_VARIABLE=baz")
     .args(["--dotenv-filename", ".env.superspecial"])
     .stdout("baz\n")
     .success();
@@ -243,12 +223,8 @@ fn program_argument_has_priority_for_dotenv_path() {
           @echo $JUST_TEST_VARIABLE
       ",
     )
-    .tree(tree! {
-      subdir: {
-        ".env": "JUST_TEST_VARIABLE=bar",
-        ".env.special": "JUST_TEST_VARIABLE=baz"
-      }
-    })
+    .write("subdir/.env", "JUST_TEST_VARIABLE=bar")
+    .write("subdir/.env.special", "JUST_TEST_VARIABLE=baz")
     .args(["--dotenv-path", "subdir/.env.special"])
     .stdout("baz\n")
     .success();
@@ -266,7 +242,7 @@ fn dotenv_path_is_relative_to_working_directory() {
       ",
     )
     .write(".env", "DOTENV_KEY=dotenv-value")
-    .tree(tree! { subdir: { } })
+    .create_dir("subdir")
     .current_dir("subdir")
     .stdout("dotenv-value\n")
     .success();
diff --git a/tests/edit.rs b/tests/edit.rs
index f502b99a..7eabdb90 100644
--- a/tests/edit.rs
+++ b/tests/edit.rs
@@ -5,9 +5,8 @@ const JUSTFILE: &str = "Yooooooo, hopefully this never becomes valid syntax.";
 /// Test that --edit doesn't require a valid justfile
 #[test]
 fn invalid_justfile() {
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
 
   let output = Command::new(JUST).current_dir(tmp.path()).output().unwrap();
 
@@ -25,9 +24,8 @@ fn invalid_justfile() {
 
 #[test]
 fn invoke_error() {
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
 
   let output = Command::new(JUST).current_dir(tmp.path()).output().unwrap();
 
@@ -55,10 +53,9 @@ fn status_error() {
   if cfg!(windows) {
     return;
   }
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-    "exit-2": "#!/usr/bin/env bash\nexit 2\n",
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
+  fs::write(tmp.path().join("exit-2"), "#!/usr/bin/env bash\nexit 2\n").unwrap();
 
   let output = Command::new("chmod")
     .arg("+x")
@@ -93,9 +90,8 @@ fn status_error() {
 /// Test that editor is $VISUAL, $EDITOR, or "vim" in that order
 #[test]
 fn editor_precedence() {
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path())
@@ -147,11 +143,10 @@ fn editor_precedence() {
 #[cfg(unix)]
 #[test]
 fn editor_working_directory() {
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-    child: {},
-    editor: "#!/usr/bin/env sh\ncat $1\npwd",
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
+  fs::create_dir(tmp.path().join("child")).unwrap();
+  fs::write(tmp.path().join("editor"), "#!/usr/bin/env sh\ncat $1\npwd").unwrap();
 
   let editor = tmp.path().join("editor");
 
diff --git a/tests/fallback.rs b/tests/fallback.rs
index d0ede172..b36bc02e 100644
--- a/tests/fallback.rs
+++ b/tests/fallback.rs
@@ -65,16 +65,15 @@ fn fallback_from_subdir_verbose_message() {
 #[test]
 fn runs_recipe_in_parent_if_not_found_in_current() {
   Test::new()
-    .tree(tree! {
-      bar: {
-        justfile: "
-          set fallback := true
+    .write(
+      "bar/justfile",
+      "
+        set fallback := true
 
-          baz:
-            echo subdir
-        "
-      }
-    })
+        baz:
+          echo subdir
+      ",
+    )
     .justfile(
       "
         foo:
@@ -95,16 +94,15 @@ fn runs_recipe_in_parent_if_not_found_in_current() {
 #[test]
 fn setting_accepts_value() {
   Test::new()
-    .tree(tree! {
-      bar: {
-        justfile: "
-          set fallback := true
+    .write(
+      "bar/justfile",
+      "
+        set fallback := true
 
-          baz:
-            echo subdir
-        "
-      }
-    })
+        baz:
+          echo subdir
+      ",
+    )
     .justfile(
       "
         foo:
@@ -125,16 +123,15 @@ fn setting_accepts_value() {
 #[test]
 fn print_error_from_parent_if_recipe_not_found_in_current() {
   Test::new()
-    .tree(tree! {
-      bar: {
-        justfile: "
-          set fallback := true
+    .write(
+      "bar/justfile",
+      "
+        set fallback := true
 
-          baz:
-            echo subdir
-        "
-      }
-    })
+        baz:
+          echo subdir
+      ",
+    )
     .justfile("foo:\n echo {{bar}}")
     .args(["foo"])
     .current_dir("bar")
@@ -153,14 +150,13 @@ fn print_error_from_parent_if_recipe_not_found_in_current() {
 #[test]
 fn requires_setting() {
   Test::new()
-    .tree(tree! {
-      bar: {
-        justfile: "
-          baz:
-            echo subdir
-        "
-      }
-    })
+    .write(
+      "bar/justfile",
+      "
+        baz:
+          echo subdir
+      ",
+    )
     .justfile(
       "
         foo:
@@ -176,16 +172,15 @@ fn requires_setting() {
 #[test]
 fn works_with_provided_search_directory() {
   Test::new()
-    .tree(tree! {
-      bar: {
-        justfile: "
-          set fallback := true
+    .write(
+      "bar/justfile",
+      "
+        set fallback := true
 
-          baz:
-            echo subdir
-        "
-      }
-    })
+        baz:
+          echo subdir
+      ",
+    )
     .justfile(
       "
         foo:
@@ -206,14 +201,13 @@ fn works_with_provided_search_directory() {
 #[test]
 fn doesnt_work_with_justfile() {
   Test::new()
-    .tree(tree! {
-      bar: {
-        justfile: "
-          baz:
-            echo subdir
-        "
-      }
-    })
+    .write(
+      "bar/justfile",
+      "
+        baz:
+          echo subdir
+      ",
+    )
     .justfile(
       "
         foo:
@@ -229,14 +223,13 @@ fn doesnt_work_with_justfile() {
 #[test]
 fn doesnt_work_with_justfile_and_working_directory() {
   Test::new()
-    .tree(tree! {
-      bar: {
-        justfile: "
-          baz:
-            echo subdir
-        "
-      }
-    })
+    .write(
+      "bar/justfile",
+      "
+        baz:
+          echo subdir
+      ",
+    )
     .justfile(
       "
         foo:
@@ -252,16 +245,15 @@ fn doesnt_work_with_justfile_and_working_directory() {
 #[test]
 fn prints_correct_error_message_when_recipe_not_found() {
   Test::new()
-    .tree(tree! {
-      bar: {
-        justfile: "
-          set fallback := true
+    .write(
+      "bar/justfile",
+      "
+        set fallback := true
 
-          bar:
-            echo subdir
-        "
-      }
-    })
+        bar:
+          echo subdir
+      ",
+    )
     .justfile(
       "
         bar:
@@ -281,24 +273,24 @@ fn prints_correct_error_message_when_recipe_not_found() {
 #[test]
 fn multiple_levels_of_fallback_work() {
   Test::new()
-    .tree(tree! {
-      a: {
-        b: {
-          justfile: "
-            set fallback := true
+    .write(
+      "a/b/justfile",
+      "
+        set fallback := true
 
-            foo:
-              echo subdir
-          "
-        },
-        justfile: "
-          set fallback := true
+        foo:
+          echo subdir
+      ",
+    )
+    .write(
+      "a/justfile",
+      "
+        set fallback := true
 
-          bar:
-            echo subdir
-        "
-      }
-    })
+        bar:
+          echo subdir
+      ",
+    )
     .justfile(
       "
         baz:
@@ -319,22 +311,22 @@ fn multiple_levels_of_fallback_work() {
 #[test]
 fn stop_fallback_when_fallback_is_false() {
   Test::new()
-    .tree(tree! {
-      a: {
-        b: {
-          justfile: "
-            set fallback := true
+    .write(
+      "a/b/justfile",
+      "
+        set fallback := true
 
-            foo:
-              echo subdir
-          "
-        },
-        justfile: "
-          bar:
-            echo subdir
-        "
-      }
-    })
+        foo:
+          echo subdir
+      ",
+    )
+    .write(
+      "a/justfile",
+      "
+        bar:
+          echo subdir
+      ",
+    )
     .justfile(
       "
         baz:
diff --git a/tests/format.rs b/tests/format.rs
index f8170b06..c6d9549c 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -129,11 +129,8 @@ fn write_error() {
     return;
   }
 
-  let tempdir = temptree! {
-    justfile: "x    :=    'hello'   ",
-  };
-
-  let test = Test::with_tempdir(tempdir)
+  let test = Test::new()
+    .write("justfile", "x    :=    'hello'   ")
     .arg("--fmt")
     .stderr_regex(if cfg!(windows) {
       r"error: failed to write justfile to `.*`: Access is denied. \(os error 5\)\n"
diff --git a/tests/functions.rs b/tests/functions.rs
index 549ceb4b..b245adae 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -847,9 +847,7 @@ fn join_argument_count_error() {
 #[test]
 fn test_path_exists_filepath_exist() {
   Test::new()
-    .tree(tree! {
-      testfile: ""
-    })
+    .write("testfile", "")
     .justfile("x := path_exists('testfile')")
     .args(["--evaluate", "x"])
     .stdout("true")
@@ -933,11 +931,8 @@ fn test_absolute_path_resolves_parent() {
 #[test]
 fn path_exists_subdir() {
   Test::new()
-    .tree(tree! {
-      foo: "",
-      bar: {
-      }
-    })
+    .write("foo", "")
+    .create_dir("bar")
     .justfile("x := path_exists('foo')")
     .current_dir("bar")
     .args(["--evaluate", "x"])
@@ -1027,11 +1022,7 @@ fn sha256() {
 fn sha256_file() {
   Test::new()
     .justfile("x := sha256_file('sub/shafile')")
-    .tree(tree! {
-      sub: {
-        shafile: "just is great\n",
-      }
-    })
+    .write("sub/shafile", "just is great\n")
     .current_dir("sub")
     .args(["--evaluate", "x"])
     .stdout("177b3d79aaafb53a7a4d7aaba99a82f27c73370e8cb0295571aade1e4fea1cd2")
@@ -1111,11 +1102,7 @@ fn blake3() {
 fn blake3_file() {
   Test::new()
     .justfile("x := blake3_file('sub/blakefile')")
-    .tree(tree! {
-      sub: {
-        blakefile: "just is great\n",
-      }
-    })
+    .write("sub/blakefile", "just is great\n")
     .current_dir("sub")
     .args(["--evaluate", "x"])
     .stdout("8379241877190ca4b94076a8c8f89fe5747f95c62f3e4bf41f7408a0088ae16d")
diff --git a/tests/imports.rs b/tests/imports.rs
index f237d79e..949ac471 100644
--- a/tests/imports.rs
+++ b/tests/imports.rs
@@ -3,12 +3,13 @@ use super::*;
 #[test]
 fn import_succeeds() {
   Test::new()
-    .tree(tree! {
-      "import.justfile": "
+    .write(
+      "import.justfile",
+      "
         b:
           @echo B
       ",
-    })
+    )
     .justfile(
       "
         import './import.justfile'
@@ -81,9 +82,7 @@ fn missing_optional_imports_are_ignored() {
 #[test]
 fn trailing_spaces_after_import_are_ignored() {
   Test::new()
-    .tree(tree! {
-      "import.justfile": "",
-    })
+    .write("import.justfile", "")
     .justfile(
       "
         import './import.justfile'\x20
@@ -98,12 +97,13 @@ fn trailing_spaces_after_import_are_ignored() {
 #[test]
 fn import_after_recipe() {
   Test::new()
-    .tree(tree! {
-      "import.justfile": "
+    .write(
+      "import.justfile",
+      "
         a:
           @echo A
       ",
-    })
+    )
     .justfile(
       "
         b: a
@@ -118,10 +118,8 @@ fn import_after_recipe() {
 fn circular_import() {
   Test::new()
     .justfile("import 'a'")
-    .tree(tree! {
-      a: "import 'b'",
-      b: "import 'a'",
-    })
+    .write("a", "import 'b'")
+    .write("b", "import 'a'")
     .stderr_regex(path_for_regex(
       "error: import `.*/a` in `.*/b` is circular\n",
     ))
@@ -131,9 +129,7 @@ fn circular_import() {
 #[test]
 fn import_recipes_are_not_default() {
   Test::new()
-    .tree(tree! {
-      "import.justfile": "bar:",
-    })
+    .write("import.justfile", "bar:")
     .justfile("import './import.justfile'")
     .stderr("error: justfile contains no default recipe\n")
     .failure();
@@ -179,12 +175,13 @@ fn include_error() {
 #[test]
 fn recipes_in_import_are_overridden_by_recipes_in_parent() {
   Test::new()
-    .tree(tree! {
-      "import.justfile": "
+    .write(
+      "import.justfile",
+      "
         a:
           @echo IMPORT
       ",
-    })
+    )
     .justfile(
       "
         a:
@@ -203,11 +200,12 @@ fn recipes_in_import_are_overridden_by_recipes_in_parent() {
 #[test]
 fn variables_in_import_are_overridden_by_variables_in_parent() {
   Test::new()
-    .tree(tree! {
-      "import.justfile": "
-    f := 'foo'
-    ",
-    })
+    .write(
+      "import.justfile",
+      "
+        f := 'foo'
+      ",
+    )
     .justfile(
       "
         f := 'bar'
@@ -415,11 +413,9 @@ fn reused_import_are_allowed() {
         bar:
       ",
     )
-    .tree(tree! {
-      a: "import 'c'",
-      b: "import 'c'",
-      c: "",
-    })
+    .write("a", "import 'c'")
+    .write("b", "import 'c'")
+    .write("c", "")
     .success();
 }
 
diff --git a/tests/init.rs b/tests/init.rs
index 7a4cbe23..37ddd75c 100644
--- a/tests/init.rs
+++ b/tests/init.rs
@@ -51,11 +51,7 @@ fn write_error() {
 
 #[test]
 fn invocation_directory() {
-  let tmp = temptree! {
-    ".git": {},
-  };
-
-  let test = Test::with_tempdir(tmp);
+  let test = Test::new().create_dir(".git");
 
   let justfile_path = test.justfile_path();
 
@@ -69,10 +65,9 @@ fn invocation_directory() {
 
 #[test]
 fn parent_dir() {
-  let tmp = temptree! {
-    ".git": {},
-    sub: {},
-  };
+  let tmp = tempdir();
+  fs::create_dir(tmp.path().join(".git")).unwrap();
+  fs::create_dir(tmp.path().join("sub")).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path().join("sub"))
@@ -90,9 +85,8 @@ fn parent_dir() {
 
 #[test]
 fn alternate_marker() {
-  let tmp = temptree! {
-    "_darcs": {},
-  };
+  let tmp = tempdir();
+  fs::create_dir(tmp.path().join("_darcs")).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path())
@@ -110,11 +104,8 @@ fn alternate_marker() {
 
 #[test]
 fn search_directory() {
-  let tmp = temptree! {
-    sub: {
-      ".git": {},
-    },
-  };
+  let tmp = tempdir();
+  fs::create_dir_all(tmp.path().join("sub/.git")).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path())
@@ -133,11 +124,8 @@ fn search_directory() {
 
 #[test]
 fn justfile() {
-  let tmp = temptree! {
-    sub: {
-      ".git": {},
-    },
-  };
+  let tmp = tempdir();
+  fs::create_dir_all(tmp.path().join("sub/.git")).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path().join("sub"))
@@ -157,11 +145,8 @@ fn justfile() {
 
 #[test]
 fn justfile_and_working_directory() {
-  let tmp = temptree! {
-    sub: {
-      ".git": {},
-    },
-  };
+  let tmp = tempdir();
+  fs::create_dir_all(tmp.path().join("sub/.git")).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path().join("sub"))
diff --git a/tests/lib.rs b/tests/lib.rs
index c64c14d8..e83b0e39 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -24,7 +24,6 @@ use {
     time::{Duration, Instant},
   },
   tempfile::TempDir,
-  temptree::{Tree, temptree, tree},
   which::which,
 };
 
diff --git a/tests/no_cd.rs b/tests/no_cd.rs
index 0a3e29d9..a63ddd9d 100644
--- a/tests/no_cd.rs
+++ b/tests/no_cd.rs
@@ -11,11 +11,7 @@ fn shell() {
       ",
     )
     .current_dir("foo")
-    .tree(tree! {
-      foo: {
-        bar: "hello",
-      }
-    })
+    .write("foo/bar", "hello")
     .stderr("cat bar\n")
     .stdout("hello")
     .success();
@@ -33,11 +29,7 @@ fn shebang() {
       ",
     )
     .current_dir("foo")
-    .tree(tree! {
-      foo: {
-        bar: "hello",
-      }
-    })
+    .write("foo/bar", "hello")
     .stdout("hello")
     .success();
 }
@@ -54,12 +46,8 @@ fn setting_applies_to_recipes() {
       ",
     )
     .current_dir("child")
-    .tree(tree! {
-      bar: "root",
-      child: {
-        bar: "child",
-      }
-    })
+    .write("bar", "root")
+    .write("child/bar", "child")
     .stderr("cat bar\n")
     .stdout("child")
     .success();
diff --git a/tests/search.rs b/tests/search.rs
index 46d480da..35b6e8a3 100644
--- a/tests/search.rs
+++ b/tests/search.rs
@@ -1,160 +1,138 @@
 use super::*;
 
-fn search_test<P: AsRef<Path>>(path: P, args: &[&str]) {
-  let output = Command::new(JUST)
-    .current_dir(path)
-    .args(args)
-    .output()
-    .expect("just invocation failed");
-
-  assert_eq!(output.status.code().unwrap(), 0);
-
-  let stdout = str::from_utf8(&output.stdout).unwrap();
-  assert_eq!(stdout, "ok\n");
-
-  let stderr = str::from_utf8(&output.stderr).unwrap();
-  assert_eq!(stderr, "echo ok\n");
-}
-
 #[test]
 fn test_justfile_search() {
-  let tmp = temptree! {
-    justfile: "default:\n\techo ok",
-    a: {
-      b: {
-        c: {
-          d: {},
-        },
-      },
-    },
-  };
-
-  search_test(tmp.path().join("a/b/c/d"), &[]);
+  Test::new()
+    .justfile("default:\n\techo ok")
+    .create_dir("a/b/c/d")
+    .current_dir("a/b/c/d")
+    .stderr("echo ok\n")
+    .stdout("ok\n")
+    .success();
 }
 
 #[test]
 fn test_capitalized_justfile_search() {
-  let tmp = temptree! {
-    Justfile: "default:\n\techo ok",
-    a: {
-      b: {
-        c: {
-          d: {},
-        },
-      },
-    },
-  };
-
-  search_test(tmp.path().join("a/b/c/d"), &[]);
+  Test::new()
+    .write("Justfile", "default:\n\techo ok")
+    .create_dir("a/b/c/d")
+    .current_dir("a/b/c/d")
+    .stderr("echo ok\n")
+    .stdout("ok\n")
+    .success();
 }
 
 #[test]
 fn test_upwards_path_argument() {
-  let tmp = temptree! {
-    justfile: "default:\n\techo ok",
-    a: {
-      justfile: "default:\n\techo bad",
-    },
-  };
-
-  search_test(tmp.path().join("a"), &["../"]);
-  search_test(tmp.path().join("a"), &["../default"]);
+  #[track_caller]
+  fn case(args: &[&str]) {
+    Test::new()
+      .justfile("default:\n\techo ok")
+      .write("a/justfile", "default:\n\techo bad")
+      .current_dir("a")
+      .args(args)
+      .stderr("echo ok\n")
+      .stdout("ok\n")
+      .success();
+  }
+
+  case(&["../"]);
+  case(&["../default"]);
 }
 
 #[test]
 fn test_downwards_path_argument() {
-  let tmp = temptree! {
-    justfile: "default:\n\techo bad",
-    a: {
-      justfile: "default:\n\techo ok",
-    },
-  };
-
-  let path = tmp.path();
-
-  search_test(path, &["a/"]);
-  search_test(path, &["a/default"]);
-  search_test(path, &["./a/"]);
-  search_test(path, &["./a/default"]);
-  search_test(path, &["./a/"]);
-  search_test(path, &["./a/default"]);
+  #[track_caller]
+  fn case(args: &[&str]) {
+    Test::new()
+      .justfile("default:\n\techo bad")
+      .write("a/justfile", "default:\n\techo ok")
+      .args(args)
+      .stderr("echo ok\n")
+      .stdout("ok\n")
+      .success();
+  }
+
+  case(&["a/"]);
+  case(&["a/default"]);
+  case(&["./a/"]);
+  case(&["./a/default"]);
+  case(&["./a/"]);
+  case(&["./a/default"]);
 }
 
 #[test]
 fn test_upwards_multiple_path_argument() {
-  let tmp = temptree! {
-    justfile: "default:\n\techo ok",
-    a: {
-      b: {
-        justfile: "default:\n\techo bad",
-      },
-    },
-  };
-
-  let path = tmp.path().join("a").join("b");
-  search_test(&path, &["../../"]);
-  search_test(&path, &["../../default"]);
+  #[track_caller]
+  fn case(args: &[&str]) {
+    Test::new()
+      .justfile("default:\n\techo ok")
+      .write("a/b/justfile", "default:\n\techo bad")
+      .current_dir("a/b")
+      .args(args)
+      .stderr("echo ok\n")
+      .stdout("ok\n")
+      .success();
+  }
+
+  case(&["../../"]);
+  case(&["../../default"]);
 }
 
 #[test]
 fn test_downwards_multiple_path_argument() {
-  let tmp = temptree! {
-    justfile: "default:\n\techo bad",
-    a: {
-      b: {
-        justfile: "default:\n\techo ok",
-      },
-    },
-  };
-
-  let path = tmp.path();
-
-  search_test(path, &["a/b/"]);
-  search_test(path, &["a/b/default"]);
-  search_test(path, &["./a/b/"]);
-  search_test(path, &["./a/b/default"]);
-  search_test(path, &["./a/b/"]);
-  search_test(path, &["./a/b/default"]);
+  #[track_caller]
+  fn case(args: &[&str]) {
+    Test::new()
+      .justfile("default:\n\techo bad")
+      .write("a/b/justfile", "default:\n\techo ok")
+      .args(args)
+      .stderr("echo ok\n")
+      .stdout("ok\n")
+      .success();
+  }
+
+  case(&["a/b/"]);
+  case(&["a/b/default"]);
+  case(&["./a/b/"]);
+  case(&["./a/b/default"]);
+  case(&["./a/b/"]);
+  case(&["./a/b/default"]);
 }
 
 #[test]
 fn single_downwards() {
-  let tmp = temptree! {
-    justfile: "default:\n\techo ok",
-    child: {},
-  };
-
-  let path = tmp.path();
-
-  search_test(path, &["child/"]);
+  Test::new()
+    .justfile("default:\n\techo ok")
+    .create_dir("child")
+    .args(["child/"])
+    .stderr("echo ok\n")
+    .stdout("ok\n")
+    .success();
 }
 
 #[test]
 fn single_upwards() {
-  let tmp = temptree! {
-    justfile: "default:\n\techo ok",
-    child: {},
-  };
-
-  let path = tmp.path().join("child");
-
-  search_test(path, &["../"]);
+  Test::new()
+    .justfile("default:\n\techo ok")
+    .create_dir("child")
+    .current_dir("child")
+    .args(["../"])
+    .stderr("echo ok\n")
+    .stdout("ok\n")
+    .success();
 }
 
 #[test]
 fn double_upwards() {
-  let tmp = temptree! {
-    justfile: "default:\n\techo ok",
-    foo: {
-      bar: {
-        justfile: "default:\n\techo foo",
-      },
-    },
-  };
-
-  let path = tmp.path().join("foo/bar");
-
-  search_test(path, &["../default"]);
+  Test::new()
+    .justfile("default:\n\techo ok")
+    .write("foo/bar/justfile", "default:\n\techo foo")
+    .current_dir("foo/bar")
+    .args(["../default"])
+    .stderr("echo ok\n")
+    .stdout("ok\n")
+    .success();
 }
 
 #[test]
@@ -166,14 +144,13 @@ fn find_dot_justfile() {
           echo bad
       ",
     )
-    .tree(tree! {
-      dir: {
-        ".justfile": "
-          foo:
-            echo ok
-        "
-      }
-    })
+    .write(
+      "dir/.justfile",
+      "
+        foo:
+          echo ok
+      ",
+    )
     .current_dir("dir")
     .stderr("echo ok\n")
     .stdout("ok\n")
@@ -188,11 +165,12 @@ fn dot_justfile_conflicts_with_justfile() {
         foo:
     ",
     )
-    .tree(tree! {
-      ".justfile": "
+    .write(
+      ".justfile",
+      "
         foo:
       ",
-    })
+    )
     .stderr_regex("error: multiple candidate justfiles found in `.*`: `.justfile` and `justfile`\n")
     .failure();
 }
@@ -207,25 +185,25 @@ fn not_found() {
 
 #[test]
 fn found_spongebob_case() {
-  let tmp = temptree! {
-    JuStFiLe: "default:\n\techo ok",
-    a: {},
-  };
-
-  search_test(tmp.path().join("a"), &[]);
+  Test::new()
+    .write("JuStFiLe", "default:\n\techo ok")
+    .create_dir("a")
+    .current_dir("a")
+    .stderr("echo ok\n")
+    .stdout("ok\n")
+    .success();
 }
 
 #[test]
 fn search_stops_at_closest_justfile() {
-  let tmp = temptree! {
-    justfile: "default:\n\techo bad",
-    a: {
-      justfile: "default:\n\techo ok",
-      b: {},
-    },
-  };
-
-  search_test(tmp.path().join("a/b"), &[]);
+  Test::new()
+    .justfile("default:\n\techo bad")
+    .write("a/justfile", "default:\n\techo ok")
+    .create_dir("a/b")
+    .current_dir("a/b")
+    .stderr("echo ok\n")
+    .stdout("ok\n")
+    .success();
 }
 
 #[test]
diff --git a/tests/shell.rs b/tests/shell.rs
index bb80070d..d28a4c14 100644
--- a/tests/shell.rs
+++ b/tests/shell.rs
@@ -13,10 +13,9 @@ recipe default=`DEFAULT`:
 #[test]
 #[cfg_attr(windows, ignore)]
 fn flag() {
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-    shell: "#!/usr/bin/env bash\necho \"$@\"",
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
+  fs::write(tmp.path().join("shell"), "#!/usr/bin/env bash\necho \"$@\"").unwrap();
 
   let shell = tmp.path().join("shell");
 
@@ -43,8 +42,10 @@ fn cmd() {
   if cfg!(not(windows)) {
     return;
   }
-  let tmp = temptree! {
-    justfile: r#"
+  let tmp = tempdir();
+  fs::write(
+    tmp.path().join("justfile"),
+    r#"
 
 set shell := ["cmd.exe", "/C"]
 
@@ -54,7 +55,8 @@ recipe:
   REM foo
   Echo "{{x}}"
 "#,
-  };
+  )
+  .unwrap();
 
   let output = Command::new(JUST).current_dir(tmp.path()).output().unwrap();
 
@@ -69,8 +71,10 @@ fn powershell() {
   if cfg!(not(windows)) {
     return;
   }
-  let tmp = temptree! {
-      justfile: r#"
+  let tmp = tempdir();
+  fs::write(
+    tmp.path().join("justfile"),
+    r#"
 
 set shell := ["powershell.exe", "-c"]
 
@@ -79,9 +83,9 @@ x := `Write-Host "Hello, world!"`
 recipe:
   For ($i=0; $i -le 10; $i++) { Write-Host $i }
   Write-Host "{{x}}"
-"#
-  ,
-    };
+"#,
+  )
+  .unwrap();
 
   let output = Command::new(JUST).current_dir(tmp.path()).output().unwrap();
 
diff --git a/tests/tempdir.rs b/tests/tempdir.rs
index 06f42435..5be724f2 100644
--- a/tests/tempdir.rs
+++ b/tests/tempdir.rs
@@ -27,10 +27,7 @@ fn setting() {
       ",
     )
     .shell(false)
-    .tree(tree! {
-      bar: {
-      }
-    })
+    .create_dir("bar")
     .current_dir("bar")
     .stdout(if cfg!(windows) {
       "
@@ -63,10 +60,7 @@ fn argument_overrides_setting() {
       ",
     )
     .shell(false)
-    .tree(tree! {
-      bar: {
-      }
-    })
+    .create_dir("bar")
     .current_dir("bar")
     .stdout(if cfg!(windows) {
       "
diff --git a/tests/test.rs b/tests/test.rs
index 01d35252..793d9667 100644
--- a/tests/test.rs
+++ b/tests/test.rs
@@ -152,12 +152,6 @@ impl Test {
     self
   }
 
-  pub(crate) fn tree(self, mut tree: Tree) -> Self {
-    tree.map(|_name, content| unindent(content));
-    tree.instantiate(self.tempdir.path()).unwrap();
-    self
-  }
-
   pub(crate) fn unindent_stdout(mut self, unindent_stdout: bool) -> Self {
     self.unindent_stdout = unindent_stdout;
     self
diff --git a/tests/working_directory.rs b/tests/working_directory.rs
index ea5d2fc3..b774ab31 100644
--- a/tests/working_directory.rs
+++ b/tests/working_directory.rs
@@ -21,10 +21,9 @@ const WANT: &str = "shebang: OK\nexpression: OK\ndefault: OK\nshell: OK\n";
 /// `--justfile` but not `--working-directory`
 #[test]
 fn justfile_without_working_directory() -> Result<(), Box<dyn Error>> {
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-    data: DATA,
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
+  fs::write(tmp.path().join("data"), DATA).unwrap();
 
   let output = Command::new(JUST)
     .arg("--justfile")
@@ -47,10 +46,9 @@ fn justfile_without_working_directory() -> Result<(), Box<dyn Error>> {
 /// `--justfile` but not `--working-directory`, and justfile path has no parent
 #[test]
 fn justfile_without_working_directory_relative() -> Result<(), Box<dyn Error>> {
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-    data: DATA,
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
+  fs::write(tmp.path().join("data"), DATA).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path())
@@ -74,11 +72,10 @@ fn justfile_without_working_directory_relative() -> Result<(), Box<dyn Error>> {
 /// found
 #[test]
 fn change_working_directory_to_search_justfile_parent() -> Result<(), Box<dyn Error>> {
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-    data: DATA,
-    subdir: {},
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
+  fs::write(tmp.path().join("data"), DATA).unwrap();
+  fs::create_dir(tmp.path().join("subdir")).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path().join("subdir"))
@@ -100,12 +97,10 @@ fn change_working_directory_to_search_justfile_parent() -> Result<(), Box<dyn Er
 /// `--justfile` but not `--working-directory`
 #[test]
 fn justfile_and_working_directory() -> Result<(), Box<dyn Error>> {
-  let tmp = temptree! {
-    justfile: JUSTFILE,
-    sub: {
-      data: DATA,
-    },
-  };
+  let tmp = tempdir();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
+  fs::create_dir(tmp.path().join("sub")).unwrap();
+  fs::write(tmp.path().join("sub/data"), DATA).unwrap();
 
   let output = Command::new(JUST)
     .arg("--justfile")
@@ -130,12 +125,10 @@ fn justfile_and_working_directory() -> Result<(), Box<dyn Error>> {
 /// `--justfile` but not `--working-directory`
 #[test]
 fn search_dir_child() -> Result<(), Box<dyn Error>> {
-  let tmp = temptree! {
-    child: {
-      justfile: JUSTFILE,
-      data: DATA,
-    },
-  };
+  let tmp = tempdir();
+  fs::create_dir(tmp.path().join("child")).unwrap();
+  fs::write(tmp.path().join("child/justfile"), JUSTFILE).unwrap();
+  fs::write(tmp.path().join("child/data"), DATA).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path())
@@ -158,12 +151,10 @@ fn search_dir_child() -> Result<(), Box<dyn Error>> {
 /// `--justfile` but not `--working-directory`
 #[test]
 fn search_dir_parent() -> Result<(), Box<dyn Error>> {
-  let tmp = temptree! {
-    child: {
-    },
-    justfile: JUSTFILE,
-    data: DATA,
-  };
+  let tmp = tempdir();
+  fs::create_dir(tmp.path().join("child")).unwrap();
+  fs::write(tmp.path().join("justfile"), JUSTFILE).unwrap();
+  fs::write(tmp.path().join("data"), DATA).unwrap();
 
   let output = Command::new(JUST)
     .current_dir(tmp.path().join("child"))
@@ -198,10 +189,8 @@ fn setting() {
       "#,
     )
     .current_dir("foo")
-    .tree(tree! {
-      foo: {},
-      bar: {}
-    })
+    .create_dir("foo")
+    .create_dir("bar")
     .args(["print1", "print2"])
     .stderr(
       r#"echo "$(basename "$PWD")"
@@ -225,11 +214,7 @@ fn no_cd_overrides_setting() {
       ",
     )
     .current_dir("foo")
-    .tree(tree! {
-      foo: {
-        bar: "hello",
-      }
-    })
+    .write("foo/bar", "hello")
     .stderr("cat bar\n")
     .stdout("hello")
     .success();
```
