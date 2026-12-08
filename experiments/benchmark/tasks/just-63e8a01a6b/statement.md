# List aliases for recipes in other modules

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/misc.rs b/tests/misc.rs
index af8a69f8..d868a76a 100644
--- a/tests/misc.rs
+++ b/tests/misc.rs
@@ -2683,3 +2683,63 @@ leading whitespace may consist of tabs or spaces, but not both
     )
     .failure();
 }
+
+#[test]
+fn alias_listing_cross_module() {
+  Test::new()
+    .arg("--list")
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo::bar
+      ",
+    )
+    .write(
+      "foo.just",
+      "
+        bar:
+          @echo bar
+      ",
+    )
+    .stdout(
+      "
+        Available recipes:
+            f       # alias for `foo::bar`
+            foo ...
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn alias_listing_cross_module_does_not_annotate_same_named_recipe() {
+  Test::new()
+    .arg("--list")
+    .justfile(
+      "
+        mod foo
+
+        alias f := foo::bar
+
+        bar:
+          @echo root
+      ",
+    )
+    .write(
+      "foo.just",
+      "
+        bar:
+          @echo bar
+      ",
+    )
+    .stdout(
+      "
+        Available recipes:
+            bar
+            f       # alias for `foo::bar`
+            foo ...
+      ",
+    )
+    .success();
+}
```
