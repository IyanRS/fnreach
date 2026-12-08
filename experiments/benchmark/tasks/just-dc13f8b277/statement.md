# Preserve trailing comments on recipes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index 0b627867..5adb188e 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1848,14 +1848,14 @@ fn trailing_comment_does_not_become_doc_comment() {
 }
 
 #[test]
-fn trailing_comment_recipe_with_body_is_stripped() {
+fn trailing_comment_recipe_with_body() {
   assert_dump(
     "
         foo: # bar
           echo baz
       ",
     "
-        foo:
+        foo: # bar
             echo baz
       ",
   );
@@ -1874,7 +1874,7 @@ fn trailing_comment_export() {
 }
 
 #[test]
-fn trailing_comment_recipe_with_dependencies_and_body_is_stripped() {
+fn trailing_comment_recipe_with_dependencies_and_body() {
   assert_dump(
     "
         foo: bar # baz
@@ -1883,7 +1883,7 @@ fn trailing_comment_recipe_with_dependencies_and_body_is_stripped() {
         bar:
       ",
     "
-        foo: bar
+        foo: bar # baz
             echo qux
 
         bar:
```
