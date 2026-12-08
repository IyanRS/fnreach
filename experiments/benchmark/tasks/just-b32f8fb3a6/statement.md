# Allow mapping dependencies over lists

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/json.rs b/tests/json.rs
index c15a1cd7..87ab9b94 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -23,6 +23,7 @@ struct Assignment<'a> {
 struct Dependency<'a> {
   arguments: Vec<Value>,
   recipe: &'a str,
+  star: Option<usize>,
 }
 
 #[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
@@ -368,6 +369,7 @@ fn dependency_argument() {
                 json!(["call", "replace", "a", "b", "c"]),
               ]
               .into(),
+              star: None,
             }]
             .into(),
             priors: 1,
diff --git a/tests/lib.rs b/tests/lib.rs
index 47bf1b5e..f60580db 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -94,6 +94,7 @@ mod list;
 mod lists;
 mod logical_operators;
 mod man;
+mod mapped_dependencies;
 mod markdown;
 mod misc;
 mod modules;
diff --git a/tests/mapped_dependencies.rs b/tests/mapped_dependencies.rs
new file mode 100644
index 00000000..16865d51
--- /dev/null
+++ b/tests/mapped_dependencies.rs
@@ -0,0 +1,259 @@
+use super::*;
+
+#[test]
+fn mapped_dependency_runs_once_per_element() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo *args: *(bar *args)
+
+        bar arg:
+          @echo "bar: {{ arg }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "baz", "bob bib"])
+    .stdout(
+      "
+        bar: baz
+        bar: bob bib
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn subsequents_may_be_mapped() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo *args: && *(bar *args)
+          @echo "foo"
+
+        bar arg:
+          @echo "bar: {{ arg }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "baz", "bob"])
+    .stdout(
+      "
+        foo
+        bar: baz
+        bar: bob
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn mapped_dependencies_may_take_unstarred_arguments() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo *args: *(bar args *args)
+
+        bar all arg:
+          @echo "all: {{ quote(all) }} arg: {{ arg }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "baz", "bob"])
+    .stdout(
+      "
+        all: 'baz' 'bob' arg: baz
+        all: 'baz' 'bob' arg: bob
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn starred_argument_outside_mapped_dependency_error() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo *args: (bar *args)
+
+        bar arg:
+          @echo "bar: {{ arg }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      "
+        error: starred arguments may not be used outside mapped dependencies
+         ——▶ justfile:3:17
+          │
+        3 │ foo *args: (bar *args)
+          │                 ^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn mapped_dependency_without_starred_argument_error() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo *args: *(bar args)
+
+        bar arg:
+          @echo "bar: {{ arg }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      "
+        error: mapped dependencies must have starred argument
+         ——▶ justfile:3:12
+          │
+        3 │ foo *args: *(bar args)
+          │            ^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn multiple_starred_argument_error() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo *args: *(bar *args *args)
+
+        bar baz bob:
+          @echo "bar"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      "
+        error: mapped dependencies may not have multiple starred arguments
+         ——▶ justfile:3:24
+          │
+        3 │ foo *args: *(bar *args *args)
+          │                        ^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn starred_arguments_require_value() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo *args: *(bar *args + 'bob')
+
+        bar arg:
+          @echo "bar: {{ arg }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      "
+        error: expected '*', backtick, identifier, '(', ')', '/', or string, but found '+'
+         ——▶ justfile:3:24
+          │
+        3 │ foo *args: *(bar *args + 'bob')
+          │                        ^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn starred_argument_may_be_value() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo *args: *(bar *(args + ' bob'))
+
+        bar arg:
+          @echo "bar: {{ arg }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["foo", "baz"])
+    .stdout(
+      "
+        bar: baz bob
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn mapped_dependencies_require_lists() {
+  Test::new()
+    .justfile(
+      r#"
+        foo *args: *(bar *args)
+
+        bar arg:
+          @echo "bar: {{ arg }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      "
+        error: mapped dependencies require `set lists`
+         ——▶ justfile:1:14
+          │
+        1 │ foo *args: *(bar *args)
+          │              ^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn mapped_dependencies_round_trip_through_dump() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo *args: *(bar *args)
+
+        bar arg:
+          @echo "bar: {{ arg }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("--dump")
+    .stdout(
+      r#"
+        set lists
+
+        foo *args: *(bar *args)
+
+        bar arg:
+            @echo "bar: {{ arg }}"
+      "#,
+    )
+    .success();
+}
diff --git a/tests/misc.rs b/tests/misc.rs
index a072a882..ec954612 100644
--- a/tests/misc.rs
+++ b/tests/misc.rs
@@ -1506,7 +1506,7 @@ fn unexpected_token_in_dependency_position() {
     .arg("foo")
     .justfile("foo: 'bar'")
     .stderr(
-      "error: expected '&&', comment, end of file, end of line, \
+      "error: expected '&&', '*', comment, end of file, end of line, \
     identifier, indent, or '(', but found string
  ——▶ justfile:1:6
   │
```
