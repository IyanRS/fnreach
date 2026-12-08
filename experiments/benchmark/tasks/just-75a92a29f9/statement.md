# Default `[arg(short)]` to first character of parameter name

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/arg_attribute.rs b/tests/arg_attribute.rs
index 70707e54..70658524 100644
--- a/tests/arg_attribute.rs
+++ b/tests/arg_attribute.rs
@@ -424,27 +424,6 @@ fn pattern_requires_value() {
     .failure();
 }
 
-#[test]
-fn short_requires_value() {
-  Test::new()
-    .justfile(
-      "
-        [arg('bar', short)]
-        foo bar:
-      ",
-    )
-    .stderr(
-      "
-        error: attribute key `short` requires value
-         ——▶ justfile:1:13
-          │
-        1 │ [arg('bar', short)]
-          │             ^^^^^
-      ",
-    )
-    .failure();
-}
-
 #[test]
 fn value_requires_value() {
   Test::new()
diff --git a/tests/format.rs b/tests/format.rs
index f318e40b..e85f32de 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1647,6 +1647,25 @@ fn arg_attribute_long_bare() {
     .success();
 }
 
+#[test]
+fn arg_attribute_short_bare() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', short)]
+        @foo bar:
+      ",
+    )
+    .arg("--dump")
+    .stdout(
+      "
+        [arg('bar', short)]
+        @foo bar:
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn arg_attribute_pattern() {
   Test::new()
diff --git a/tests/options.rs b/tests/options.rs
index e9c638cc..fed120b9 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -111,6 +111,21 @@ fn parameters_may_be_passed_with_short_options() {
     .success();
 }
 
+#[test]
+fn short_option_defaults_to_first_character_of_parameter_name() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', short)]
+        @foo bar:
+          echo bar={{bar}}
+      ",
+    )
+    .args(["foo", "-b", "baz"])
+    .stdout("bar=baz\n")
+    .success();
+}
+
 const LONG_SHORT: &str = "
   [arg('bar', long='bar', short='b')]
   @foo bar:
@@ -186,21 +201,18 @@ fn defaulted_duplicate_long_option() {
   Test::new()
     .justfile(
       "
-        [arg(
-          'aaa',
-          long='bar'
-        )]
-        [arg(      'bar', long)]
+        [arg('aaa', long='bar')]
+        [arg('bar', long)]
         foo aaa bar:
       ",
     )
     .stderr(
       "
         error: recipe `foo` defines option `--bar` multiple times
-         ——▶ justfile:5:19
+         ——▶ justfile:1:18
           │
-        5 │ [arg(      'bar', long)]
-          │                   ^^^^
+        1 │ [arg('aaa', long='bar')]
+          │                  ^^^^^
       ",
     )
     .failure();
@@ -228,6 +240,49 @@ fn duplicate_short_option_attributes_are_forbidden() {
     .failure();
 }
 
+#[test]
+fn defaulted_duplicate_short_option() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', short='b')]
+        [arg('baz', short)]
+        foo bar baz:
+      ",
+    )
+    .stderr(
+      "
+        error: recipe `foo` defines option `-b` multiple times
+         ——▶ justfile:2:13
+          │
+        2 │ [arg('baz', short)]
+          │             ^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn defaulted_short_option_with_empty_argument_name() {
+  Test::new()
+    .justfile(
+      "
+        [arg('', short)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: argument attribute for undefined argument ``
+         ——▶ justfile:1:6
+          │
+        1 │ [arg('', short)]
+          │      ^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn variadics_with_long_options_are_forbidden() {
   Test::new()
```
