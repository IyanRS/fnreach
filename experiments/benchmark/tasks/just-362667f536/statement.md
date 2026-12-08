# Using lists in string contexts is an error

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lists.rs b/tests/lists.rs
index c2821a53..6b1e0fb1 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -9,37 +9,13 @@ fn lists_setting_is_unstable() {
 }
 
 #[test]
-fn quote_quotes_each_element_of_variadic_arguments() {
-  Test::new()
-    .justfile(
-      r#"
-        set lists
-
-        foo *args:
-          @echo "{{ quote(args) }}"
-      "#,
-    )
-    .env("JUST_UNSTABLE", "1")
-    .args(["foo", "bar", "baz bob"])
-    .stdout("'bar' 'baz bob'\n")
-    .success();
+fn quote_quotes_each_element_of_a_list() {
+  assert_list_eq("quote(['bar', 'baz bob'])", r#"["'bar'", "'baz bob'"]"#);
 }
 
 #[test]
 fn quote_of_empty_list_is_empty() {
-  Test::new()
-    .justfile(
-      r#"
-        set lists
-
-        foo *args:
-          @echo "bar{{ quote(args) }}baz"
-      "#,
-    )
-    .env("JUST_UNSTABLE", "1")
-    .arg("foo")
-    .stdout("barbaz\n")
-    .success();
+  assert_list_eq("quote([])", "[]");
 }
 
 #[test]
@@ -58,34 +34,15 @@ fn quote_of_empty_variadic_is_empty_string_without_lists_setting() {
 
 #[test]
 fn quote_quotes_single_element_values_whole() {
-  Test::new()
-    .justfile(
-      r#"
-        set lists
-
-        foo bar='baz bob':
-          @echo "{{ quote(bar) }}"
-      "#,
-    )
-    .env("JUST_UNSTABLE", "1")
-    .arg("foo")
-    .stdout("'baz bob'\n")
-    .success();
+  assert_list_eq("quote('baz bob')", r#""'baz bob'""#);
 }
 
 #[test]
 fn absolute_path_resolves_each_element_of_a_list() {
   let test = Test::new()
-    .justfile(
-      r#"
-        set lists
-
-        foo *args:
-          @echo "{{ absolute_path(args) }}"
-      "#,
-    )
+    .justfile("set lists\n\nx := show(absolute_path(['bar', 'baz bob']))")
     .env("JUST_UNSTABLE", "1")
-    .args(["foo", "bar", "baz bob"]);
+    .args(["--evaluate", "x"]);
 
   let mut tempdir = test.tempdir.path().to_owned();
 
@@ -95,146 +52,92 @@ fn absolute_path_resolves_each_element_of_a_list() {
 
   test
     .stdout(format!(
-      "{} {}\n",
-      tempdir.join("bar").to_str().unwrap(),
-      tempdir.join("baz bob").to_str().unwrap(),
+      r#"["{}", "{}"]"#,
+      tempdir.join("bar").to_str().unwrap().replace('\\', "\\\\"),
+      tempdir
+        .join("baz bob")
+        .to_str()
+        .unwrap()
+        .replace('\\', "\\\\"),
     ))
+    .unindent_stdout(false)
     .success();
 }
 
 #[test]
 fn absolute_path_of_empty_list_is_empty() {
-  Test::new()
-    .justfile(
-      r#"
-        set lists
-
-        foo *args:
-          @echo "bar{{ absolute_path(args) }}baz"
-      "#,
-    )
-    .env("JUST_UNSTABLE", "1")
-    .arg("foo")
-    .stdout("barbaz\n")
-    .success();
+  assert_list_eq("absolute_path([])", "[]");
 }
 
 #[test]
 fn append_appends_to_each_element_of_a_list() {
-  Test::new()
-    .justfile(
-      r#"
-        set lists
-
-        foo *args:
-          @echo "{{ append('.c', args) }}"
-      "#,
-    )
-    .env("JUST_UNSTABLE", "1")
-    .args(["foo", "bar", "baz bob"])
-    .stdout("bar.c baz bob.c\n")
-    .success();
+  assert_list_eq(
+    "append('.c', ['bar', 'baz bob'])",
+    r#"["bar.c", "baz bob.c"]"#,
+  );
 }
 
 #[test]
 fn prepend_prepends_to_each_element_of_a_list() {
-  Test::new()
-    .justfile(
-      r#"
-        set lists
-
-        foo *args:
-          @echo "{{ prepend('src/', args) }}"
-      "#,
-    )
-    .env("JUST_UNSTABLE", "1")
-    .args(["foo", "bar", "baz bob"])
-    .stdout("src/bar src/baz bob\n")
-    .success();
+  assert_list_eq(
+    "prepend('src/', ['bar', 'baz bob'])",
+    r#"["src/bar", "src/baz bob"]"#,
+  );
 }
 
 #[test]
-fn prepend_errors_if_suffix_is_not_single_element() {
-  Test::new()
-    .justfile(
-      r#"
-        set lists
-
-        foo *args:
-          @echo "{{ prepend(args, 'bar') }}"
-      "#,
-    )
-    .env("JUST_UNSTABLE", "1")
-    .args(["foo", "bar", "baz"])
-    .stderr(
-      r#"
-        error: call to function `prepend` failed: `prefix` must be single element list but has 2 elements
-         ——▶ justfile:4:13
-          │
-        4 │   @echo "{{ prepend(args, 'bar') }}"
-          │             ^^^^^^^
-      "#,
-    )
-    .failure();
+fn append_does_not_split_single_strings_with_lists_setting() {
+  assert_list_eq("append('.c', 'foo bar')", r#""foo bar.c""#);
 }
 
 #[test]
-fn append_errors_if_suffix_is_not_single_element() {
+fn interpolating_a_list_is_an_error() {
   Test::new()
     .justfile(
-      r#"
+      "
         set lists
 
         foo *args:
-          @echo "{{ append(args, 'bar') }}"
-      "#,
+          @echo {{ args }}
+      ",
     )
     .env("JUST_UNSTABLE", "1")
     .args(["foo", "bar", "baz"])
     .stderr(
       r#"
-        error: call to function `append` failed: `suffix` must be single element list but has 2 elements
-         ——▶ justfile:4:13
+        error: list value ["bar", "baz"] used in interpolation
+        the ideal behavior of lists in many contexts is undecided
+        see https://github.com/casey/just#lists
+        note that the source location of this error may be inaccurate
+         ——▶ justfile:4:12
           │
-        4 │   @echo "{{ append(args, 'bar') }}"
-          │             ^^^^^^
+        4 │   @echo {{ args }}
+          │            ^^^^
       "#,
     )
     .failure();
 }
 
 #[test]
-fn append_does_not_split_single_strings_with_lists_setting() {
-  Test::new()
-    .justfile(
-      r#"
-        set lists
-
-        foo:
-          @echo "{{ append('.c', 'foo bar') }}"
-      "#,
-    )
-    .env("JUST_UNSTABLE", "1")
-    .arg("foo")
-    .stdout("foo bar.c\n")
-    .success();
+fn join_list_joins_lists_with_spaces() {
+  assert_list_eq("join_list(['bar', 'baz'])", r#""bar baz""#);
 }
 
 #[test]
-fn interpolations_join_lists_with_spaces() {
+fn join_list_requires_lists_setting() {
   Test::new()
-    .justfile(
-      "
-        set lists
-
-        foo *args:
-          @echo {{ args }}
-      ",
+    .justfile(r#"x := join_list("foo")"#)
+    .args(["--evaluate", "x"])
+    .stderr(
+      r#"
+        error: the `join_list()` function requires `set lists`
+         ——▶ justfile:1:6
+          │
+        1 │ x := join_list("foo")
+          │      ^^^^^^^^^
+      "#,
     )
-    .env("JUST_UNSTABLE", "1")
-    .args(["foo", "bar", "baz"])
-    .stdout("bar baz\n")
-    .success();
+    .failure();
 }
 
 #[test]
```
