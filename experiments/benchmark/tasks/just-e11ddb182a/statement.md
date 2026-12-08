# Remove on-demand assignment evaluation

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 2a30cb4e..25366218 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -288,6 +288,27 @@ fn doc_attribute_may_be_expression() {
     .success();
 }
 
+#[test]
+fn doc_attribute_may_reference_variable_transitively() {
+  Test::new()
+    .justfile(
+      "
+        a := b
+        b := 'bar'
+        [doc(a)]
+        foo:
+      ",
+    )
+    .args(["--list"])
+    .stdout(
+      "
+        Available recipes:
+            foo # bar
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn doc_attribute_list_is_joined() {
   Test::new()
diff --git a/tests/lazy.rs b/tests/lazy.rs
index 4a49a5dd..0b57f453 100644
--- a/tests/lazy.rs
+++ b/tests/lazy.rs
@@ -338,6 +338,58 @@ fn assignment_with_set_export_is_evaluated() {
     .success();
 }
 
+#[test]
+fn unconditionally_evaluated_assignment_dependencies_are_evaluated() {
+  Test::new()
+    .justfile(
+      "
+        set lazy
+
+        x := 'bar'
+        export e := x
+
+        foo:
+          @echo $e
+      ",
+    )
+    .arg("foo")
+    .stdout("bar\n")
+    .success();
+
+  Test::new()
+    .justfile(
+      "
+        set lazy
+
+        x := 'bar'
+        eager e := x
+
+        foo:
+          @echo baz
+      ",
+    )
+    .arg("foo")
+    .stdout("baz\n")
+    .success();
+
+  Test::new()
+    .justfile(
+      "
+        set lazy
+        set export
+
+        x := 'bar'
+        e := x
+
+        foo:
+          @echo $e
+      ",
+    )
+    .arg("foo")
+    .stdout("bar\n")
+    .success();
+}
+
 #[test]
 fn overridden_assignment_dependencies_are_not_evaluated() {
   Test::new()
```
