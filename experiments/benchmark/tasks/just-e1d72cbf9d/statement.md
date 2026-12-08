# Add `[arg(max)]`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/arg_attribute.rs b/tests/arg_attribute.rs
index cc962f0f..5d17b9a7 100644
--- a/tests/arg_attribute.rs
+++ b/tests/arg_attribute.rs
@@ -594,3 +594,242 @@ fn help_empty_list_is_no_help() {
     )
     .success();
 }
+
+#[test]
+fn variadic_arguments_up_to_max_are_accepted() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', max='2')]
+        @foo +bar:
+          echo bar='{{ show(bar) }}'
+      ",
+    )
+    .unstable()
+    .args(["foo", "a", "b"])
+    .stdout(
+      r#"
+        bar=["a", "b"]
+      "#,
+    )
+    .success();
+}
+
+#[test]
+fn multiple_arguments_up_to_max_are_accepted() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, multiple, max='2')]
+        @foo +bar:
+          echo bar='{{ show(bar) }}'
+      ",
+    )
+    .unstable()
+    .args(["foo", "--bar=a", "--bar=b"])
+    .stdout(
+      r#"
+        bar=["a", "b"]
+      "#,
+    )
+    .success();
+}
+
+#[test]
+fn variadic_arguments_exceeding_max_are_an_error() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', max='2')]
+        foo +bar:
+      ",
+    )
+    .unstable()
+    .args(["foo", "a", "b", "c"])
+    .stderr("error: recipe `foo` parameter `bar` got 3 values but takes at most 2\n")
+    .failure();
+}
+
+#[test]
+fn max_zero_rejects_all_elements() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', max='0')]
+        foo *bar:
+      ",
+    )
+    .unstable()
+    .args(["foo", "a"])
+    .stderr("error: recipe `foo` parameter `bar` got 1 value but takes at most 0\n")
+    .failure();
+}
+
+#[test]
+fn max_requires_multiple_or_variadic() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', max='2')]
+        foo bar:
+      ",
+    )
+    .unstable()
+    .stderr(
+      "
+        error: argument attribute `max` only valid with `multiple` or a variadic parameter
+         ——▶ justfile:3:13
+          │
+        3 │ [arg('bar', max='2')]
+          │             ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn max_requires_value() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', max)]
+        foo +bar:
+      ",
+    )
+    .unstable()
+    .stderr(
+      "
+        error: attribute key `max` requires value
+         ——▶ justfile:3:13
+          │
+        3 │ [arg('bar', max)]
+          │             ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn max_value_must_be_string_literal() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', max=('2'))]
+        foo +bar:
+      ",
+    )
+    .unstable()
+    .stderr(
+      "
+        error: attribute `arg` arguments must be string literals
+         ——▶ justfile:3:13
+          │
+        3 │ [arg('bar', max=('2'))]
+          │             ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn invalid_max_value_error() {
+  #[track_caller]
+  fn case(value: &str) {
+    Test::new()
+      .justfile(format!("[arg('bar', max='{value}')]\nfoo +bar:"))
+      .stderr(format!(
+        "
+          error: invalid `max` value `{value}`
+           ——▶ justfile:1:17
+            │
+          1 │ [arg('bar', max='{value}')]
+            │                 {caret}
+        ",
+        caret = "^".repeat(value.len() + 2),
+      ))
+      .failure();
+  }
+
+  case("x");
+  case("+1");
+  case("01");
+  case("1 ");
+}
+
+#[test]
+fn max_overflow_error() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', max='18446744073709551616')]
+        foo +bar:
+      ",
+    )
+    .stderr(
+      "
+        error: invalid `max` value `18446744073709551616`: number too large to fit in target type
+         ——▶ justfile:1:17
+          │
+        1 │ [arg('bar', max='18446744073709551616')]
+          │                 ^^^^^^^^^^^^^^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn dependency_list_argument_exceeding_max_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', max='2')]
+        foo +bar:
+
+        baz: (foo ['a', 'b', 'c'])
+      ",
+    )
+    .unstable()
+    .args(["baz"])
+    .stderr("error: recipe `foo` parameter `bar` got 3 values but takes at most 2\n")
+    .failure();
+}
+
+#[test]
+fn dump_max() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', max='2')]
+        foo +bar:
+      ",
+    )
+    .unstable()
+    .arg("--dump")
+    .stdout(
+      "
+        set lists
+
+        [arg('bar', max='2')]
+        foo +bar:
+      ",
+    )
+    .success();
+}
diff --git a/tests/json.rs b/tests/json.rs
index bfe3449e..e2fcf9ae 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -59,6 +59,7 @@ struct Parameter<'a> {
   help: Option<&'a str>,
   kind: &'a str,
   long: Option<&'a str>,
+  max: Option<u64>,
   name: &'a str,
   pattern: Option<Vec<&'a str>>,
   short: Option<char>,
@@ -1291,6 +1292,7 @@ fn arg_pattern() {
             "arg": {
               "help": null,
               "long": null,
+              "max": null,
               "name": "bar",
               "pattern": ["BAR"],
               "short": null,
@@ -1329,6 +1331,7 @@ fn arg_long() {
             "arg": {
               "help": null,
               "long": "BAR",
+              "max": null,
               "name": "bar",
               "pattern": null,
               "short": null,
@@ -1367,6 +1370,7 @@ fn arg_short() {
             "arg": {
               "help": null,
               "long": null,
+              "max": null,
               "name": "bar",
               "pattern": null,
               "short": "B",
@@ -1405,6 +1409,7 @@ fn arg_value() {
             "arg": {
               "help": null,
               "long": null,
+              "max": null,
               "name": "bar",
               "pattern": null,
               "short": "B",
@@ -1444,6 +1449,7 @@ fn arg_flag() {
             "arg": {
               "help": null,
               "long": "bar",
+              "max": null,
               "name": "bar",
               "pattern": null,
               "short": null,
@@ -1488,6 +1494,7 @@ fn arg_help() {
             "arg": {
               "help": "hello",
               "long": null,
+              "max": null,
               "name": "bar",
               "pattern": null,
               "short": null,
diff --git a/tests/options.rs b/tests/options.rs
index 570d07dc..bb1fdb73 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -1249,3 +1249,20 @@ fn multiple_takes_no_value() {
     )
     .failure();
 }
+
+#[test]
+fn multiple_option_exceeding_max_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, multiple, max='2')]
+        foo bar:
+      ",
+    )
+    .unstable()
+    .args(["foo", "--bar", "a", "--bar", "b", "--bar", "c"])
+    .stderr("error: recipe `foo` parameter `bar` got 3 values but takes at most 2\n")
+    .failure();
+}
```
