# Dump unexports in alphabetical order

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/json.rs b/tests/json.rs
index 84c33ec4..3270f0c7 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -1574,3 +1574,25 @@ fn arg_help() {
     },
   );
 }
+
+#[test]
+fn json_dump_unexports_order_is_nondeterministic() {
+  Test::new()
+    .justfile(
+      "
+        unexport a
+        unexport b
+        unexport c
+        unexport d
+        unexport e
+        unexport f
+        unexport g
+        unexport h
+        unexport i
+        unexport j
+      ",
+    )
+    .args(["--dump", "--dump-format", "json"])
+    .stdout_regex(r#".*"unexports":\["a","b","c","d","e","f","g","h","i","j"\].*"#)
+    .success();
+}
```
