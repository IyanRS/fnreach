# Add `flag` `[arg]` attribute

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index 5b81ef31..69c8579e 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1667,6 +1667,30 @@ fn arg_attribute_help() {
     .success();
 }
 
+#[test]
+fn arg_attribute_flag() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long='bar', flag)]
+        @foo bar:
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("--dump")
+    .stdout(
+      "
+        set lists
+
+        [arg('bar', long='bar', flag)]
+        @foo bar:
+      ",
+    )
+    .success();
+}
+
 #[test]
 fn missing_import_file() {
   Test::new()
diff --git a/tests/json.rs b/tests/json.rs
index 87ab9b94..a199be05 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -55,6 +55,7 @@ struct Module<'a> {
 struct Parameter<'a> {
   default: Option<&'a str>,
   export: bool,
+  flag: bool,
   help: Option<&'a str>,
   kind: &'a str,
   long: Option<&'a str>,
@@ -1218,6 +1219,51 @@ fn arg_value() {
   );
 }
 
+#[test]
+fn arg_flag() {
+  case(
+    "set unstable\nset lists\n[arg('bar', long, flag)]\nfoo bar:",
+    Module {
+      first: Some("foo"),
+      recipes: [(
+        "foo",
+        Recipe {
+          name: "foo",
+          namepath: "foo",
+          attributes: [json!({
+            "arg": {
+              "help": null,
+              "long": "bar",
+              "name": "bar",
+              "pattern": null,
+              "short": null,
+              "value": null,
+            }
+          })]
+          .into(),
+          parameters: [Parameter {
+            flag: true,
+            kind: "singular",
+            long: Some("bar"),
+            name: "bar",
+            value: Some("true"),
+            ..default()
+          }]
+          .into(),
+          ..default()
+        },
+      )]
+      .into(),
+      settings: Settings {
+        lists: true,
+        unstable: true,
+        ..default()
+      },
+      ..default()
+    },
+  );
+}
+
 #[test]
 fn arg_help() {
   case(
diff --git a/tests/options.rs b/tests/options.rs
index 89e23fcf..15e04362 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -697,3 +697,162 @@ fn options_arg_passed_as_positional_arguments() {
     .stdout("args=baz\n")
     .success();
 }
+
+#[test]
+fn flag_passed_is_true() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, flag)]
+        @foo bar:
+          echo bar={{bar}}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "--bar"])
+    .stdout("bar=true\n")
+    .success();
+}
+
+#[test]
+fn flag_omitted_is_empty() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, flag)]
+        @foo bar:
+          echo bar={{show(bar)}}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo"])
+    .stdout("bar=[]\n")
+    .success();
+}
+
+#[test]
+fn flag_requires_set_lists() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long, flag)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: `flag` arguments require `set lists`
+         ——▶ justfile:1:19
+          │
+        1 │ [arg('bar', long, flag)]
+          │                   ^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn flag_conflicts_with_value() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long, flag, value='baz')]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: argument `bar` may not have both `flag` and `value` attributes
+         ——▶ justfile:1:19
+          │
+        1 │ [arg('bar', long, flag, value='baz')]
+          │                   ^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn flag_requires_long_or_short() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', flag)]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: argument attribute `flag` only valid with `long` or `short`
+         ——▶ justfile:1:13
+          │
+        1 │ [arg('bar', flag)]
+          │             ^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn flag_takes_no_value() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long, flag='baz')]
+        foo bar:
+      ",
+    )
+    .stderr(
+      "
+        error: `flag` attribute for argument `bar` takes no value
+         ——▶ justfile:1:24
+          │
+        1 │ [arg('bar', long, flag='baz')]
+          │                        ^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn flag_with_default_is_an_error() {
+  Test::new()
+    .justfile(
+      "
+        [arg('bar', long, flag)]
+        foo bar='baz':
+      ",
+    )
+    .stderr(
+      "
+        error: flag parameter `bar` may not have a default
+         ——▶ justfile:2:5
+          │
+        2 │ foo bar='baz':
+          │     ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn flags_passed_with_a_value_are_an_error() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        [arg('bar', long, flag)]
+        @foo bar:
+          echo bar={{bar}}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "--bar=baz"])
+    .stderr("error: recipe `foo` flag `--bar` does not take value\n")
+    .failure();
+}
```
