# Make `set ignore-comments` only apply to shell recipes

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/ignore_comments.rs b/tests/ignore_comments.rs
index 6d45cced..83ef964d 100644
--- a/tests/ignore_comments.rs
+++ b/tests/ignore_comments.rs
@@ -133,3 +133,77 @@ fn comments_still_must_be_parsable_when_ignored() {
     )
     .failure();
 }
+
+#[test]
+fn ignore_comments_evaluates_comments_in_scripts() {
+  Test::new()
+    .justfile(
+      "
+        set ignore-comments
+
+        foo:
+          #!/bin/sh
+          # {{ undefined }}
+          echo ok
+      ",
+    )
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:5:8
+          │
+        5 │   # {{ undefined }}
+          │        ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn ignore_comments_evaluates_comments_in_default_script_recipes() {
+  Test::new()
+    .justfile(
+      "
+        set default-script
+        set ignore-comments
+
+        foo:
+          # {{ undefined }}
+          echo ok
+      ",
+    )
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:5:8
+          │
+        5 │   # {{ undefined }}
+          │        ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn ignore_comments_evaluates_comments_on_continuation_lines() {
+  Test::new()
+    .justfile(
+      "
+        set ignore-comments
+
+        foo:
+          @echo a \\
+          # {{ undefined }}
+      ",
+    )
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:5:8
+          │
+        5 │   # {{ undefined }}
+          │        ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
```
