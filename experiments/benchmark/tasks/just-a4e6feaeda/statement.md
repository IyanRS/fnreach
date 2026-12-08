# Add `ConstEvalError`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/regexes.rs b/tests/regexes.rs
index 8434ed62..e8f61369 100644
--- a/tests/regexes.rs
+++ b/tests/regexes.rs
@@ -58,6 +58,10 @@ fn bad_regex_fails_at_runtime() {
             (
             ^
         error: unclosed group
+         ——▶ justfile:3:17
+          │
+        3 │   echo {{ if '' =~ '(' { 'a' } else { 'b' } }}
+          │                 ^^
       ",
     )
     .stdout("before\n")
diff --git a/tests/settings.rs b/tests/settings.rs
index 319f8f58..28a9a65d 100644
--- a/tests/settings.rs
+++ b/tests/settings.rs
@@ -481,6 +481,10 @@ fn bad_regex() {
             (
             ^
         error: unclosed group
+         ——▶ justfile:1:32
+          │
+        1 │ set working-directory := if '' =~ '(' {
+          │                                ^^
       ",
     )
     .failure();
```
