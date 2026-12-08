# Do not export empty lists

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lists.rs b/tests/lists.rs
index a009c791..e882c4aa 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -692,11 +692,11 @@ fn env_attribute_empty_list_leaves_variable_unset() {
 
         [env('FOO', [])]
         foo:
-          @echo "[${FOO-unset}]"
+          @echo "${FOO-unset}"
       "#,
     )
     .env("JUST_UNSTABLE", "1")
-    .stdout("[unset]\n")
+    .stdout("unset\n")
     .success();
 }
 
@@ -717,6 +717,77 @@ fn env_attribute_empty_string_sets_variable() {
     .success();
 }
 
+#[test]
+fn empty_list_export_leaves_variable_unset() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        export FOO := []
+
+        foo:
+          @echo "${FOO-unset}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("unset\n")
+    .success();
+}
+
+#[test]
+fn non_empty_list_export_sets_variable() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        export FOO := ['bar', 'baz']
+
+        foo:
+          @echo "$FOO"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("bar baz\n")
+    .success();
+}
+
+#[test]
+fn empty_list_exported_parameter_leaves_variable_unset() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo $bar=[]:
+          @echo "${bar-unset}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("unset\n")
+    .success();
+}
+
+#[test]
+fn empty_list_set_export_leaves_variable_unset() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+        set export
+
+        FOO := []
+
+        foo:
+          @echo "${FOO-unset}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stdout("unset\n")
+    .success();
+}
+
 #[test]
 fn list_in_env_attribute_name_points_at_attribute_name() {
   Test::new()
```
