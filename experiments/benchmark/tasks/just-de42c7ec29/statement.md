# Reject empty alphabet in `choose()` regardless of count

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/functions.rs b/tests/functions.rs
index ac42bf30..77a932c6 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -957,6 +957,23 @@ fn choose_bad_alphabet_empty() {
     .failure();
 }
 
+#[test]
+fn reject_empty_alphabet_when_count_is_zero() {
+  Test::new()
+    .justfile("x := choose('0', '')")
+    .args(["--evaluate"])
+    .stderr(
+      "
+        error: call to function `choose` failed: empty alphabet
+         ——▶ justfile:1:6
+          │
+        1 │ x := choose('0', '')
+          │      ^^^^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn choose_bad_alphabet_repeated() {
   Test::new()
```
