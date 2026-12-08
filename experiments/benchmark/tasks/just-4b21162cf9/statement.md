# Don't deduplicate ASTs

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/overrides.rs b/tests/overrides.rs
index 9e495e52..7e3f51f1 100644
--- a/tests/overrides.rs
+++ b/tests/overrides.rs
@@ -268,3 +268,93 @@ fn submodule_override_not_evaluated() {
     .stdout("b\n")
     .success();
 }
+
+#[test]
+fn overrides_of_modules_sharing_a_source_file() {
+  Test::new()
+    .write(
+      "shared.just",
+      "
+        x := 'foo'
+        show:
+         @echo x={{x}}
+      ",
+    )
+    .justfile(
+      "
+        mod a 'shared.just'
+
+        mod b 'shared.just'
+      ",
+    )
+    .args(["--set", "a::x", "bar", "a::show", "b::show"])
+    .stdout(
+      "
+        x=bar
+        x=foo
+      ",
+    )
+    .success();
+
+  Test::new()
+    .write(
+      "shared.just",
+      "
+        x := 'foo'
+        show:
+         @echo x={{x}}
+      ",
+    )
+    .justfile(
+      "
+        mod a 'shared.just'
+
+        mod b 'shared.just'
+      ",
+    )
+    .args(["--set", "b::x", "bar", "a::show", "b::show"])
+    .stdout(
+      "
+        x=foo
+        x=bar
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn overrides_of_import_shared_across_modules() {
+  Test::new()
+    .write("common.just", "x := 'foo'")
+    .write(
+      "a.just",
+      "
+        import 'common.just'
+        show:
+         @echo x={{x}}
+      ",
+    )
+    .write(
+      "b.just",
+      "
+        import 'common.just'
+        show:
+         @echo x={{x}}
+      ",
+    )
+    .justfile(
+      "
+        mod a 'a.just'
+
+        mod b 'b.just'
+      ",
+    )
+    .args(["--set", "a::x", "bar", "a::show", "b::show"])
+    .stdout(
+      "
+        x=bar
+        x=foo
+      ",
+    )
+    .success();
+}
```
