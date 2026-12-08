# Add `just_version()` function

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/functions.rs b/tests/functions.rs
index 70766ee0..e9277506 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -1040,6 +1040,11 @@ fn just_pid() {
   assert_eq!(stdout.parse::<u32>().unwrap(), pid);
 }
 
+#[test]
+fn just_version() {
+  assert_eval_eq("just_version()", env!("CARGO_PKG_VERSION"));
+}
+
 #[test]
 fn shell_no_argument() {
   Test::new()
```
