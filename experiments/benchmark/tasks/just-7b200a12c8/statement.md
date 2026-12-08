# Add `[arg(multiple)]`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/options.rs b/tests/options.rs
index b3c7bb9e..5a451c7a 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -1098,3 +1098,154 @@ fn flags_passed_with_a_value_are_an_error() {
     .stderr("error: recipe `foo` flag `--bar` does not take value\n")
     .failure();
 }
+
+#[test]
+fn multiple_option_collects_a_list() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, multiple)]
+        @foo bar:
+          echo bar='{{ show(bar) }}'
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "--bar", "a", "--bar", "b"])
+    .stdout(
+      r#"
+        bar=["a", "b"]
+      "#,
+    )
+    .success();
+}
+
+#[test]
+fn multiple_flag_counts_occurrences() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('verbose', short, flag, multiple)]
+        @foo verbose:
+          echo verbose='{{ show(verbose) }}'
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "-vvv"])
+    .stdout(
+      r#"
+        verbose=["true", "true", "true"]
+      "#,
+    )
+    .success();
+}
+
+#[test]
+fn multiple_value_option_repeats_value() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, value='baz', multiple)]
+        @foo bar:
+          echo bar='{{ show(bar) }}'
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "--bar", "--bar"])
+    .stdout(
+      r#"
+        bar=["baz", "baz"]
+      "#,
+    )
+    .success();
+}
+
+#[test]
+fn multiple_value_option_concatenates_list_values() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, value=['a', 'b'], multiple)]
+        @foo bar:
+          echo bar='{{ show(bar) }}'
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "--bar", "--bar"])
+    .stdout(
+      r#"
+        bar=["a", "b", "a", "b"]
+      "#,
+    )
+    .success();
+}
+
+#[test]
+fn multiple_requires_set_lists() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long, multiple)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: `[arg(multiple)]` requires `set lists`
+         ——▶ justfile:1:19
+          │
+        1 │ [arg('bar', long, multiple)]
+          │                   ^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn multiple_requires_long_or_short() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', multiple)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: argument attribute `multiple` only valid with `long` or `short`
+         ——▶ justfile:1:13
+          │
+        1 │ [arg('bar', multiple)]
+          │             ^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn multiple_takes_no_value() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long, multiple='baz')]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: attribute key `multiple` takes no value
+         ——▶ justfile:1:19
+          │
+        1 │ [arg('bar', long, multiple='baz')]
+          │                   ^^^^^^^^
+      ",
+    )
+    .failure();
+}
```
