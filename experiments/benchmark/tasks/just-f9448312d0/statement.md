# Add negation operator `!`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format_string.rs b/tests/format_string.rs
index 13c1904b..fbc52923 100644
--- a/tests/format_string.rs
+++ b/tests/format_string.rs
@@ -149,7 +149,7 @@ fn unclosed() {
     .justfile("foo := f'FOO{{")
     .stderr(
       "
-        error: expected backtick, '[', identifier, '(', '/', or string, but found end of file
+        error: expected backtick, '!', '[', identifier, '(', '/', or string, but found end of file
          ——▶ justfile:1:15
           │
         1 │ foo := f'FOO{{
diff --git a/tests/interpolation.rs b/tests/interpolation.rs
index acbf0e16..24b55f5e 100644
--- a/tests/interpolation.rs
+++ b/tests/interpolation.rs
@@ -59,7 +59,7 @@ fn comment_in_interopolation() {
     )
     .stderr(
       "
-        error: expected backtick, '[', identifier, '(', '/', or string, but found comment
+        error: expected backtick, '!', '[', identifier, '(', '/', or string, but found comment
          ——▶ justfile:2:11
           │
         2 │   echo {{ # hello
diff --git a/tests/lib.rs b/tests/lib.rs
index 1b1b1ec5..1f590d07 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -104,6 +104,7 @@ mod markdown;
 mod misc;
 mod modules;
 mod multibyte_char;
+mod negation;
 mod newline_escape;
 mod no_aliases;
 mod no_cd;
diff --git a/tests/mapped_dependencies.rs b/tests/mapped_dependencies.rs
index fbd9621c..ea6279d0 100644
--- a/tests/mapped_dependencies.rs
+++ b/tests/mapped_dependencies.rs
@@ -172,7 +172,7 @@ fn starred_arguments_require_value() {
     .arg("foo")
     .stderr(
       "
-        error: expected '*', backtick, '[', identifier, '(', ')', '/', or string, but found '+'
+        error: expected '*', backtick, '!', '[', identifier, '(', ')', '/', or string, but found '+'
          ——▶ justfile:3:24
           │
         3 │ foo *args: *(bar *args + 'bob')
diff --git a/tests/negation.rs b/tests/negation.rs
new file mode 100644
index 00000000..28716619
--- /dev/null
+++ b/tests/negation.rs
@@ -0,0 +1,36 @@
+use super::*;
+
+#[test]
+fn negates_truthy_value() {
+  assert_list_eq("!'foo'", FALSE);
+}
+
+#[test]
+fn negates_empty_list() {
+  assert_list_eq("![]", TRUE);
+}
+
+#[test]
+fn requires_lists_setting() {
+  Test::new()
+    .justfile(
+      "
+        x := !'foo'
+
+        foo:
+          @echo hi
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      "
+        error: negation operator requires `set lists`
+         ——▶ justfile:1:6
+          │
+        1 │ x := !'foo'
+          │      ^
+      ",
+    )
+    .failure();
+}
diff --git a/tests/parser.rs b/tests/parser.rs
index 3a627b8a..d60b48ae 100644
--- a/tests/parser.rs
+++ b/tests/parser.rs
@@ -12,42 +12,6 @@ fn dont_run_duplicate_recipes() {
     .success();
 }
 
-#[test]
-fn invalid_bang_operator() {
-  Test::new()
-    .justfile(
-      "
-        x := if '' !! '' { '' } else { '' }
-      ",
-    )
-    .stderr(
-      "
-        error: expected character `=` or `~`
-         ——▶ justfile:1:13
-          │
-        1 │ x := if '' !! '' { '' } else { '' }
-          │             ^
-      ",
-    )
-    .failure();
-}
-
-#[test]
-fn truncated_bang_operator() {
-  Test::new()
-    .justfile("x := if '' !")
-    .stderr(
-      "
-        error: expected character `=` or `~` but found end-of-file
-         ——▶ justfile:1:13
-          │
-        1 │ x := if '' !
-          │             ^
-      ",
-    )
-    .failure();
-}
-
 #[test]
 fn comment_after_unexport() {
   Test::new()
diff --git a/tests/slash_operator.rs b/tests/slash_operator.rs
index b25bc7a6..e3fbcffc 100644
--- a/tests/slash_operator.rs
+++ b/tests/slash_operator.rs
@@ -47,7 +47,7 @@ fn no_rhs_once() {
     .justfile("x := 'a' /")
     .stderr(
       "
-        error: expected backtick, '[', identifier, '(', '/', or string, but found end of file
+        error: expected backtick, '!', '[', identifier, '(', '/', or string, but found end of file
          ——▶ justfile:1:11
           │
         1 │ x := 'a' /
@@ -89,7 +89,7 @@ fn no_lhs_un_parenthesized() {
     )
     .stderr(
       "
-        error: expected backtick, '[', identifier, '(', or string, but found '/'
+        error: expected backtick, '!', '[', identifier, '(', or string, but found '/'
          ——▶ justfile:1:7
           │
         1 │ foo x=/ 'a' / 'b':
```
