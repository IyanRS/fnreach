# Print lists in `--evaluate`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/evaluate.rs b/tests/evaluate.rs
index 9c395d7f..ff495aac 100644
--- a/tests/evaluate.rs
+++ b/tests/evaluate.rs
@@ -16,15 +16,50 @@ fn evaluate() {
       "#,
     )
     .stdout(
-      r#"ab    := "a	b	c"
-bar   := "b	"
-foo   := "a	"
+      r#"ab    := "a\tb\tc"
+bar   := "b\t"
+foo   := "a\t"
 hello := "c"
 "#,
     )
     .success();
 }
 
+#[test]
+fn evaluate_escapes_strings() {
+  Test::new()
+    .arg("--evaluate")
+    .justfile(
+      r#"
+        backslash := "\\"
+        newline := "\n"
+        quote := "\""
+      "#,
+    )
+    .stdout(
+      r#"
+        backslash := "\\"
+        newline   := "\n"
+        quote     := "\""
+      "#,
+    )
+    .success();
+}
+
+#[test]
+fn evaluate_color() {
+  Test::new()
+    .args(["--evaluate", "--color", "always"])
+    .justfile(
+      r#"
+        foo := "a\tb"
+      "#,
+    )
+    .unindent_stdout(false)
+    .stdout("foo := \u{1b}[32m\"a\u{1b}[36m\\t\u{1b}[32mb\"\u{1b}[0m\n")
+    .success();
+}
+
 #[test]
 fn evaluate_empty() {
   Test::new()
diff --git a/tests/lists.rs b/tests/lists.rs
index d37945c8..f3edf013 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -493,3 +493,29 @@ fn joined_arguments_forwarded_to_module_with_lists_setting_are_single_elements()
     .stdout("'baz bob'\n")
     .success();
 }
+
+#[test]
+fn evaluate_prints_lists() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        a := 'foo'
+        b := ['bar']
+        c := ['baz', 'bob']
+        d := []
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("--evaluate")
+    .stdout(
+      r#"
+        a := "foo"
+        b := "bar"
+        c := ["baz", "bob"]
+        d := []
+      "#,
+    )
+    .success();
+}
```
