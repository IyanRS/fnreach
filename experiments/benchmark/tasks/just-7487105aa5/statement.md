# Forbid duplicate groups

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/arg_attribute.rs b/tests/arg_attribute.rs
index 6141328e..95722478 100644
--- a/tests/arg_attribute.rs
+++ b/tests/arg_attribute.rs
@@ -261,7 +261,7 @@ fn duplicate_attribute_error() {
     .args(["foo", "BAR"])
     .stderr(
       "
-        error: recipe attribute for argument `bar` first used on line 1 is duplicated on line 2
+        error: attribute for argument `bar` first used on line 1 is duplicated on line 2
          ——▶ justfile:2:2
           │
         2 │ [arg('bar', pattern='BAR')]
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 2572a78d..123aa61f 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -36,7 +36,7 @@ fn duplicate_attributes_are_disallowed() {
     )
     .stderr(
       "
-        error: recipe attribute `no-exit-message` first used on line 1 is duplicated on line 2
+        error: attribute `no-exit-message` first used on line 1 is duplicated on line 2
          ——▶ justfile:2:2
           │
         2 │ [no-exit-message]
@@ -118,7 +118,7 @@ fn multiple_attributes_one_line_duplicate_check() {
     )
     .stderr(
       "
-        error: recipe attribute `linux` first used on line 1 is duplicated on line 2
+        error: attribute `linux` first used on line 1 is duplicated on line 2
          ——▶ justfile:2:2
           │
         2 │ [linux]
@@ -421,7 +421,7 @@ fn duplicate_non_repeatable_attributes_are_forbidden() {
     )
     .stderr(
       "
-        error: recipe attribute `confirm` first used on line 1 is duplicated on line 2
+        error: attribute `confirm` first used on line 1 is duplicated on line 2
          ——▶ justfile:2:2
           │
         2 │ [confirm: 'no']
diff --git a/tests/groups.rs b/tests/groups.rs
index 9b8844aa..591aa92a 100644
--- a/tests/groups.rs
+++ b/tests/groups.rs
@@ -406,3 +406,25 @@ fn reject_extra_arguments() {
     .stderr("error: `--groups` used with unexpected argument: `baz`\n")
     .failure();
 }
+
+#[test]
+fn forbid_duplicate_groups() {
+  Test::new()
+    .justfile(
+      "
+        [group('a')]
+        [group('a')]
+        foo:
+      ",
+    )
+    .stderr(
+      "
+        error: `[group('a')]` attribute first used on line 1 is duplicated on line 2
+         ——▶ justfile:2:2
+          │
+        2 │ [group('a')]
+          │  ^^^^^
+      ",
+    )
+    .failure();
+}
diff --git a/tests/working_directory.rs b/tests/working_directory.rs
index b774ab31..28d1ea0d 100644
--- a/tests/working_directory.rs
+++ b/tests/working_directory.rs
@@ -349,7 +349,7 @@ fn attribute_duplicate() {
       ",
     )
     .stderr(
-      "error: recipe attribute `working-directory` first used on line 1 is duplicated on line 2
+      "error: attribute `working-directory` first used on line 1 is duplicated on line 2
  ——▶ justfile:2:2
   │
 2 │ [working-directory('baz')]
```
