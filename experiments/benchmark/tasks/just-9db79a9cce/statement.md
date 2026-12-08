# Serialize dependency path in JSON

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/json.rs b/tests/json.rs
index 3270f0c7..df952a12 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -1169,6 +1169,67 @@ fn module_group() {
   );
 }
 
+#[test]
+fn module_dependencies() {
+  case_with_submodule(
+    "
+      mod foo
+
+      bar:
+      baz: foo::bar
+    ",
+    Some(("foo.just", "bar:")),
+    Module {
+      first: Some("bar"),
+      modules: [(
+        "foo",
+        Module {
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
+      recipes: [
+        (
+          "bar",
+          Recipe {
+            name: "bar",
+            namepath: "bar",
+            ..default()
+          },
+        ),
+        (
+          "baz",
+          Recipe {
+            name: "baz",
+            namepath: "baz",
+            dependencies: [Dependency {
+              recipe: "foo::bar",
+              ..default()
+            }]
+            .into(),
+            priors: 1,
+            ..default()
+          },
+        ),
+      ]
+      .into(),
+      ..default()
+    },
+  );
+}
+
 #[test]
 fn recipes_with_private_attribute_are_private() {
   case(
```
