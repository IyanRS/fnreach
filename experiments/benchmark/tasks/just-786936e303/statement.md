# Add list literals

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format_string.rs b/tests/format_string.rs
index a5053918..13c1904b 100644
--- a/tests/format_string.rs
+++ b/tests/format_string.rs
@@ -149,7 +149,7 @@ fn unclosed() {
     .justfile("foo := f'FOO{{")
     .stderr(
       "
-        error: expected backtick, identifier, '(', '/', or string, but found end of file
+        error: expected backtick, '[', identifier, '(', '/', or string, but found end of file
          ——▶ justfile:1:15
           │
         1 │ foo := f'FOO{{
diff --git a/tests/interpolation.rs b/tests/interpolation.rs
index a230566b..acbf0e16 100644
--- a/tests/interpolation.rs
+++ b/tests/interpolation.rs
@@ -59,7 +59,7 @@ fn comment_in_interopolation() {
     )
     .stderr(
       "
-        error: expected backtick, identifier, '(', '/', or string, but found comment
+        error: expected backtick, '[', identifier, '(', '/', or string, but found comment
          ——▶ justfile:2:11
           │
         2 │   echo {{ # hello
diff --git a/tests/lib.rs b/tests/lib.rs
index f60580db..a7639bf3 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -91,6 +91,7 @@ mod justfile_from_stdin;
 mod lazy;
 mod line_prefixes;
 mod list;
+mod list_literals;
 mod lists;
 mod logical_operators;
 mod man;
diff --git a/tests/list_literals.rs b/tests/list_literals.rs
new file mode 100644
index 00000000..5ccaa7c3
--- /dev/null
+++ b/tests/list_literals.rs
@@ -0,0 +1,126 @@
+use super::*;
+
+#[test]
+fn list_literals_are_lists() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo "{{ quote(["a", "b"]) }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("'a' 'b'\n")
+    .success();
+}
+
+#[test]
+fn empty_list_literal_is_falsy() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo {{ [] || "fallback" }}
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("fallback\n")
+    .success();
+}
+
+#[test]
+fn list_literals_flatten_elements() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        list := ["pre", ["x", "y"], "post"]
+
+        foo:
+          @echo "{{ quote(list) }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("'pre' 'x' 'y' 'post'\n")
+    .success();
+}
+
+#[test]
+fn list_literals_may_have_trailing_comma() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo "{{ quote(["a", "b",]) }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("'a' 'b'\n")
+    .success();
+}
+
+#[test]
+fn list_literals_requires_lists_setting() {
+  Test::new()
+    .justfile(
+      "
+        set lists := false
+
+        x := []
+
+        foo:
+          @echo hi
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      "
+        error: list literals require `set lists`
+         ——▶ justfile:3:6
+          │
+        3 │ x := []
+          │      ^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn list_literals_round_trip_through_dump() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        x := ["a", "b", "c"]
+
+        foo:
+          @echo "{{ quote(x) }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("--dump")
+    .stdout(
+      r#"
+        set lists
+
+        x := ["a", "b", "c"]
+
+        foo:
+            @echo "{{ quote(x) }}"
+      "#,
+    )
+    .success();
+}
diff --git a/tests/mapped_dependencies.rs b/tests/mapped_dependencies.rs
index 16865d51..94073e77 100644
--- a/tests/mapped_dependencies.rs
+++ b/tests/mapped_dependencies.rs
@@ -172,7 +172,7 @@ fn starred_arguments_require_value() {
     .arg("foo")
     .stderr(
       "
-        error: expected '*', backtick, identifier, '(', ')', '/', or string, but found '+'
+        error: expected '*', backtick, '[', identifier, '(', ')', '/', or string, but found '+'
          ——▶ justfile:3:24
           │
         3 │ foo *args: *(bar *args + 'bob')
diff --git a/tests/slash_operator.rs b/tests/slash_operator.rs
index ec0bf3d0..b25bc7a6 100644
--- a/tests/slash_operator.rs
+++ b/tests/slash_operator.rs
@@ -47,7 +47,7 @@ fn no_rhs_once() {
     .justfile("x := 'a' /")
     .stderr(
       "
-        error: expected backtick, identifier, '(', '/', or string, but found end of file
+        error: expected backtick, '[', identifier, '(', '/', or string, but found end of file
          ——▶ justfile:1:11
           │
         1 │ x := 'a' /
@@ -89,7 +89,7 @@ fn no_lhs_un_parenthesized() {
     )
     .stderr(
       "
-        error: expected backtick, identifier, '(', or string, but found '/'
+        error: expected backtick, '[', identifier, '(', or string, but found '/'
          ——▶ justfile:1:7
           │
         1 │ foo x=/ 'a' / 'b':
```
