# Consolidate attribute display

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index 877a24ea..bf6bff89 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1225,6 +1225,26 @@ fn private_variable() {
   );
 }
 
+#[test]
+fn private_alias() {
+  assert_dump(
+    "
+        [private]
+        alias f := foo
+
+        foo:
+            echo foo
+      ",
+    "
+        [private]
+        alias f := foo
+
+        foo:
+            echo foo
+      ",
+  );
+}
+
 #[test]
 fn module_groups_are_preserved() {
   Test::new()
@@ -1239,14 +1259,34 @@ fn module_groups_are_preserved() {
     .arg("--dump")
     .stdout(
       r#"
-        [group: 'bar']
-        [group: "baz"]
+        [group('bar')]
+        [group("baz")]
         mod foo
       "#,
     )
     .success();
 }
 
+#[test]
+fn module_private_is_preserved() {
+  Test::new()
+    .justfile(
+      "
+        [private]
+        mod foo
+      ",
+    )
+    .write("foo.just", "")
+    .arg("--dump")
+    .stdout(
+      "
+        [private]
+        mod foo
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn module_docs_are_preserved() {
   Test::new()
```
