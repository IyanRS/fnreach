# Allow `[arg(pattern)]` to be expression

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/arg_attribute.rs b/tests/arg_attribute.rs
index 2d549642..f0530f58 100644
--- a/tests/arg_attribute.rs
+++ b/tests/arg_attribute.rs
@@ -32,7 +32,7 @@ fn pattern_mismatch() {
 }
 
 #[test]
-fn patterns_are_regulare_expressions() {
+fn patterns_are_regular_expressions() {
   Test::new()
     .justfile(
       r"
@@ -79,10 +79,10 @@ fn pattern_invalid_regex_error() {
     .stderr(
       "
         error: failed to parse argument pattern
-         ——▶ justfile:1:21
+         ——▶ justfile:1:13
           │
         1 │ [arg('bar', pattern='{')]
-          │                     ^^^
+          │             ^^^^^^^
         caused by: regex parse error:
             {
             ^
@@ -92,6 +92,112 @@ fn pattern_invalid_regex_error() {
     .failure();
 }
 
+#[test]
+fn pattern_may_be_expression() {
+  Test::new()
+    .justfile(
+      "
+        prefix := 'B'
+        [arg('bar', pattern=prefix + 'AR')]
+        foo bar:
+      ",
+    )
+    .args(["foo", "bar"])
+    .stderr(
+      "
+        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern 'BAR'
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn pattern_cannot_reference_parameter() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', pattern=bar)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: variable `bar` not defined
+         ——▶ justfile:1:21
+          │
+        1 │ [arg('bar', pattern=bar)]
+          │                     ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn pattern_cannot_reference_undefined_variable() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', pattern=undefined)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:1:21
+          │
+        1 │ [arg('bar', pattern=undefined)]
+          │                     ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn pattern_cannot_be_list() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        [arg('bar', pattern=['a', 'b'])]
+        foo bar:
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr(
+      r#"
+        error: list value ["a", "b"] used as `arg` attribute pattern
+         ——▶ justfile:2:13
+          │
+        2 │ [arg('bar', pattern=['a', 'b'])]
+          │             ^^^^^^^
+      "#,
+    )
+    .failure();
+}
+
+#[test]
+fn pattern_cannot_reference_non_const_variable() {
+  Test::new()
+    .justfile(
+      "
+        bar := `echo BAR`
+        [arg('bar', pattern=bar)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: cannot access non-const variable `bar` in const context
+         ——▶ justfile:2:21
+          │
+        2 │ [arg('bar', pattern=bar)]
+          │                     ^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn dump() {
   Test::new()
diff --git a/tests/format.rs b/tests/format.rs
index c6d9549c..063ebcfb 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1666,6 +1666,25 @@ fn arg_attribute_pattern() {
     .success();
 }
 
+#[test]
+fn arg_attribute_pattern_expression() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', pattern='b' + 'ar')]
+        @foo bar:
+      ",
+    )
+    .arg("--dump")
+    .stdout(
+      "
+        [arg('bar', pattern='b' + 'ar')]
+        @foo bar:
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn arg_attribute_long_and_pattern() {
   Test::new()
```
