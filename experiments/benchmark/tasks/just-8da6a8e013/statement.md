# Add `set lists`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/json.rs b/tests/json.rs
index 45136667..c15a1cd7 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -96,6 +96,7 @@ struct Settings<'a> {
   guards: bool,
   ignore_comments: bool,
   lazy: bool,
+  lists: bool,
   no_cd: bool,
   no_exit_message: bool,
   positional_arguments: bool,
diff --git a/tests/lib.rs b/tests/lib.rs
index 3355f704..47bf1b5e 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -91,6 +91,7 @@ mod justfile_from_stdin;
 mod lazy;
 mod line_prefixes;
 mod list;
+mod lists;
 mod logical_operators;
 mod man;
 mod markdown;
diff --git a/tests/lists.rs b/tests/lists.rs
new file mode 100644
index 00000000..70b5cb53
--- /dev/null
+++ b/tests/lists.rs
@@ -0,0 +1,110 @@
+use super::*;
+
+#[test]
+fn lists_setting_is_unstable() {
+  Test::new()
+    .justfile("set lists")
+    .stderr_regex("error: the `lists` setting is currently unstable.*")
+    .failure();
+}
+
+#[test]
+fn quote_quotes_each_element_of_variadic_arguments() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo *args:
+          @printf '%s\\n' {{ quote(args) }}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "bar", "baz bob"])
+    .stdout("bar\nbaz bob\n")
+    .success();
+}
+
+#[test]
+fn quote_of_empty_list_is_empty() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo *args:
+          @printf '%s\\n' bar {{ quote(args) }} baz
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("bar\nbaz\n")
+    .success();
+}
+
+#[test]
+fn quote_of_empty_variadic_is_empty_string_without_lists_setting() {
+  Test::new()
+    .justfile(
+      "
+        foo *args:
+          @printf '%s\\n' bar {{ quote(args) }} baz
+      ",
+    )
+    .arg("foo")
+    .stdout("bar\n\nbaz\n")
+    .success();
+}
+
+#[test]
+fn quote_quotes_single_element_values_whole() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo bar='baz bob':
+          @printf '%s\\n' {{ quote(bar) }}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("baz bob\n")
+    .success();
+}
+
+#[test]
+fn interpolations_join_lists_with_spaces() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo *args:
+          @echo {{ args }}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "bar", "baz"])
+    .stdout("bar baz\n")
+    .success();
+}
+
+#[test]
+fn dependency_arguments_join_lists_with_spaces() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo *args: (bar args)
+
+        bar first *rest:
+          @echo first={{ first }} rest={{ rest }}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "bar", "baz"])
+    .stdout("first=bar baz rest=\n")
+    .success();
+}
diff --git a/tests/unstable.rs b/tests/unstable.rs
index e85b1ec3..d0c45c3a 100644
--- a/tests/unstable.rs
+++ b/tests/unstable.rs
@@ -42,10 +42,6 @@ fn set_unstable_with_setting() {
     .success();
 }
 
-// This test should be re-enabled if we get a new unstable feature which is
-// encountered in source files. (As opposed to, for example, the unstable
-// `--fmt` subcommand, which is encountered on the command line.)
-#[cfg(any())]
 #[test]
 fn unstable_setting_does_not_affect_submodules() {
   Test::new()
@@ -56,9 +52,8 @@ fn unstable_setting_does_not_affect_submodules() {
         mod foo
       ",
     )
-    .write("foo.just", "mod bar")
-    .write("bar.just", "baz:\n echo hello")
+    .write("foo.just", "set lists\nbar:\n echo hello")
     .args(["foo", "bar"])
-    .stderr_regex("error: modules are currently unstable.*")
+    .stderr_regex("error: the `lists` setting is currently unstable.*")
     .failure();
 }
```
