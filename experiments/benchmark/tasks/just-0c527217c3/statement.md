# Improve invalid shell recipe attribute error message

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 9cc8c18b..c111208c 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -294,7 +294,7 @@ fn extension_on_shell_error() {
     )
     .stderr(
       "
-        error: recipe `baz` has invalid attribute `extension`
+        error: shell recipe `baz` has script recipe attribute `extension`
          ——▶ justfile:2:1
           │
         2 │ baz:
diff --git a/tests/cache.rs b/tests/cache.rs
index 3b3ce509..f8353c24 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -28,7 +28,7 @@ fn cache_attribute_requires_script_recipe() {
     .env("JUST_UNSTABLE", "1")
     .stderr(
       "
-        error: recipe `foo` has invalid attribute `cache`
+        error: shell recipe `foo` has script recipe attribute `cache`
          ——▶ justfile:2:1
           │
         2 │ foo:
```
