# Make `[env]` work with lists

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lists.rs b/tests/lists.rs
index 3bdf03e9..bb8e9511 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -503,3 +503,54 @@ fn confirm_prompt_space_joins_lists() {
     .stdin("y")
     .success();
 }
+
+#[test]
+fn env_attribute_value_space_joins_lists() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [env('FOO', ['bar', 'baz'])]
+        foo:
+          @echo $FOO
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar baz\n")
+    .success();
+}
+
+#[test]
+fn env_attribute_empty_list_leaves_variable_unset() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        [env('FOO', [])]
+        foo:
+          @echo "[${FOO-unset}]"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("[unset]\n")
+    .success();
+}
+
+#[test]
+fn env_attribute_empty_string_sets_variable() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        [env('FOO', [''])]
+        foo:
+          @echo "[${FOO-unset}]"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("[]\n")
+    .success();
+}
```
