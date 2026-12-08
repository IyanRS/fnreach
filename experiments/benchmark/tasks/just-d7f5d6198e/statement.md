# Add tokens to `[env]` and `[working-directory]` string context errors

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lists.rs b/tests/lists.rs
index e604d548..f0b71ec4 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -555,6 +555,60 @@ fn env_attribute_empty_string_sets_variable() {
     .success();
 }
 
+#[test]
+fn list_in_env_attribute_name_points_at_attribute_name() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [env(['FOO', 'BAR'], 'baz')]
+        foo:
+          @echo hi
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr(
+      r#"
+        error: list value ["FOO", "BAR"] used as `env` attribute name
+        the ideal behavior of lists in many contexts is undecided
+        see https://github.com/casey/just#lists
+         ——▶ justfile:3:2
+          │
+        3 │ [env(['FOO', 'BAR'], 'baz')]
+          │  ^^^
+      "#,
+    )
+    .failure();
+}
+
+#[test]
+fn list_in_working_directory_attribute_points_at_attribute_name() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [working-directory(['foo', 'bar'])]
+        baz:
+          @echo hi
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr(
+      r#"
+        error: list value ["foo", "bar"] used as a `[working-directory]` attribute
+        the ideal behavior of lists in many contexts is undecided
+        see https://github.com/casey/just#lists
+         ——▶ justfile:3:2
+          │
+        3 │ [working-directory(['foo', 'bar'])]
+          │  ^^^^^^^^^^^^^^^^^
+      "#,
+    )
+    .failure();
+}
+
 #[test]
 fn interpreter_settings_flatten_lists() {
   Test::new()
```
