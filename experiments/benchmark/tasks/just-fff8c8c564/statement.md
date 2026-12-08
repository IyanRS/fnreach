# Forbid duplicate attribute keys

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/arg_attribute.rs b/tests/arg_attribute.rs
index 54454b90..2d549642 100644
--- a/tests/arg_attribute.rs
+++ b/tests/arg_attribute.rs
@@ -134,28 +134,6 @@ fn duplicate_attribute_error() {
     .failure();
 }
 
-#[test]
-fn extra_keyword_error() {
-  Test::new()
-    .justfile(
-      "
-        [arg('bar', pattern='BAR', foo='foo')]
-        foo bar:
-      ",
-    )
-    .args(["foo", "BAR"])
-    .stderr(
-      "
-        error: unknown keyword `foo` for `arg` attribute
-         ——▶ justfile:1:28
-          │
-        1 │ [arg('bar', pattern='BAR', foo='foo')]
-          │                            ^^^
-      ",
-    )
-    .failure();
-}
-
 #[test]
 fn unknown_argument_error() {
   Test::new()
@@ -178,60 +156,6 @@ fn unknown_argument_error() {
     .failure();
 }
 
-#[test]
-fn split_across_multiple_lines() {
-  Test::new()
-    .justfile(
-      "
-        [arg(
-          'bar',
-          pattern='BAR'
-        )]
-        foo bar:
-      ",
-    )
-    .args(["foo", "BAR"])
-    .success();
-}
-
-#[test]
-fn optional_trailing_comma() {
-  Test::new()
-    .justfile(
-      "
-        [arg(
-          'bar',
-          pattern='BAR',
-        )]
-        foo bar:
-      ",
-    )
-    .args(["foo", "BAR"])
-    .success();
-}
-
-#[test]
-fn positional_arguments_cannot_follow_keyword_arguments() {
-  Test::new()
-    .justfile(
-      "
-        [arg(pattern='BAR', 'bar')]
-        foo bar:
-      ",
-    )
-    .args(["foo", "BAR"])
-    .stderr(
-      "
-        error: positional attribute arguments cannot follow keyword attribute arguments
-         ——▶ justfile:1:21
-          │
-        1 │ [arg(pattern='BAR', 'bar')]
-          │                     ^^^^^
-      ",
-    )
-    .failure();
-}
-
 #[test]
 fn pattern_mismatches_are_caught_before_running_dependencies() {
   Test::new()
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 66845505..cd679c3f 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -655,7 +655,7 @@ fn cache_outputs_dump() {
 }
 
 #[test]
-fn cache_unknown_keyword() {
+fn unknown_keyword() {
   Test::new()
     .justfile(
       "
@@ -668,7 +668,7 @@ fn cache_unknown_keyword() {
     .env("JUST_UNSTABLE", "1")
     .stderr(
       "
-        error: unknown keyword `input` for `cache` attribute
+        error: unknown key `input` for `cache` attribute
          ——▶ justfile:1:8
           │
         1 │ [cache(input = 'foo')]
@@ -678,6 +678,26 @@ fn cache_unknown_keyword() {
     .failure();
 }
 
+#[test]
+fn duplicate_keyword_argument() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long='a', long='b')]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: duplicate key `long` for `arg` attribute
+         ——▶ justfile:1:23
+          │
+        1 │ [arg('bar', long='a', long='b')]
+          │                       ^^^^
+      ",
+    )
+    .failure();
+}
 #[test]
 fn env_attribute_duplicate_last_wins() {
   Test::new()
@@ -692,3 +712,79 @@ fn env_attribute_duplicate_last_wins() {
     .stdout("value 2\n")
     .success();
 }
+
+#[test]
+fn extra_keyword_error() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', pattern='BAR', foo='foo')]
+        foo bar:
+      ",
+    )
+    .args(["foo", "BAR"])
+    .stderr(
+      "
+        error: unknown key `foo` for `arg` attribute
+         ——▶ justfile:1:28
+          │
+        1 │ [arg('bar', pattern='BAR', foo='foo')]
+          │                            ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn split_across_multiple_lines() {
+  Test::new()
+    .justfile(
+      "
+        [arg(
+          'bar',
+          pattern='BAR'
+        )]
+        foo bar:
+      ",
+    )
+    .args(["foo", "BAR"])
+    .success();
+}
+
+#[test]
+fn optional_trailing_comma() {
+  Test::new()
+    .justfile(
+      "
+        [arg(
+          'bar',
+          pattern='BAR',
+        )]
+        foo bar:
+      ",
+    )
+    .args(["foo", "BAR"])
+    .success();
+}
+
+#[test]
+fn positional_arguments_cannot_follow_keyword_arguments() {
+  Test::new()
+    .justfile(
+      "
+        [arg(pattern='BAR', 'bar')]
+        foo bar:
+      ",
+    )
+    .args(["foo", "BAR"])
+    .stderr(
+      "
+        error: positional attribute arguments cannot follow keyword attribute arguments
+         ——▶ justfile:1:21
+          │
+        1 │ [arg(pattern='BAR', 'bar')]
+          │                     ^^^^^
+      ",
+    )
+    .failure();
+}
```
