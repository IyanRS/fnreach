# Allow `[arg]` `value` to be expression

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index 1b473872..776c70fb 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1735,6 +1735,29 @@ fn arg_attribute_flag() {
     .success();
 }
 
+#[test]
+fn arg_attribute_value() {
+  Test::new()
+    .justfile(
+      "
+        BAZ := 'baz'
+
+        [arg('bar', long='bar', value=BAZ + env('FOO', 'foo'))]
+        @foo bar:
+      ",
+    )
+    .arg("--dump")
+    .stdout(
+      "
+        BAZ := 'baz'
+
+        [arg('bar', long='bar', value=BAZ + env('FOO', 'foo'))]
+        @foo bar:
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn missing_import_file() {
   Test::new()
diff --git a/tests/json.rs b/tests/json.rs
index 7e300abf..70b11a74 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -1334,7 +1334,6 @@ fn arg_flag() {
             kind: "singular",
             long: Some("bar"),
             name: "bar",
-            value: Some("true"),
             ..default()
           }]
           .into(),
diff --git a/tests/options.rs b/tests/options.rs
index 15e04362..613be12e 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -681,6 +681,102 @@ fn value_requires_long_or_short() {
     .failure();
 }
 
+#[test]
+fn value_may_be_an_expression() {
+  Test::new()
+    .justfile(
+      "
+        BAZ := 'baz'
+
+        [arg('bar', long='bar', value=bob + BAZ)]
+        @foo bob bar:
+          echo {{ bar }}
+      ",
+    )
+    .args(["foo", "hello", "--bar"])
+    .stdout("hellobaz\n")
+    .success();
+}
+
+#[test]
+fn value_expression_evaluation_may_fail() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long='bar', value=env('FOO'))]
+        @foo bar:
+          echo bar={{bar}}
+      ",
+    )
+    .args(["foo", "--bar"])
+    .stderr(
+      "
+        error: call to function `env` failed: environment variable `FOO` not present
+         ——▶ justfile:1:31
+          │
+        1 │ [arg('bar', long='bar', value=env('FOO'))]
+          │                               ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn value_with_undefined_variable_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long='bar', value=BAZ)]
+        @foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: variable `BAZ` not defined
+         ——▶ justfile:1:31
+          │
+        1 │ [arg('bar', long='bar', value=BAZ)]
+          │                               ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn value_expression_is_pattern_checked() {
+  Test::new()
+    .justfile(
+      "
+        BAZ := 'baz'
+
+        [arg('bar', long='bar', value=BAZ, pattern='[0-9]+')]
+        @foo bar:
+      ",
+    )
+    .args(["foo", "--bar"])
+    .stderr(
+      "error: argument `baz` passed to recipe `foo` parameter `bar` does not match pattern '[0-9]+'\n",
+    )
+    .failure();
+}
+
+#[test]
+fn value_omitted_uses_default() {
+  Test::new()
+    .justfile(
+      "
+        BAZ := 'baz'
+
+        [arg('bar', long='bar', value=BAZ)]
+        @foo bar='qux':
+          echo bar={{bar}}
+      ",
+    )
+    .args(["foo"])
+    .stdout("bar=qux\n")
+    .success();
+}
+
 #[test]
 fn options_arg_passed_as_positional_arguments() {
   Test::new()
@@ -809,10 +905,10 @@ fn flag_takes_no_value() {
     .stderr(
       "
         error: `flag` attribute for argument `bar` takes no value
-         ——▶ justfile:1:24
+         ——▶ justfile:1:19
           │
         1 │ [arg('bar', long, flag='baz')]
-          │                        ^^^^^
+          │                   ^^^^
       ",
     )
     .failure();
```
