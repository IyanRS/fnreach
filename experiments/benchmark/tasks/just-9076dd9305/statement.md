# Yield module and recipe paths in tree order

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/completions.rs b/tests/completions.rs
index fcf203a0..d98e3a8c 100644
--- a/tests/completions.rs
+++ b/tests/completions.rs
@@ -510,11 +510,45 @@ fn list_module_aliases_completed_with_flag() {
 #[test]
 fn clean_recipes_and_modules() {
   Test::new()
-    .justfile("mod foo")
-    .write("foo.just", "bar:")
+    .justfile(
+      "
+        mod foo
+        bar:
+      ",
+    )
+    .write(
+      "foo.just",
+      "
+        mod baz
+        qux:
+      ",
+    )
+    .write("baz.just", "quux:")
     .shell(false)
     .env("JUST_COMPLETE", "fish")
     .args(complete_args(&["--clean", ""]))
-    .stdout_regex("foo\nfoo::bar\nfoo::bar\n.\nfoo.just\njustfile\n--.*")
+    .stdout_regex(
+      "bar\nfoo\nfoo::qux\nfoo::baz\nfoo::baz::quux\n\
+       bar\nfoo::qux\nfoo::baz::quux\n.\nbaz.just\nfoo.just\njustfile\n--.*",
+    )
+    .success();
+}
+
+#[test]
+fn clean_aliases() {
+  Test::new()
+    .justfile(
+      "
+        mod foo
+        bar:
+        alias b := bar
+        alias f := foo
+      ",
+    )
+    .write("foo.just", "")
+    .shell(false)
+    .env("JUST_COMPLETE", "fish")
+    .args(complete_args(&["--complete-aliases", "--clean", ""]))
+    .stdout_regex("bar\nb\nf\nfoo\nbar\nb\n.\nfoo.just\njustfile\n--.*")
     .success();
 }
```
