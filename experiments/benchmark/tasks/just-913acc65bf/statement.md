# `if` without `else` evalutes to `[]` when false

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/conditional.rs b/tests/conditional.rs
index fa8521c2..5f67f565 100644
--- a/tests/conditional.rs
+++ b/tests/conditional.rs
@@ -225,7 +225,7 @@ fn if_else() {
 }
 
 #[test]
-fn missing_else() {
+fn if_without_else_requires_lists_setting() {
   Test::new()
     .justfile(
       "
@@ -234,11 +234,11 @@ fn missing_else() {
     )
     .stderr(
       "
-        error: expected keyword `else` but found `end of line`
-         ——▶ justfile:1:54
+        error: `if` without `else` requires `set lists`
+         ——▶ justfile:1:9
           │
         1 │ TEST := if path_exists('/bin/bash') == 'true' {'yes'}
-          │                                                      ^
+          │         ^^
       ",
     )
     .failure();
@@ -254,7 +254,7 @@ fn incorrect_else_identifier() {
     )
     .stderr(
       "
-        error: expected keyword `else` but found identifier `els`
+        error: expected '&&', '!=', '!~', '||', comment, end of file, end of line, '==', or '=~', but found identifier
          ——▶ justfile:1:55
           │
         1 │ TEST := if path_exists('/bin/bash') == 'true' {'yes'} els {'no'}
@@ -263,3 +263,54 @@ fn incorrect_else_identifier() {
     )
     .failure();
 }
+
+#[test]
+fn if_without_else_is_empty_when_condition_is_false() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo:
+          @echo '{{ show(if 'a' == 'b' { 'baz' }) }}'
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("[]\n")
+    .success();
+}
+
+#[test]
+fn if_without_else_is_then_when_condition_is_true() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo:
+          @echo '{{ show(if 'a' == 'a' { 'baz' }) }}'
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("\"baz\"\n")
+    .success();
+}
+
+#[test]
+fn else_if_without_final_else_is_empty_when_all_conditions_are_false() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo:
+          @echo '{{ show(if 'a' == 'b' { 'baz' } else if 'a' == 'c' { 'bob' }) }}'
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("[]\n")
+    .success();
+}
diff --git a/tests/error_messages.rs b/tests/error_messages.rs
index 56683cca..f3ff4ab5 100644
--- a/tests/error_messages.rs
+++ b/tests/error_messages.rs
@@ -16,22 +16,6 @@ fn invalid_alias_attribute() {
     .failure();
 }
 
-#[test]
-fn expected_keyword() {
-  Test::new()
-    .justfile("foo := if '' == '' { '' } arlo { '' }")
-    .stderr(
-      "
-        error: expected keyword `else` but found identifier `arlo`
-         ——▶ justfile:1:27
-          │
-        1 │ foo := if '' == '' { '' } arlo { '' }
-          │                           ^^^^
-      ",
-    )
-    .failure();
-}
-
 #[test]
 fn unexpected_character() {
   Test::new()
diff --git a/tests/format.rs b/tests/format.rs
index 69c8579e..0c977555 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -410,6 +410,28 @@ fn assignment_if_oneline() {
     .success();
 }
 
+#[test]
+fn assignment_if_without_else() {
+  Test::new()
+    .arg("--dump")
+    .justfile(
+      "
+        set lists
+
+        foo := if 'foo' == 'foo' { 'foo' }
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout(
+      "
+        set lists
+
+        foo := if 'foo' == 'foo' { 'foo' }
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn assignment_if_multiline() {
   Test::new()
diff --git a/tests/imports.rs b/tests/imports.rs
index eda1f585..19018383 100644
--- a/tests/imports.rs
+++ b/tests/imports.rs
@@ -22,6 +22,22 @@ fn import_succeeds() {
     .success();
 }
 
+#[test]
+fn import_with_non_x_string_prefix_is_an_error() {
+  Test::new()
+    .justfile(r#"import foo"bar.just""#)
+    .stderr(
+      r#"
+        error: expected keyword `x` but found identifier `foo`
+         ——▶ justfile:1:8
+          │
+        1 │ import foo"bar.just"
+          │        ^^^
+      "#,
+    )
+    .failure();
+}
+
 #[test]
 fn missing_import_file_error() {
   Test::new()
```
