# Allow defaulted option before required positional parameter

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/options.rs b/tests/options.rs
index f4a200f5..97b823ca 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -1396,3 +1396,18 @@ fn long_option_may_not_start_with_dash() {
     )
     .failure();
 }
+
+#[test]
+fn defaulted_option_may_precede_required_positional() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long)]
+        @foo bar='baz' qux:
+          echo bar={{ bar }} qux={{ qux }}
+      ",
+    )
+    .args(["foo", "hello"])
+    .stdout("bar=baz qux=hello\n")
+    .success();
+}
```
