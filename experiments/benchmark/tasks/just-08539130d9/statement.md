# Allow conditional attributes on all items

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/error_messages.rs b/tests/error_messages.rs
index a9ed0d71..71e54e93 100644
--- a/tests/error_messages.rs
+++ b/tests/error_messages.rs
@@ -3,10 +3,18 @@ use super::*;
 #[test]
 fn invalid_alias_attribute() {
   Test::new()
-    .justfile("[private]\n[linux]\nalias t := test\n\ntest:\n")
+    .justfile(
+      "
+        [private]
+        [no-cd]
+        alias t := test
+
+        test:
+      ",
+    )
     .stderr(
       "
-        error: alias `t` has invalid attribute `linux`
+        error: alias `t` has invalid attribute `no-cd`
          ——▶ justfile:3:7
           │
         3 │ alias t := test
diff --git a/tests/os_attributes.rs b/tests/os_attributes.rs
index 4303b3c2..1b94c9ec 100644
--- a/tests/os_attributes.rs
+++ b/tests/os_attributes.rs
@@ -146,3 +146,190 @@ fn none() {
     .stderr("echo bar\n")
     .success();
 }
+
+#[test]
+fn assignment() {
+  Test::new()
+    .justfile(
+      "
+        [unix]
+        x := 'bar'
+
+        [windows]
+        x := 'baz'
+
+        foo:
+          @echo {{ x }}
+      ",
+    )
+    .stdout(if cfg!(windows) { "baz\n" } else { "bar\n" })
+    .success();
+}
+
+#[test]
+fn alias() {
+  Test::new()
+    .justfile(
+      "
+        [unix]
+        alias f := u
+
+        [windows]
+        alias f := w
+
+        u:
+          @echo unix
+
+        w:
+          @echo windows
+      ",
+    )
+    .arg("f")
+    .stdout(if cfg!(windows) { "windows\n" } else { "unix\n" })
+    .success();
+}
+
+#[test]
+fn setting() {
+  Test::new()
+    .justfile(
+      "
+        [unix]
+        set quiet := true
+
+        [windows]
+        set quiet := false
+
+        foo:
+          echo bar
+      ",
+    )
+    .stdout("bar\n")
+    .stderr(if cfg!(windows) { "echo bar\n" } else { "" })
+    .success();
+}
+
+#[test]
+fn unexport() {
+  Test::new()
+    .justfile(
+      "
+        [unix]
+        unexport JUST_TEST_VARIABLE
+
+        @foo:
+          echo ${JUST_TEST_VARIABLE:-unset}
+      ",
+    )
+    .env("JUST_TEST_VARIABLE", "foo")
+    .stdout(if cfg!(windows) { "foo\n" } else { "unset\n" })
+    .success();
+}
+
+#[test]
+fn function() {
+  Test::new()
+    .justfile(
+      "
+        [unix]
+        f() := 'unix'
+
+        [windows]
+        f() := 'windows'
+
+        foo:
+          @echo {{ f() }}
+      ",
+    )
+    .stdout(if cfg!(windows) { "windows\n" } else { "unix\n" })
+    .unstable()
+    .success();
+}
+
+#[test]
+fn module() {
+  Test::new()
+    .justfile(
+      "
+        [unix]
+        mod foo 'unix.just'
+
+        [windows]
+        mod foo 'windows.just'
+      ",
+    )
+    .write("unix.just", "bar:\n  @echo unix\n")
+    .write("windows.just", "bar:\n  @echo windows\n")
+    .arg("foo::bar")
+    .stdout(if cfg!(windows) { "windows\n" } else { "unix\n" })
+    .success();
+}
+
+#[test]
+fn disabled_module_file_not_required() {
+  Test::new()
+    .justfile(if cfg!(windows) {
+      "
+        [unix]
+        mod foo
+
+        bar:
+          @echo bar
+      "
+    } else {
+      "
+        [windows]
+        mod foo
+
+        bar:
+          @echo bar
+      "
+    })
+    .arg("bar")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn import() {
+  Test::new()
+    .justfile(
+      "
+        [unix]
+        import 'unix.just'
+
+        [windows]
+        import 'windows.just'
+      ",
+    )
+    .write("unix.just", "foo:\n  @echo unix\n")
+    .write("windows.just", "foo:\n  @echo windows\n")
+    .arg("foo")
+    .stdout(if cfg!(windows) { "windows\n" } else { "unix\n" })
+    .success();
+}
+
+#[test]
+fn disabled_import_file_not_required() {
+  Test::new()
+    .justfile(if cfg!(windows) {
+      "
+        [unix]
+        import 'foo.just'
+
+        bar:
+          @echo bar
+      "
+    } else {
+      "
+        [windows]
+        import 'foo.just'
+
+        bar:
+          @echo bar
+      "
+    })
+    .arg("bar")
+    .stdout("bar\n")
+    .success();
+}
diff --git a/tests/settings.rs b/tests/settings.rs
index a77ff80c..e5e2153b 100644
--- a/tests/settings.rs
+++ b/tests/settings.rs
@@ -1,5 +1,26 @@
 use super::*;
 
+#[test]
+fn invalid_attribute() {
+  Test::new()
+    .justfile(
+      "
+        [doc('bar')]
+        set quiet
+      ",
+    )
+    .stderr(
+      "
+        error: setting `quiet` has invalid attribute `doc`
+         ——▶ justfile:2:5
+          │
+        2 │ set quiet
+          │     ^^^^^
+      ",
+    )
+    .failure();
+}
+
 #[test]
 fn all_settings_allow_expressions() {
   Test::new()
```
