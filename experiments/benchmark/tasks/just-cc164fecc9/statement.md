# Allow `[arg(help)]` to be expression

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/arg_attribute.rs b/tests/arg_attribute.rs
index f0530f58..1825a647 100644
--- a/tests/arg_attribute.rs
+++ b/tests/arg_attribute.rs
@@ -434,3 +434,135 @@ fn value_requires_value() {
     )
     .failure();
 }
+
+#[test]
+fn help_cannot_reference_parameter() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', help=bar)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: variable `bar` not defined
+         ——▶ justfile:1:18
+          │
+        1 │ [arg('bar', help=bar)]
+          │                  ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn help_cannot_reference_undefined_variable() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', help=undefined)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:1:18
+          │
+        1 │ [arg('bar', help=undefined)]
+          │                  ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn help_cannot_reference_non_const_variable() {
+  Test::new()
+    .justfile(
+      "
+        bar := `echo BAR`
+        [arg('bar', help=bar)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: cannot access non-const variable `bar` in const context
+         ——▶ justfile:2:18
+          │
+        2 │ [arg('bar', help=bar)]
+          │                  ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn help_may_be_expression() {
+  Test::new()
+    .justfile(
+      "
+        prefix := 'hello '
+        [arg('bar', help=prefix + 'world')]
+        foo bar:
+      ",
+    )
+    .args(["--usage", "foo"])
+    .stdout(
+      "
+        Usage: just foo bar
+
+        Arguments:
+          bar hello world
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn help_list_is_joined() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        [arg('bar', help=['hello', 'world'])]
+        foo bar:
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--usage", "foo"])
+    .stdout(
+      "
+        Usage: just foo bar
+
+        Arguments:
+          bar hello world
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn help_empty_list_is_no_help() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        [arg('bar', help=[])]
+        foo bar:
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--usage", "foo"])
+    .stdout(
+      "
+        Usage: just foo bar
+
+        Arguments:
+          bar
+      ",
+    )
+    .success();
+}
diff --git a/tests/format.rs b/tests/format.rs
index 063ebcfb..f318e40b 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1723,6 +1723,25 @@ fn arg_attribute_help() {
     .success();
 }
 
+#[test]
+fn arg_attribute_help_expression() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', help='f' + 'oo')]
+        @foo bar:
+      ",
+    )
+    .arg("--dump")
+    .stdout(
+      "
+        [arg('bar', help='f' + 'oo')]
+        @foo bar:
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn arg_attribute_flag() {
   Test::new()
```
