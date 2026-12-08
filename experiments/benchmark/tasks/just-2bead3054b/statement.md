# Join lists in `assert()` and `[confirm]` messages

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lists.rs b/tests/lists.rs
index b0a69903..3bdf03e9 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -460,3 +460,46 @@ fn string_in_list_context_error() {
     )
     .failure();
 }
+
+#[test]
+fn assert_message_space_joins_lists() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        foo:
+          {{ assert('a' != 'a', ['foo', 'bar']) }}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr(
+      "
+        error: assert failed: foo bar
+         ——▶ justfile:4:6
+          │
+        4 │   {{ assert('a' != 'a', ['foo', 'bar']) }}
+          │      ^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn confirm_prompt_space_joins_lists() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [confirm(['foo', 'bar'])]
+        @foo:
+          echo FOO
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .stderr("foo bar ")
+    .stdout("FOO\n")
+    .stdin("y")
+    .success();
+}
```
