# Ignore comments inside delimiters

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/delimiters.rs b/tests/delimiters.rs
index 143af509..fa9cd07d 100644
--- a/tests/delimiters.rs
+++ b/tests/delimiters.rs
@@ -124,3 +124,14 @@ fn interpolation_continuation() {
     .stdout("ab\n")
     .success();
 }
+
+#[test]
+fn comments_in_delimiters_are_ignored() {
+  assert_eval(
+    "(
+      # foo
+      'bar'
+    )",
+    "bar",
+  );
+}
diff --git a/tests/format.rs b/tests/format.rs
index 5655e4d9..80063358 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -94,6 +94,30 @@ fn check_found_diff() {
     .failure();
 }
 
+#[test]
+fn comment_in_delimiter_error() {
+  Test::new()
+    .arg("--fmt")
+    .justfile(
+      "
+        x := (
+          # foo
+          'bar'
+        )
+      ",
+    )
+    .stderr(
+      "
+        error: formatting would drop comment
+         ——▶ justfile:2:3
+          │
+        2 │   # foo
+          │   ^^^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn check_found_diff_quiet() {
   Test::new()
diff --git a/tests/interpolation.rs b/tests/interpolation.rs
index 57bca46d..2234d769 100644
--- a/tests/interpolation.rs
+++ b/tests/interpolation.rs
@@ -46,29 +46,6 @@ fn eol_without_continuation_in_interpolation() {
     .success();
 }
 
-#[test]
-fn comment_in_interopolation() {
-  Test::new()
-    .justfile(
-      "
-        foo:
-          echo {{ # hello
-            'a'
-          }}
-      ",
-    )
-    .stderr(
-      "
-        error: expected backtick, '!', '[', identifier, '(', '/', or string, but found comment
-         ——▶ justfile:2:11
-          │
-        2 │   echo {{ # hello
-          │           ^^^^^^^
-      ",
-    )
-    .failure();
-}
-
 #[test]
 fn indent_and_dedent_are_ignored_in_interpolation() {
   Test::new()
```
