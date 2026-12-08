# Join lists in interpolations

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lists.rs b/tests/lists.rs
index 6b1e0fb1..b0a69903 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -91,7 +91,7 @@ fn append_does_not_split_single_strings_with_lists_setting() {
 }
 
 #[test]
-fn interpolating_a_list_is_an_error() {
+fn recipe_interpolations_space_join_lists() {
   Test::new()
     .justfile(
       "
@@ -103,19 +103,13 @@ fn interpolating_a_list_is_an_error() {
     )
     .env("JUST_UNSTABLE", "1")
     .args(["foo", "bar", "baz"])
-    .stderr(
-      r#"
-        error: list value ["bar", "baz"] used in interpolation
-        the ideal behavior of lists in many contexts is undecided
-        see https://github.com/casey/just#lists
-        note that the source location of this error may be inaccurate
-         ——▶ justfile:4:12
-          │
-        4 │   @echo {{ args }}
-          │            ^^^^
-      "#,
-    )
-    .failure();
+    .stdout("bar baz\n")
+    .success();
+}
+
+#[test]
+fn fstring_interpolations_space_join_lists() {
+  assert_list_eq(r#"f"{{['bar', 'baz']}}""#, r#""bar baz""#);
 }
 
 #[test]
@@ -438,3 +432,31 @@ fn evaluate_prints_lists() {
     )
     .success();
 }
+
+#[test]
+fn string_in_list_context_error() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo *args:
+          @echo {{ args + 'foo'}}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "bar", "baz"])
+    .stderr(
+      r#"
+        error: list value ["bar", "baz"] used as `+` operand
+        the ideal behavior of lists in many contexts is undecided
+        see https://github.com/casey/just#lists
+        note that the source location of this error may be inaccurate
+         ——▶ justfile:4:12
+          │
+        4 │   @echo {{ args + 'foo'}}
+          │            ^^^^
+      "#,
+    )
+    .failure();
+}
```
