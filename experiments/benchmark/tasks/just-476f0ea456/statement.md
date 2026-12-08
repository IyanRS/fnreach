# Include recipe name in cache entries

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index e4039676..3b3ce509 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -39,7 +39,7 @@ fn cache_attribute_requires_script_recipe() {
 }
 
 #[test]
-fn entry_is_created_with_empty_object() {
+fn entry_is_created_with_recipe_name() {
   let output = Test::new()
     .justfile(
       "
@@ -60,7 +60,10 @@ fn entry_is_created_with_empty_object() {
 
   assert_eq!(entries.len(), 1);
   assert_eq!(entries[0].extension().unwrap(), "json");
-  assert_eq!(fs::read_to_string(&entries[0]).unwrap(), "{}");
+  assert_eq!(
+    fs::read_to_string(&entries[0]).unwrap(),
+    r#"{"recipe":"foo"}"#
+  );
 }
 
 #[test]
```
