# Allow variadic parameters to be options

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/arg_attribute.rs b/tests/arg_attribute.rs
index 70658524..e389a43c 100644
--- a/tests/arg_attribute.rs
+++ b/tests/arg_attribute.rs
@@ -403,6 +403,24 @@ fn pattern_mismatch_variadic() {
     .failure();
 }
 
+#[test]
+fn pattern_mismatch_repeatable_option() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long='bar', pattern='BAR')]
+        foo +bar:
+      ",
+    )
+    .args(["foo", "--bar", "BAR", "--bar", "BAZ"])
+    .stderr(
+      "
+        error: argument `BAZ` passed to recipe `foo` parameter `bar` does not match pattern `BAR`
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn pattern_requires_value() {
   Test::new()
diff --git a/tests/options.rs b/tests/options.rs
index 9889ce1c..14943193 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -284,45 +284,66 @@ fn defaulted_short_option_with_empty_argument_name() {
 }
 
 #[test]
-fn variadics_with_long_options_are_forbidden() {
+fn plus_variadic_long_option_is_repeatable() {
   Test::new()
     .justfile(
       "
         [arg('bar', long='bar')]
-        foo +bar:
+        @foo +bar:
+          echo bar={{bar}}
       ",
     )
-    .stderr(
+    .args(["foo", "--bar", "a", "--bar", "b"])
+    .stdout("bar=a b\n")
+    .success();
+}
+
+#[test]
+fn star_variadic_option_may_be_omitted() {
+  Test::new()
+    .justfile(
       "
-        error: variadic parameters may not be options
-         ——▶ justfile:2:6
-          │
-        2 │ foo +bar:
-          │      ^^^
+        [arg('bar', long='bar')]
+        @foo *bar:
+          echo bar={{bar}}
       ",
     )
-    .failure();
+    .arg("foo")
+    .stdout("bar=\n")
+    .success();
 }
 
 #[test]
-fn variadics_with_short_options_are_forbidden() {
+fn plus_variadic_option_requires_one_argument() {
   Test::new()
     .justfile(
       "
-        [arg('bar', short='b')]
-        foo +bar:
+        [arg('bar', long='bar')]
+        @foo +bar:
+          echo bar={{bar}}
       ",
     )
-    .stderr(
+    .arg("foo")
+    .stderr("error: recipe `foo` requires option `--bar`\n")
+    .failure();
+}
+
+#[test]
+fn variadic_option_collects_a_list() {
+  Test::new()
+    .justfile(
       "
-        error: variadic parameters may not be options
-         ——▶ justfile:2:6
-          │
-        2 │ foo +bar:
-          │      ^^^
+        set lists
+
+        [arg('bar', long='bar')]
+        @foo +bar:
+          echo bar='{{ show(bar) }}'
       ",
     )
-    .failure();
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "--bar", "a", "--bar", "b"])
+    .stdout("bar=[\"a\", \"b\"]\n")
+    .success();
 }
 
 #[test]
```
