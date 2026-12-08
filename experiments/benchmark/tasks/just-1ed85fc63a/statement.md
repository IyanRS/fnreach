# Add list concatenation operator

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/comparison.rs b/tests/comparison.rs
index 2dcd3754..2e18b2bc 100644
--- a/tests/comparison.rs
+++ b/tests/comparison.rs
@@ -268,7 +268,7 @@ fn comparisons_are_not_associative() {
     )
     .stderr(
       r#"
-        error: expected '&&', '||', comment, end of file, end of line, '+', or '/', but found '=='
+        error: expected '&&', '||', comment, end of file, end of line, '+', '++', or '/', but found '=='
          ——▶ justfile:1:21
           │
         1 │ x := "foo" == "bar" == "baz"
diff --git a/tests/conditional.rs b/tests/conditional.rs
index 5f67f565..e5a29249 100644
--- a/tests/conditional.rs
+++ b/tests/conditional.rs
@@ -175,7 +175,7 @@ fn unexpected_op() {
     )
     .stderr(
       "
-        error: expected '&&', '!=', '!~', '||', '{', '==', '=~', '+', or '/', but found identifier
+        error: expected '&&', '!=', '!~', '||', '{', '==', '=~', '+', '++', or '/', but found identifier
          ——▶ justfile:1:12
           │
         1 │ a := if '' a '' { '' } else { b }
diff --git a/tests/format.rs b/tests/format.rs
index 0c977555..1b473872 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -393,6 +393,28 @@ fn assignment_concat_values() {
     .success();
 }
 
+#[test]
+fn assignment_list_concat_values() {
+  Test::new()
+    .arg("--dump")
+    .justfile(
+      "
+        set lists
+
+        foo := ['bar'] ++ ['baz']
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout(
+      "
+        set lists
+
+        foo := ['bar'] ++ ['baz']
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn assignment_if_oneline() {
   Test::new()
diff --git a/tests/ignore_comments.rs b/tests/ignore_comments.rs
index 4ba6bb0b..6d45cced 100644
--- a/tests/ignore_comments.rs
+++ b/tests/ignore_comments.rs
@@ -124,7 +124,7 @@ fn comments_still_must_be_parsable_when_ignored() {
     )
     .stderr(
       "
-        error: expected '&&', '!=', '!~', '||', '==', '=~', '}}', '(', '+', or '/', but found identifier
+        error: expected '&&', '!=', '!~', '||', '==', '=~', '}}', '(', '+', '++', or '/', but found identifier
          ——▶ justfile:4:12
           │
         4 │   # {{ foo bar }}
diff --git a/tests/json.rs b/tests/json.rs
index f25c774d..7e300abf 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -783,6 +783,45 @@ fn dotenv_filename_list() {
   pretty_assertions::assert_eq!(actual, expected);
 }
 
+#[test]
+fn list_concatenation() {
+  let test = Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo := ['bar'] ++ ['baz']
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--dump", "--dump-format", "json"])
+    .stdout_regex(".*");
+
+  let mut expected = Module {
+    assignments: [(
+      "foo",
+      Assignment {
+        name: "foo",
+        value: json!(["list-concatenate", ["list", "bar"], ["list", "baz"]]),
+        ..default()
+      },
+    )]
+    .into(),
+    settings: Settings {
+      lists: true,
+      ..default()
+    },
+    ..default()
+  };
+
+  fix_source(test.tempdir.path(), &mut expected);
+
+  let stdout = test.success().stdout;
+  let actual = serde_json::from_str::<Module>(&stdout).unwrap();
+
+  pretty_assertions::assert_eq!(actual, expected);
+}
+
 #[test]
 fn shebang() {
   case(
diff --git a/tests/lists.rs b/tests/lists.rs
index e882c4aa..fecd7af0 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -553,6 +553,28 @@ fn concatenation_of_empty_lists_is_empty() {
   assert_list_eq("[] + []", "[]");
 }
 
+#[test]
+fn list_concatenation_appends_lists() {
+  assert_list_eq("['foo', 'bar'] ++ ['baz']", r#"["foo", "bar", "baz"]"#);
+}
+
+#[test]
+fn list_concatenation_requires_lists_setting() {
+  Test::new()
+    .justfile("x := 'foo' ++ 'bar'")
+    .args(["--evaluate", "x"])
+    .stderr(
+      r"
+        error: list concatenation operator `++` requires `set lists`
+         ——▶ justfile:1:12
+          │
+        1 │ x := 'foo' ++ 'bar'
+          │            ^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn join_broadcasts_string_over_list() {
   assert_list_eq("'foo' / ['bar', 'baz']", r#"["foo/bar", "foo/baz"]"#);
diff --git a/tests/shell_expansion.rs b/tests/shell_expansion.rs
index 65a59fe0..d378d17e 100644
--- a/tests/shell_expansion.rs
+++ b/tests/shell_expansion.rs
@@ -24,7 +24,7 @@ fn shell_expanded_strings_must_not_have_whitespace() {
     )
     .stderr(
       "
-        error: expected '&&', '!=', '!~', '||', comment, end of file, end of line, '==', '=~', '(', '+', or '/', but found string
+        error: expected '&&', '!=', '!~', '||', comment, end of file, end of line, '==', '=~', '(', '+', '++', or '/', but found string
          ——▶ justfile:1:8
           │
         1 │ x := x '$JUST_TEST_VARIABLE'
```
