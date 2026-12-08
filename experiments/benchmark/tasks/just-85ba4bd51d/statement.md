# Accept markdown justfiles found by name

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/markdown.rs b/tests/markdown.rs
index 573c1d79..78bfccf0 100644
--- a/tests/markdown.rs
+++ b/tests/markdown.rs
@@ -193,3 +193,20 @@ fn init_error() {
     .stderr_regex("error: justfile `.*foo.md` already exists\n")
     .failure();
 }
+
+#[test]
+fn justfile_found_by_name_is_tangled() {
+  Test::new()
+    .write(
+      "foo.md",
+      "
+        ```just
+        @foo:
+         echo bar
+        ```
+      ",
+    )
+    .args(["--justfile-name", "foo.md", "foo"])
+    .stdout("bar\n")
+    .success();
+}
```
