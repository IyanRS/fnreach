# Move doc comments above long recipe signatures in `--list`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/list.rs b/tests/list.rs
index 7a2f22f8..b7c445ea 100644
--- a/tests/list.rs
+++ b/tests/list.rs
@@ -537,3 +537,23 @@ fn positional_and_option_parameters_in_signature() {
     )
     .success();
 }
+
+#[test]
+fn doc_above_wide_signature() {
+  Test::new()
+    .justfile(
+      r#"
+        # comment
+        foo bar="..................................................":
+      "#,
+    )
+    .arg("--list")
+    .stdout(
+      r#"
+        Available recipes:
+            # comment
+            foo bar=".................................................."
+      "#,
+    )
+    .success();
+}
diff --git a/tests/misc.rs b/tests/misc.rs
index 26a1dfee..a072a882 100644
--- a/tests/misc.rs
+++ b/tests/misc.rs
@@ -1071,7 +1071,8 @@ fn list_alignment_long() {
       r#"
         Available recipes:
             hello a b='B	' c='C' # this does a thing
-            this-recipe-is-very-very-very-very-very-very-very-very-important Z="\t z" # something else
+            # something else
+            this-recipe-is-very-very-very-very-very-very-very-very-important Z="\t z"
             x a b='B	' c='C'     # this does another thing
       "#,
     )
```
