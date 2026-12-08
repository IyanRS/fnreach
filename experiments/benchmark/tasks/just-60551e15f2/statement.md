# Remove function name from function error messages

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/attributes.rs b/tests/attributes.rs
index 25366218..4194a1e6 100644
--- a/tests/attributes.rs
+++ b/tests/attributes.rs
@@ -652,7 +652,7 @@ fn env_attribute_not_in_env_function() {
     )
     .stderr(
       "
-        error: call to function `env` failed: environment variable `foo` not present
+        error: environment variable `foo` not present
          ——▶ justfile:4:12
           │
         4 │   @echo {{ env('foo') }}.txt
diff --git a/tests/booleans.rs b/tests/booleans.rs
index 88ea47fa..f4561568 100644
--- a/tests/booleans.rs
+++ b/tests/booleans.rs
@@ -28,7 +28,7 @@ fn bool_invalid_value() {
     .args(["--evaluate", "x"])
     .stderr(
       "
-        error: call to function `bool` failed: `foo` is not a valid boolean string
+        error: `foo` is not a valid boolean string
          ——▶ justfile:3:6
           │
         3 │ x := bool('foo')
@@ -69,7 +69,7 @@ fn bool_multiple_elements() {
     .args(["--evaluate", "x"])
     .stderr(
       "
-        error: call to function `bool` failed: multi-element lists cannot be converted into booleans
+        error: multi-element lists cannot be converted into booleans
          ——▶ justfile:3:6
           │
         3 │ x := bool(['foo', 'bar'])
diff --git a/tests/datetime.rs b/tests/datetime.rs
index 8083972f..b9f8c97f 100644
--- a/tests/datetime.rs
+++ b/tests/datetime.rs
@@ -33,12 +33,13 @@ fn invalid_format_string_error() {
     .args(["--evaluate", "x"])
     .stderr(
       "
-        error: call to function `datetime` failed: failed to parse time format string `%!`: bad or unsupported format string
+        error: failed to parse time format string `%!`: bad or unsupported format string
          ——▶ justfile:1:6
           │
         1 │ x := datetime('%!')
           │      ^^^^^^^^
-      ")
+      ",
+    )
     .failure();
 }
 
@@ -49,7 +50,7 @@ fn parse_only_specifier_error() {
     .arg("--evaluate")
     .stderr(
       "
-        error: call to function `datetime` failed: failed to format time with format string `%#z`
+        error: failed to format time with format string `%#z`
          ——▶ justfile:1:6
           │
         1 │ x := datetime('%#z')
diff --git a/tests/directories.rs b/tests/directories.rs
index 034df107..52020f8e 100644
--- a/tests/directories.rs
+++ b/tests/directories.rs
@@ -53,7 +53,7 @@ fn executable_directory() {
       .args(["--evaluate", "x"])
       .stderr(
         "
-          error: call to function `executable_directory` failed: executable directory not found
+          error: executable directory not found
            ——▶ justfile:1:6
             │
           1 │ x := executable_directory()
@@ -95,7 +95,7 @@ fn runtime_directory_not_found() {
     .args(["--evaluate", "x"])
     .stderr(
       "
-        error: call to function `runtime_directory` failed: runtime directory not found
+        error: runtime directory not found
          ——▶ justfile:1:6
           │
         1 │ x := runtime_directory()
diff --git a/tests/functions.rs b/tests/functions.rs
index 77a932c6..b5af4f06 100644
--- a/tests/functions.rs
+++ b/tests/functions.rs
@@ -159,7 +159,7 @@ fn broken_without_extension_function() {
     )
     .stderr(
       "
-        error: call to function `without_extension` failed: could not extract parent from ``
+        error: could not extract parent from ``
          ——▶ justfile:1:8
           │
         1 │ we  := without_extension('')
@@ -185,7 +185,7 @@ fn broken_extension_function() {
     )
     .stderr(
       "
-        error: call to function `extension` failed: could not extract extension from ``
+        error: could not extract extension from ``
          ——▶ justfile:1:8
           │
         1 │ we  := extension('')
@@ -211,7 +211,7 @@ fn broken_extension_function2() {
     )
     .stderr(
       "
-        error: call to function `extension` failed: could not extract extension from `foo`
+        error: could not extract extension from `foo`
          ——▶ justfile:1:8
           │
         1 │ we  := extension('foo')
@@ -237,7 +237,7 @@ fn broken_file_stem_function() {
     )
     .stderr(
       "
-        error: call to function `file_stem` failed: could not extract file stem from ``
+        error: could not extract file stem from ``
          ——▶ justfile:1:8
           │
         1 │ we  := file_stem('')
@@ -263,7 +263,7 @@ fn broken_file_name_function() {
     )
     .stderr(
       "
-        error: call to function `file_name` failed: could not extract file name from ``
+        error: could not extract file name from ``
          ——▶ justfile:1:8
           │
         1 │ we  := file_name('')
@@ -289,7 +289,7 @@ fn broken_directory_function() {
     )
     .stderr(
       "
-        error: call to function `parent_directory` failed: could not extract parent directory from ``
+        error: could not extract parent directory from ``
          ——▶ justfile:1:8
           │
         1 │ we  := parent_directory('')
@@ -315,7 +315,7 @@ fn broken_directory_function2() {
     )
     .stderr(
       "
-        error: call to function `parent_directory` failed: could not extract parent directory from `/`
+        error: could not extract parent directory from `/`
          ——▶ justfile:1:8
           │
         1 │ we  := parent_directory('/')
@@ -377,7 +377,7 @@ fn env_var_failure() {
     )
     .stderr(
       "
-        error: call to function `env_var` failed: environment variable `ZADDY` not present
+        error: environment variable `ZADDY` not present
          ——▶ justfile:2:10
           │
         2 │   echo {{env_var('ZADDY')}}
@@ -626,7 +626,7 @@ fn invalid_replace_regex() {
     )
     .stderr(
       "
-        error: call to function `replace_regex` failed: regex parse error:
+        error: regex parse error:
             foo\\
                ^
         error: incomplete escape sequence, reached end of pattern prematurely
@@ -847,7 +847,7 @@ fn error_errors_with_message() {
     .args(["--evaluate"])
     .stderr(
       "
-        error: call to function `error` failed: Thing Not Supported
+        error: Thing Not Supported
          ——▶ justfile:1:6
           │
         1 │ x := error ('Thing Not Supported')
@@ -947,7 +947,7 @@ fn choose_bad_alphabet_empty() {
     .args(["--evaluate"])
     .stderr(
       "
-        error: call to function `choose` failed: empty alphabet
+        error: empty alphabet
          ——▶ justfile:1:6
           │
         1 │ x := choose('10', '')
@@ -964,7 +964,7 @@ fn reject_empty_alphabet_when_count_is_zero() {
     .args(["--evaluate"])
     .stderr(
       "
-        error: call to function `choose` failed: empty alphabet
+        error: empty alphabet
          ——▶ justfile:1:6
           │
         1 │ x := choose('0', '')
@@ -981,7 +981,7 @@ fn choose_bad_alphabet_repeated() {
     .args(["--evaluate"])
     .stderr(
       "
-        error: call to function `choose` failed: alphabet contains repeated character `a`
+        error: alphabet contains repeated character `a`
          ——▶ justfile:1:6
           │
         1 │ x := choose('10', 'aa')
@@ -998,7 +998,7 @@ fn choose_bad_length() {
     .args(["--evaluate"])
     .stderr(
       "
-        error: call to function `choose` failed: failed to parse `foo` as positive integer: invalid digit found in string
+        error: failed to parse `foo` as positive integer: invalid digit found in string
          ——▶ justfile:1:6
           │
         1 │ x := choose('foo', HEX)
@@ -1082,7 +1082,7 @@ fn shell_error() {
     .args(["--evaluate"])
     .stderr(
       "
-        error: call to function `shell` failed: process exited with status code 1
+        error: shell command failed: process exited with status code 1
          ——▶ justfile:1:8
           │
         1 │ var := shell('exit 1')
@@ -1127,9 +1127,7 @@ fn canonicalize_error_omits_path() {
   Test::new()
     .justfile("x := canonicalize('foo')")
     .args(["--evaluate", "x"])
-    .stderr_regex(
-      "error: call to function `canonicalize` failed: I/O error canonicalizing `foo`: .*",
-    )
+    .stderr_regex("error: I/O error canonicalizing `foo`: .*")
     .failure();
 }
 
@@ -1412,7 +1410,7 @@ fn recipe_name_in_assignment_is_an_error() {
     .args(["--evaluate"])
     .stderr(
       "
-        error: call to function `recipe_name` failed: `recipe_name()` can only be used within a recipe
+        error: `recipe_name()` can only be used within a recipe
          ——▶ justfile:1:6
           │
         1 │ x := recipe_name()
@@ -1569,7 +1567,7 @@ fn read_file_not_found() {
   Test::new()
     .justfile("foo := read('bar')")
     .args(["--evaluate", "foo"])
-    .stderr_regex(r"error: call to function `read` failed: I/O error reading `bar`: .*")
+    .stderr_regex(r"error: I/O error reading `bar`: .*")
     .failure();
 }
 
diff --git a/tests/lists.rs b/tests/lists.rs
index da6c7690..a92e3783 100644
--- a/tests/lists.rs
+++ b/tests/lists.rs
@@ -895,7 +895,7 @@ fn env_with_empty_key_list_and_no_default_is_an_error() {
     .unstable()
     .stderr(
       "
-        error: call to function `env` failed: empty environment variable list with no default
+        error: empty environment variable list with no default
          ——▶ justfile:4:10
           │
         4 │   echo {{env([])}}
@@ -920,7 +920,7 @@ fn env_missing_keys_error_names_all_keys() {
     .unstable()
     .stderr(
       "
-        error: call to function `env` failed: environment variables `ZADDY` and `XYZ` not present
+        error: environment variables `ZADDY` and `XYZ` not present
          ——▶ justfile:4:10
           │
         4 │   echo {{env(['ZADDY', 'XYZ'])}}
@@ -945,7 +945,7 @@ fn env_single_missing_key_keeps_singular_message() {
     .unstable()
     .stderr(
       "
-        error: call to function `env` failed: environment variable `ZADDY` not present
+        error: environment variable `ZADDY` not present
          ——▶ justfile:4:10
           │
         4 │   echo {{env('ZADDY')}}
diff --git a/tests/options.rs b/tests/options.rs
index 97b823ca..bc1e85b7 100644
--- a/tests/options.rs
+++ b/tests/options.rs
@@ -868,7 +868,7 @@ fn value_expression_evaluation_may_fail() {
     .args(["foo", "--bar"])
     .stderr(
       "
-        error: call to function `env` failed: environment variable `FOO` not present
+        error: environment variable `FOO` not present
          ——▶ justfile:1:31
           │
         1 │ [arg('bar', long='bar', value=env('FOO'))]
diff --git a/tests/style.rs b/tests/style.rs
index 4db890ab..e45d65c5 100644
--- a/tests/style.rs
+++ b/tests/style.rs
@@ -64,7 +64,7 @@ fn style_unknown() {
     )
     .stderr(
       "
-        error: call to function `style` failed: invalid style: `hippo`
+        error: invalid style: `hippo`
          ——▶ justfile:2:13
           │
         2 │   @echo '{{ style('hippo') }}foo{{NORMAL}}'
diff --git a/tests/which_function.rs b/tests/which_function.rs
index 95697fab..3fa6af7e 100644
--- a/tests/which_function.rs
+++ b/tests/which_function.rs
@@ -282,7 +282,7 @@ fn require_error() {
     .args(["--evaluate", "p"])
     .stderr(
       "
-        error: call to function `require` failed: could not find executable `asdfasdf`
+        error: could not find executable `asdfasdf`
          ——▶ justfile:1:6
           │
         1 │ p := require('asdfasdf')
```
