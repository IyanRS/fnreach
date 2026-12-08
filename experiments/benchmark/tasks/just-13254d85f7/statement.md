# Reform booleans

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/booleans.rs b/tests/booleans.rs
new file mode 100644
index 00000000..1de4a28e
--- /dev/null
+++ b/tests/booleans.rs
@@ -0,0 +1,134 @@
+use super::*;
+
+#[test]
+fn path_exists_true_quotes_as_true() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo "{{ quote(path_exists(justfile())) }}"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("'true'\n")
+    .success();
+}
+
+#[test]
+fn path_exists_false_quotes_as_empty() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo "{{ quote(path_exists("nonexistent")) }}end"
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("end\n")
+    .success();
+}
+
+#[test]
+fn path_exists_false_falls_through_or() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo {{ path_exists("nonexistent") || "fallback" }}
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("fallback\n")
+    .success();
+}
+
+#[test]
+fn path_exists_without_lists_returns_string() {
+  Test::new()
+    .justfile(
+      r#"
+        foo:
+          @echo {{ path_exists("nonexistent") }}
+      "#,
+    )
+    .arg("foo")
+    .stdout("false\n")
+    .success();
+}
+
+#[test]
+fn is_dependency_false_falls_through_or() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo {{ is_dependency() || "root" }}
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("root\n")
+    .success();
+}
+
+#[test]
+fn semver_matches_true_is_truthy() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo {{ semver_matches("1.0.0", ">=1.0.0") || "no" }}
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("true\n")
+    .success();
+}
+
+#[test]
+fn semver_matches_false_falls_through_or() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo {{ semver_matches("1.0.0", "<1.0.0") || "no" }}
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("no\n")
+    .success();
+}
+
+#[test]
+fn which_missing_falls_through_or() {
+  Test::new()
+    .justfile(
+      r#"
+        set lists
+
+        foo:
+          @echo {{ which("definitely-not-an-executable") || "fallback" }}
+      "#,
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stdout("fallback\n")
+    .success();
+}
diff --git a/tests/lib.rs b/tests/lib.rs
index a7639bf3..73289343 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -49,6 +49,7 @@ mod assertions;
 mod assignment;
 mod attributes;
 mod backticks;
+mod booleans;
 mod byte_order_mark;
 mod ceiling;
 mod changelog;
diff --git a/tests/logical_operators.rs b/tests/logical_operators.rs
index 7eb6dfca..a9ad2119 100644
--- a/tests/logical_operators.rs
+++ b/tests/logical_operators.rs
@@ -3,7 +3,7 @@ use super::*;
 #[track_caller]
 fn evaluate(expression: &str, expected: &str) {
   Test::new()
-    .justfile(format!("x := {expression}"))
+    .justfile(format!("set lists\nx := {expression}"))
     .env("JUST_UNSTABLE", "1")
     .args(["--evaluate", "x"])
     .stdout(expected)
@@ -11,71 +11,106 @@ fn evaluate(expression: &str, expected: &str) {
 }
 
 #[test]
-fn logical_operators_are_unstable() {
+fn and_requires_lists_setting() {
   Test::new()
-    .justfile("x := 'foo' && 'bar'")
-    .args(["--evaluate", "x"])
-    .stderr_regex(r"error: the logical operators `&&` and `\|\|` are currently unstable, .*")
+    .justfile(
+      "
+        x := 'foo' && 'bar'
+
+        foo:
+          @echo hi
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      "
+        error: logical operators require `set lists`
+         ——▶ justfile:1:12
+          │
+        1 │ x := 'foo' && 'bar'
+          │            ^^
+      ",
+    )
     .failure();
+}
 
+#[test]
+fn or_requires_lists_setting() {
   Test::new()
-    .justfile("x := 'foo' || 'bar'")
-    .args(["--evaluate", "x"])
-    .stderr_regex(r"error: the logical operators `&&` and `\|\|` are currently unstable, .*")
+    .justfile(
+      "
+        x := 'foo' || 'bar'
+
+        foo:
+          @echo hi
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .arg("foo")
+    .stderr(
+      "
+        error: logical operators require `set lists`
+         ——▶ justfile:1:12
+          │
+        1 │ x := 'foo' || 'bar'
+          │            ^^
+      ",
+    )
     .failure();
 }
 
 #[test]
-fn and_returns_empty_string_if_lhs_is_empty() {
-  evaluate("'' && 'hello'", "");
+fn and_returns_empty_list_if_lhs_is_falsy() {
+  evaluate("[] && 'hello'", "");
 }
 
 #[test]
-fn and_returns_rhs_if_lhs_is_non_empty() {
+fn and_returns_rhs_if_lhs_is_truthy() {
   evaluate("'hello' && 'goodbye'", "goodbye");
 }
 
 #[test]
-fn and_has_lower_precedence_than_plus() {
-  evaluate("'' && 'goodbye' + 'foo'", "");
-
-  evaluate("'foo' + 'hello' && 'goodbye'", "goodbye");
-
-  evaluate("'foo' + '' && 'goodbye'", "goodbye");
+fn or_returns_rhs_if_lhs_is_falsy() {
+  evaluate("[] || 'hello'", "hello");
+}
 
-  evaluate("'foo' + 'hello' && 'goodbye' + 'bar'", "goodbyebar");
+#[test]
+fn or_returns_lhs_if_lhs_is_truthy() {
+  evaluate("'hello' || 'goodbye'", "hello");
 }
 
 #[test]
-fn or_returns_rhs_if_lhs_is_empty() {
-  evaluate("'' || 'hello'", "hello");
+fn empty_string_is_truthy() {
+  evaluate("'' || 'fallback'", "");
+  evaluate("'' && 'rhs'", "rhs");
 }
 
 #[test]
-fn or_returns_lhs_if_lhs_is_non_empty() {
-  evaluate("'hello' || 'goodbye'", "hello");
+fn and_has_lower_precedence_than_plus() {
+  evaluate("[] && 'goodbye' + 'foo'", "");
+  evaluate("'foo' + 'hello' && 'goodbye'", "goodbye");
+  evaluate("'foo' + '' && 'goodbye'", "goodbye");
+  evaluate("'foo' + 'hello' && 'goodbye' + 'bar'", "goodbyebar");
 }
 
 #[test]
 fn or_has_lower_precedence_than_plus() {
-  evaluate("'' || 'goodbye' + 'foo'", "goodbyefoo");
-
+  evaluate("[] || 'goodbye' + 'foo'", "goodbyefoo");
   evaluate("'foo' + 'hello' || 'goodbye'", "foohello");
-
   evaluate("'foo' + '' || 'goodbye'", "foo");
-
   evaluate("'foo' + 'hello' || 'goodbye' + 'bar'", "foohello");
 }
 
 #[test]
 fn and_has_higher_precedence_than_or() {
-  evaluate("('' && 'foo') || 'bar'", "bar");
-  evaluate("'' && 'foo' || 'bar'", "bar");
+  evaluate("([] && 'foo') || 'bar'", "bar");
+  evaluate("[] && 'foo' || 'bar'", "bar");
   evaluate("'a' && 'b' || 'c'", "b");
 }
 
 #[test]
 fn nesting() {
-  evaluate("'' || '' || '' || '' || 'foo'", "foo");
+  evaluate("[] || [] || [] || [] || 'foo'", "foo");
   evaluate("'foo' && 'foo' && 'foo' && 'foo' && 'bar'", "bar");
 }
diff --git a/tests/parameters.rs b/tests/parameters.rs
index 9b323735..b42c76c2 100644
--- a/tests/parameters.rs
+++ b/tests/parameters.rs
@@ -83,6 +83,8 @@ fn empty_star_parameter_is_falsy() {
   Test::new()
     .justfile(
       "
+        set lists
+
         foo *args:
           @echo {{ args || 'fallback' }}
       ",
```
