# Make `show()` require `set lists`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/functions.rs b/tests/functions.rs
index 1f9166c0..4c16fd1a 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -748,12 +748,29 @@ fn prepend() {
 
 #[test]
 fn show_string() {
-  assert_eval_eq(r#"show("foo")"#, r#""foo""#);
+  assert_list_eq(r#""foo""#, r#""foo""#);
 }
 
 #[test]
 fn show_escapes_contents() {
-  assert_eval_eq(r#"show("a\tb\"c")"#, r#""a\tb\"c""#);
+  assert_list_eq(r#""a\tb\"c""#, r#""a\tb\"c""#);
+}
+
+#[test]
+fn show_requires_lists_setting() {
+  Test::new()
+    .justfile(r#"x := show("foo")"#)
+    .args(["--evaluate", "x"])
+    .stderr(
+      r#"
+        error: the `show()` function requires `set lists`
+         ——▶ justfile:1:6
+          │
+        1 │ x := show("foo")
+          │      ^^^^
+      "#,
+    )
+    .failure();
 }
 
 #[test]
diff --git a/tests/parameters.rs b/tests/parameters.rs
index 73bd9494..b42c76c2 100644
--- a/tests/parameters.rs
+++ b/tests/parameters.rs
@@ -56,15 +56,11 @@ fn variadic_arguments_are_joined_when_passed_to_functions() {
     .justfile(
       "
         foo *args:
-          @echo '{{ show(args) }}'
+          @printf '%s\\n' {{ quote(args) }}
       ",
     )
     .args(["foo", "bar", "baz bob"])
-    .stdout(
-      r#"
-        "bar baz bob"
-      "#,
-    )
+    .stdout("bar baz bob\n")
     .success();
 }
 
@@ -121,14 +117,10 @@ fn variadic_parameter_passed_to_dependency_is_joined_with_spaces() {
         foo *args: (bar args)
 
         bar first *rest:
-          @echo 'first={{ show(first) }} rest={{ show(rest) }}'
+          @echo first={{ quote(first) }} rest={{ quote(rest) }}
       ",
     )
     .args(["foo", "bar", "baz"])
-    .stdout(
-      r#"
-        first="bar baz" rest=""
-      "#,
-    )
+    .stdout("first=bar baz rest=\n")
     .success();
 }
```
