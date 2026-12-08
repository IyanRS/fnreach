# Allow `[arg(pattern)]` to be a list

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/arg_attribute.rs b/tests/arg_attribute.rs
index 1825a647..70707e54 100644
--- a/tests/arg_attribute.rs
+++ b/tests/arg_attribute.rs
@@ -25,7 +25,7 @@ fn pattern_mismatch() {
     .args(["foo", "bar"])
     .stderr(
       "
-        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern 'BAR'
+        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern `BAR`
       ",
     )
     .failure();
@@ -43,7 +43,7 @@ fn patterns_are_regular_expressions() {
     .args(["foo", r"\d+"])
     .stderr(
       r"
-        error: argument `\d+` passed to recipe `foo` parameter `bar` does not match pattern '\d+'
+        error: argument `\d+` passed to recipe `foo` parameter `bar` does not match pattern `\d+`
       ",
     )
     .failure();
@@ -61,7 +61,7 @@ fn pattern_must_match_entire_string() {
     .args(["foo", "xbarx"])
     .stderr(
       "
-        error: argument `xbarx` passed to recipe `foo` parameter `bar` does not match pattern 'bar'
+        error: argument `xbarx` passed to recipe `foo` parameter `bar` does not match pattern `bar`
       ",
     )
     .failure();
@@ -105,7 +105,7 @@ fn pattern_may_be_expression() {
     .args(["foo", "bar"])
     .stderr(
       "
-        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern 'BAR'
+        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern `BAR`
       ",
     )
     .failure();
@@ -154,28 +154,59 @@ fn pattern_cannot_reference_undefined_variable() {
 }
 
 #[test]
-fn pattern_cannot_be_list() {
+fn pattern_list_match() {
+  Test::new()
+    .justfile(
+      "
+          set lists
+          [arg('bar', pattern=['A', 'B'])]
+          foo bar:
+        ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "A"])
+    .success()
+    .test()
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "B"])
+    .success();
+}
+
+#[test]
+fn pattern_list_mismatch() {
   Test::new()
     .justfile(
       "
         set lists
-        [arg('bar', pattern=['a', 'b'])]
+        [arg('bar', pattern=['A', 'B'])]
         foo bar:
       ",
     )
     .env("JUST_UNSTABLE", "1")
+    .args(["foo", "C"])
     .stderr(
-      r#"
-        error: list value ["a", "b"] used as `arg` attribute pattern
-         ——▶ justfile:2:13
-          │
-        2 │ [arg('bar', pattern=['a', 'b'])]
-          │             ^^^^^^^
-      "#,
+      "
+        error: argument `C` passed to recipe `foo` parameter `bar` does not match pattern `A` or `B`
+      ",
     )
     .failure();
 }
 
+#[test]
+fn pattern_empty_list_accepts_all_arguments() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        [arg('bar', pattern=[])]
+        foo bar:
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "anything"])
+    .success();
+}
+
 #[test]
 fn pattern_cannot_reference_non_const_variable() {
   Test::new()
@@ -277,7 +308,7 @@ fn pattern_mismatches_are_caught_before_running_dependencies() {
     .args(["foo", "bar"])
     .stderr(
       "
-        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern 'BAR'
+        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern `BAR`
       ",
     )
     .failure();
@@ -298,7 +329,7 @@ fn pattern_mismatches_are_caught_before_running_invocation() {
     .args(["baz", "foo", "bar"])
     .stderr(
       "
-        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern 'BAR'
+        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern `BAR`
       ",
     )
     .failure();
@@ -317,7 +348,7 @@ fn pattern_mismatches_are_caught_in_evaluated_arguments() {
     )
     .stderr(
       "
-        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern 'BAR'
+        error: argument `bar` passed to recipe `foo` parameter `bar` does not match pattern `BAR`
       ",
     )
     .failure();
@@ -335,7 +366,7 @@ fn alternates_do_not_bind_to_anchors() {
     .args(["foo", "aa"])
     .stderr(
       "
-        error: argument `aa` passed to recipe `foo` parameter `bar` does not match pattern 'a|b'
+        error: argument `aa` passed to recipe `foo` parameter `bar` does not match pattern `a|b`
       ",
     )
     .failure();
@@ -366,7 +397,7 @@ fn pattern_mismatch_variadic() {
     .args(["foo", "BAR", "BAR"])
     .stderr(
       "
-        error: argument `BAR` passed to recipe `foo` parameter `bar` does not match pattern 'BAR BAR'
+        error: argument `BAR` passed to recipe `foo` parameter `bar` does not match pattern `BAR BAR`
       ",
     )
     .failure();
diff --git a/tests/json.rs b/tests/json.rs
index f88a65be..b94ca8de 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -60,7 +60,7 @@ struct Parameter<'a> {
   kind: &'a str,
   long: Option<&'a str>,
   name: &'a str,
-  pattern: Option<&'a str>,
+  pattern: Option<Vec<&'a str>>,
   short: Option<char>,
   value: Option<&'a str>,
 }
@@ -1258,7 +1258,7 @@ fn arg_pattern() {
               "help": null,
               "long": null,
               "name": "bar",
-              "pattern": "BAR",
+              "pattern": ["BAR"],
               "short": null,
               "value": null,
             }
@@ -1267,7 +1267,7 @@ fn arg_pattern() {
           parameters: [Parameter {
             kind: "singular",
             name: "bar",
-            pattern: Some("BAR"),
+            pattern: Some(vec!["BAR"]),
             ..default()
           }]
           .into(),
diff --git a/tests/options.rs b/tests/options.rs
index 613be12e..e9c638cc 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -755,7 +755,7 @@ fn value_expression_is_pattern_checked() {
     )
     .args(["foo", "--bar"])
     .stderr(
-      "error: argument `baz` passed to recipe `foo` parameter `bar` does not match pattern '[0-9]+'\n",
+      "error: argument `baz` passed to recipe `foo` parameter `bar` does not match pattern `[0-9]+`\n",
     )
     .failure();
 }
diff --git a/tests/usage.rs b/tests/usage.rs
index ac7289d5..8b1c77db 100644
--- a/tests/usage.rs
+++ b/tests/usage.rs
@@ -25,16 +25,18 @@ fn usage() {
     .write(
       "bar.just",
       "
+set lists
 [arg('a', short='a')]
 [arg('b', pattern='123|789', help='hello')]
 [arg('d', short='d', long='delightful')]
 [arg('e', short='e', pattern='abc|xyz')]
-[arg('f', long='f', pattern='lucky')]
+[arg('f', long='f', pattern=['lucky', 'dog'])]
 [arg('g', short='g', value='foo')]
 foo a b c='abc' d e f='xyz' g='bar' *h:
 ",
     )
     .args(["--usage", "bar", "foo"])
+    .env("JUST_UNSTABLE", "1")
     .stdout(
       "
         Usage: just bar foo [OPTIONS] b [c] [h...]
@@ -48,7 +50,7 @@ foo a b c='abc' d e f='xyz' g='bar' *h:
           -a a
           -d, --delightful d
           -e e [pattern: 'abc|xyz']
-              --f f [default: 'xyz'] [pattern: 'lucky']
+              --f f [default: 'xyz'] [pattern: 'lucky' | 'dog']
           -g
       ",
     )
```
