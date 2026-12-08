# Allow `[doc]` to be const expression

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 72d3bf2b..221f2e42 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -268,6 +268,111 @@ fn doc_multiline() {
     .success();
 }
 
+#[test]
+fn doc_attribute_may_be_expression() {
+  Test::new()
+    .justfile(
+      "
+        prefix := 'hello '
+        [doc(prefix + 'world')]
+        foo:
+      ",
+    )
+    .args(["--list"])
+    .stdout(
+      "
+        Available recipes:
+            foo # hello world
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn doc_attribute_list_is_joined() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        [doc(['hello', 'world'])]
+        foo:
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--list"])
+    .stdout(
+      "
+        Available recipes:
+            foo # hello world
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn doc_attribute_empty_list_is_no_doc() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        [doc([])]
+        foo:
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--list"])
+    .stdout(
+      "
+        Available recipes:
+            foo
+      ",
+    )
+    .success();
+}
+
+#[test]
+fn doc_attribute_cannot_reference_undefined_variable() {
+  Test::new()
+    .justfile(
+      "
+        [doc(undefined)]
+        foo:
+      ",
+    )
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:1:6
+          │
+        1 │ [doc(undefined)]
+          │      ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn doc_attribute_cannot_reference_non_const_variable() {
+  Test::new()
+    .justfile(
+      "
+        bar := `echo BAR`
+        [doc(bar)]
+        foo:
+      ",
+    )
+    .stderr(
+      "
+        error: cannot access non-const variable `bar` in const context
+         ——▶ justfile:2:6
+          │
+        2 │ [doc(bar)]
+          │      ^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn extension() {
   Test::new()
diff --git a/tests/format.rs b/tests/format.rs
index bf6bff89..7e0f1f86 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1184,6 +1184,20 @@ fn doc_attribute_suppresses_comment() {
   );
 }
 
+#[test]
+fn doc_attribute_expression() {
+  assert_dump(
+    "
+        [doc('f' + 'oo')]
+        foo:
+      ",
+    "
+        [doc('f' + 'oo')]
+        foo:
+      ",
+  );
+}
+
 #[test]
 fn unchanged_justfiles_are_not_written_to_disk() {
   let tmp = tempdir();
diff --git a/tests/json.rs b/tests/json.rs
index befbc0c7..bfe3449e 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -1095,6 +1095,40 @@ fn module() {
   );
 }
 
+#[test]
+fn module_doc_attribute_empty_string() {
+  case_with_submodule(
+    "
+      [doc('')]
+      mod foo
+    ",
+    Some(("foo.just", "bar:")),
+    Module {
+      modules: [(
+        "foo",
+        Module {
+          doc: Some(""),
+          first: Some("bar"),
+          module_path: "foo",
+          source: "foo.just".into(),
+          recipes: [(
+            "bar",
+            Recipe {
+              name: "bar",
+              namepath: "foo::bar",
+              ..default()
+            },
+          )]
+          .into(),
+          ..default()
+        },
+      )]
+      .into(),
+      ..default()
+    },
+  );
+}
+
 #[test]
 fn module_group() {
   case_with_submodule(
diff --git a/tests/modules.rs b/tests/modules.rs
index 9a66123a..c86baf0a 100644
--- a/tests/modules.rs
+++ b/tests/modules.rs
@@ -1607,6 +1607,22 @@ fn doc_attribute_on_module() {
     .success();
 }
 
+#[test]
+fn doc_attribute_on_module_may_be_expression() {
+  Test::new()
+    .write("foo.just", "")
+    .justfile(
+      "
+        prefix := 'hello '
+        [doc(prefix + 'world')]
+        mod foo
+      ",
+    )
+    .arg("--list")
+    .stdout("Available recipes:\n    foo ... # hello world\n")
+    .success();
+}
+
 #[test]
 fn group_attribute_on_module() {
   Test::new()
```
