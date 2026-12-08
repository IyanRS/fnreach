# Add `set minimum-version`

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lib.rs b/tests/lib.rs
index 371ad7b9..272690f8 100644
--- a/tests/lib.rs
+++ b/tests/lib.rs
@@ -130,6 +130,7 @@ mod logical_operators;
 mod man;
 mod mapped_dependencies;
 mod markdown;
+mod minimum_version;
 mod misc;
 mod modules;
 mod multibyte_char;
diff --git a/tests/minimum_version.rs b/tests/minimum_version.rs
new file mode 100644
index 00000000..323e3443
--- /dev/null
+++ b/tests/minimum_version.rs
@@ -0,0 +1,104 @@
+use super::*;
+
+#[test]
+fn minimum_version_satisfied() {
+  Test::new()
+    .justfile(
+      "
+        set minimum-version := '0.0.0'
+
+        foo:
+          @echo bar
+      ",
+    )
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn minimum_version_too_low() {
+  Test::new()
+    .justfile(
+      "
+        set minimum-version := '999.0.0'
+
+        foo:
+          @echo bar
+      ",
+    )
+    .stderr(format!(
+      "
+        error: justfile requires just 999.0.0 or later, but using {}
+         ——▶ justfile:1:24
+          │
+        1 │ set minimum-version := '999.0.0'
+          │                        ^^^^^^^^^
+      ",
+      env!("CARGO_PKG_VERSION"),
+    ))
+    .failure();
+}
+
+#[test]
+fn minimum_version_invalid() {
+  Test::new()
+    .justfile("set minimum-version := 'foo'")
+    .stderr(
+      "
+        error: `minimum-version` setting has invalid version `foo`: expected `MAJOR.MINOR.PATCH`
+         ——▶ justfile:1:24
+          │
+        1 │ set minimum-version := 'foo'
+          │                        ^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn minimum_version_may_not_be_expression() {
+  Test::new()
+    .justfile("set minimum-version := ('1.' + '0')")
+    .stderr(
+      "
+        error: `minimum-version` setting must be a plain string literal
+         ——▶ justfile:1:5
+          │
+        1 │ set minimum-version := ('1.' + '0')
+          │     ^^^^^^^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn minimum_version_may_not_be_shell_expanded_string() {
+  Test::new()
+    .justfile("set minimum-version := x'1.0.0'")
+    .stderr(
+      "
+        error: `minimum-version` setting must be a plain string literal
+         ——▶ justfile:1:5
+          │
+        1 │ set minimum-version := x'1.0.0'
+          │     ^^^^^^^^^^^^^^^
+      ",
+    )
+    .failure();
+}
+
+#[test]
+fn minimum_version_may_not_be_indented_string() {
+  Test::new()
+    .justfile("set minimum-version := '''1.0.0'''")
+    .stderr(
+      "
+        error: `minimum-version` setting must be a plain string literal
+         ——▶ justfile:1:5
+          │
+        1 │ set minimum-version := '''1.0.0'''
+          │     ^^^^^^^^^^^^^^^
+      ",
+    )
+    .failure();
+}
```
