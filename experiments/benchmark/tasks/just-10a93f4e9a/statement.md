# Don't resolve submodule variables to parent module variables

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/modules.rs b/tests/modules.rs
index 344d9c1a..9d228d61 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -2056,3 +2056,56 @@ fn trailing_separator_not_last_argument() {
     .stderr("error: justfile does not contain recipe `foo::`\n")
     .failure();
 }
+
+#[test]
+fn submodule_assignments_are_not_shadowed_by_parent_variables() {
+  Test::new()
+    .justfile(
+      "
+        x := 'parent'
+
+        mod sub
+      ",
+    )
+    .write(
+      "sub.just",
+      "
+        a := x
+        x := 'sub'
+
+        foo:
+            @echo {{ a }} {{ x }}
+      ",
+    )
+    .arg("sub::foo")
+    .stdout("sub sub\n")
+    .success();
+}
+
+#[test]
+fn submodule_function_bodies_are_not_shadowed_by_parent_variables() {
+  Test::new()
+    .justfile(
+      "
+        x := 'parent'
+
+        mod sub
+      ",
+    )
+    .write(
+      "sub.just",
+      "
+        set unstable
+
+        a := f()
+        f() := x
+        x := 'sub'
+
+        foo:
+            @echo {{ a }} {{ f() }}
+      ",
+    )
+    .arg("sub::foo")
+    .stdout("sub sub\n")
+    .success();
+}
```
