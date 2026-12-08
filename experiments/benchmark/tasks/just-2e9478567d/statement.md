# Add `[cache(environment)]` to add and remove variables from cache key

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/cache.rs b/tests/cache.rs
index 0fb666ae..90635266 100644
--- a/tests/cache.rs
+++ b/tests/cache.rs
@@ -180,12 +180,12 @@ fn environment_invalidates_cache() {
       ",
     )
     .unstable()
-    .args(["value=bar", "foo"])
+    .arg("value=bar")
     .stdout("bar\n")
     .success()
     .test()
     .unstable()
-    .args(["value=baz", "foo"])
+    .arg("value=baz")
     .stdout("baz\n")
     .success();
 }
@@ -204,12 +204,84 @@ fn unexported_variable_does_not_invalidate_cache() {
       ",
     )
     .unstable()
-    .args(["value=bar", "foo"])
+    .arg("value=bar")
     .stdout("bar\n")
     .success()
     .test()
     .unstable()
-    .args(["value=baz", "foo"])
+    .arg("value=baz")
+    .success();
+}
+
+#[test]
+fn environment_variables_may_be_removed_from_cache_key() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        export value := 'default'
+
+        [cache(environment=[])]
+        [script]
+        foo:
+          echo $value
+      ",
+    )
+    .unstable()
+    .arg("value=bar")
+    .stdout("bar\n")
+    .success()
+    .test()
+    .unstable()
+    .arg("value=baz")
+    .success();
+}
+
+#[test]
+fn environment_variables_may_be_added_to_cache_key() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        [cache(environment=['value'])]
+        [script]
+        foo:
+          echo $value
+      ",
+    )
+    .unstable()
+    .env("value", "bar")
+    .stdout("bar\n")
+    .success()
+    .test()
+    .unstable()
+    .env("value", "baz")
+    .stdout("baz\n")
+    .success();
+}
+
+#[test]
+fn environment_may_be_expression() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        name := 'value'
+        [cache(environment=[name])]
+        [script]
+        foo:
+          echo $value
+      ",
+    )
+    .unstable()
+    .env("value", "bar")
+    .stdout("bar\n")
+    .success()
+    .test()
+    .unstable()
+    .env("value", "baz")
+    .stdout("baz\n")
     .success();
 }
 
@@ -321,16 +393,16 @@ fn extra_invalidates_cache() {
       ",
     )
     .unstable()
-    .args(["value=a", "foo"])
+    .arg("value=a")
     .stdout("bar\n")
     .success()
     .test()
     .unstable()
-    .args(["value=a", "foo"])
+    .arg("value=a")
     .success()
     .test()
     .unstable()
-    .args(["value=b", "foo"])
+    .arg("value=b")
     .stdout("bar\n")
     .success();
 }
@@ -1131,6 +1203,30 @@ fn prints_cache_key() {
     .success();
 }
 
+#[test]
+fn cache_environment_variables_are_resolved() {
+  Test::new()
+    .justfile(
+      "
+        [cache(environment = undefined)]
+        [script('sh')]
+        foo:
+          echo bar
+      ",
+    )
+    .unstable()
+    .stderr(
+      "
+        error: variable `undefined` not defined
+         ——▶ justfile:1:22
+          │
+        1 │ [cache(environment = undefined)]
+          │                      ^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn cache_extra_variables_are_resolved() {
   Test::new()
```
