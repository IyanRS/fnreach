# Allow multiple `--dotenv-filename` and `--dotenv-path` options

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/dotenv.rs b/tests/dotenv.rs
index 12ec05e6..a649cd84 100644
--- a/tests/dotenv.rs
+++ b/tests/dotenv.rs
@@ -669,3 +669,62 @@ fn filename_list_requires_lists_setting() {
     )
     .failure();
 }
+
+#[test]
+fn path_argument_list() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write("foo.env", "KEY=foo")
+    .write("bar.env", "KEY=bar")
+    .args(["--dotenv-path", "foo.env", "--dotenv-path", "bar.env"])
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn filename_argument_list() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+
+        @foo:
+          echo $FOO $BAR
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write(".env.foo", "FOO=foo")
+    .write(".env.bar", "BAR=bar")
+    .args([
+      "--dotenv-filename",
+      ".env.foo",
+      "--dotenv-filename",
+      ".env.bar",
+    ])
+    .stdout("foo bar\n")
+    .success();
+}
+
+#[test]
+fn multiple_arguments_require_lists_setting() {
+  Test::new()
+    .justfile(
+      "
+        @foo:
+          echo $KEY
+      ",
+    )
+    .args(["--dotenv-path", "foo.env", "--dotenv-path", "bar.env"])
+    .stderr(
+      "error: multiple `--dotenv-filename` or `--dotenv-path` arguments require `set lists`\n",
+    )
+    .failure();
+}
```
