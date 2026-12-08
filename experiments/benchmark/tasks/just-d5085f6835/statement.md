# Recipes with `[arg(min)]` greater than zero cannot be default

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/arg_attribute.rs b/tests/arg_attribute.rs
index 95722478..734bc750 100644
--- a/tests/arg_attribute.rs
+++ b/tests/arg_attribute.rs
@@ -912,6 +912,25 @@ fn star_variadic_without_arguments_below_min_is_an_error() {
     .failure();
 }
 
+#[test]
+fn star_variadic_with_min_cannot_be_default_recipe() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', min='1')]
+        foo *bar:
+          @echo {{ bar }}
+      ",
+    )
+    .unstable()
+    .stderr(
+      "error: recipe `foo` cannot be used as default recipe since it requires at least 1 argument\n",
+    )
+    .failure();
+}
+
 #[test]
 fn default_satisfying_min_is_accepted() {
   Test::new()
```
