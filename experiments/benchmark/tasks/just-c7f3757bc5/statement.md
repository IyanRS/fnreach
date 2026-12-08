# Allow conditions to be used in arbitrary expressions

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/booleans.rs b/tests/booleans.rs
index 3aa0a82f..bf4a469c 100644
--- a/tests/booleans.rs
+++ b/tests/booleans.rs
@@ -2,12 +2,12 @@ use super::*;
 
 #[test]
 fn path_exists_true_is_true_string() {
-  assert_list_eq("path_exists(justfile())", r#""true""#);
+  assert_list_eq("path_exists(justfile())", TRUE);
 }
 
 #[test]
 fn path_exists_false_is_empty_list() {
-  assert_list_eq(r#"path_exists("nonexistent")"#, "[]");
+  assert_list_eq(r#"path_exists("nonexistent")"#, FALSE);
 }
 
 #[test]
diff --git a/tests/comparison.rs b/tests/comparison.rs
new file mode 100644
index 00000000..15d39f3c
--- /dev/null
+++ b/tests/comparison.rs
@@ -0,0 +1,167 @@
+use super::*;
+
+#[test]
+fn equality_true() {
+  assert_list_eq(r#""foo" == "foo""#, TRUE);
+}
+
+#[test]
+fn equality_false() {
+  assert_list_eq(r#""foo" == "bar""#, FALSE);
+}
+
+#[test]
+fn inequality_true() {
+  assert_list_eq(r#""foo" != "bar""#, TRUE);
+}
+
+#[test]
+fn inequality_false() {
+  assert_list_eq(r#""foo" != "foo""#, FALSE);
+}
+
+#[test]
+fn regex_match() {
+  assert_list_eq(r#""foo" =~ "f.""#, TRUE);
+}
+
+#[test]
+fn regex_mismatch() {
+  assert_list_eq(r#""foo" !~ "b.""#, TRUE);
+}
+
+#[test]
+fn combined_with_and() {
+  assert_list_eq(r#""foo" == "foo" && "bar" == "bar""#, TRUE);
+}
+
+#[test]
+fn and_short_circuits_on_false_comparison() {
+  assert_list_eq(r#""foo" == "bar" && "baz" == "baz""#, FALSE);
+}
+
+#[test]
+fn or_falls_through_false_comparison() {
+  assert_list_eq(r#""foo" == "bar" || "baz" == "baz""#, TRUE);
+}
+
+#[test]
+fn value_comparison_requires_lists_setting() {
+  Test::new()
+    .justfile(
+      r#"
+        x := "foo" == "bar"
+
+        foo:
+          @echo hi
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      r#"
+        error: comparison operators require `set lists`
+         ——▶ justfile:1:12
+          │
+        1 │ x := "foo" == "bar"
+          │            ^^
+      "#,
+    )
+    .failure();
+}
+
+#[test]
+fn non_comparison_condition_requires_lists_setting() {
+  Test::new()
+    .justfile(
+      r#"
+        x := if "foo" { "t" } else { "f" }
+
+        foo:
+          @echo hi
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      r#"
+        error: `if` and `assert` conditions other than comparisons require `set lists`
+         ——▶ justfile:1:9
+          │
+        1 │ x := if "foo" { "t" } else { "f" }
+          │         ^^^^^
+      "#,
+    )
+    .failure();
+}
+
+#[test]
+fn comparison_condition_without_lists() {
+  Test::new()
+    .justfile(
+      r#"
+        foo:
+          @echo {{ if "foo" == "foo" { "yes" } else { "no" } }}
+      "#,
+    )
+    .arg("foo")
+    .stdout("yes\n")
+    .success();
+}
+
+#[test]
+fn empty_list_is_falsy_condition() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo {{ if [] { "t" } else { "f" } }}
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("f\n")
+    .success();
+}
+
+#[test]
+fn non_empty_value_is_truthy_condition() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo {{ if "x" { "t" } else { "f" } }}
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("t\n")
+    .success();
+}
+
+#[test]
+fn comparisons_are_not_associative() {
+  Test::new()
+    .justfile(
+      r#"
+        x := "foo" == "bar" == "baz"
+
+        foo:
+          @echo hi
+      "#,
+    )
+    .stderr(
+      r#"
+        error: expected '&&', '||', comment, end of file, end of line, '+', or '/', but found '=='
+         ——▶ justfile:1:21
+          │
+        1 │ x := "foo" == "bar" == "baz"
+          │                     ^^
+      "#,
+    )
+    .failure();
+}
diff --git a/tests/conditional.rs b/tests/conditional.rs
index 6b4c5bb2..fa8521c2 100644
--- a/tests/conditional.rs
+++ b/tests/conditional.rs
@@ -175,7 +175,7 @@ fn unexpected_op() {
     )
     .stderr(
       "
-        error: expected '&&', '!=', '!~', '||', '==', '=~', '+', or '/', but found identifier
+        error: expected '&&', '!=', '!~', '||', '{', '==', '=~', '+', or '/', but found identifier
          ——▶ justfile:1:12
           │
         1 │ a := if '' a '' { '' } else { b }
diff --git a/tests/ignore_comments.rs b/tests/ignore_comments.rs
index bbefc72e..4ba6bb0b 100644
--- a/tests/ignore_comments.rs
+++ b/tests/ignore_comments.rs
@@ -124,7 +124,7 @@ fn comments_still_must_be_parsable_when_ignored() {
     )
     .stderr(
       "
-        error: expected '&&', '||', '}}', '(', '+', or '/', but found identifier
+        error: expected '&&', '!=', '!~', '||', '==', '=~', '}}', '(', '+', or '/', but found identifier
          ——▶ justfile:4:12
           │
         4 │   # {{ foo bar }}
diff --git a/tests/lib.rs b/tests/lib.rs
index 3a7481f4..1b1b1ec5 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -28,7 +28,9 @@ use {
   which::which,
 };
 
+const FALSE: &str = "[]";
 const JUST: &str = env!("CARGO_BIN_EXE_just");
+const TRUE: &str = "\"true\"";
 
 fn default<T: Default>() -> T {
   Default::default()
@@ -55,6 +57,7 @@ mod ceiling;
 mod changelog;
 mod choose;
 mod command;
+mod comparison;
 mod completions;
 mod conditional;
 mod confirm;
diff --git a/tests/shell_expansion.rs b/tests/shell_expansion.rs
index 8c466502..65a59fe0 100644
--- a/tests/shell_expansion.rs
+++ b/tests/shell_expansion.rs
@@ -24,7 +24,7 @@ fn shell_expanded_strings_must_not_have_whitespace() {
     )
     .stderr(
       "
-        error: expected '&&', '||', comment, end of file, end of line, '(', '+', or '/', but found string
+        error: expected '&&', '!=', '!~', '||', comment, end of file, end of line, '==', '=~', '(', '+', or '/', but found string
          ——▶ justfile:1:8
           │
         1 │ x := x '$JUST_TEST_VARIABLE'
```
