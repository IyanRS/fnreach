# Load multiple `.env` files

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/dotenv.rs b/tests/dotenv.rs
index c38d580e..12ec05e6 100644
--- a/tests/dotenv.rs
+++ b/tests/dotenv.rs
@@ -497,3 +497,175 @@ fn error_message() {
     .stderr_regex(r"error: failed to load environment file from `.*\.env`: .*")
     .failure();
 }
+
+#[test]
+fn path_list_last_wins() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-path := ['foo.env', 'bar.env']
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write("foo.env", "KEY=foo")
+    .write("bar.env", "KEY=bar")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn filename_list_loads_all_in_directory() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-filename := ['.env.foo', '.env.bar']
+
+        @foo:
+          echo $FOO $BAR $SHARED
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write(".env.foo", "FOO=foo\nSHARED=from-foo")
+    .write(".env.bar", "BAR=bar\nSHARED=from-bar")
+    .stdout("foo bar from-bar\n")
+    .success();
+}
+
+#[test]
+fn filename_list_stops_at_first_directory() {
+  Test::new()
+    .write(
+      "sub/justfile",
+      "set lists\nset dotenv-filename := ['.env.foo', '.env.bar']\n@foo:\n\techo \"${FOO:-unset} ${BAR:-unset}\"",
+    )
+    .write("sub/.env.foo", "FOO=foo")
+    .write(".env.bar", "BAR=bar")
+    .env("JUST_UNSTABLE", "1")
+    .current_dir("sub")
+    .args(["foo"])
+    .stdout("foo unset\n")
+    .success();
+}
+
+#[test]
+fn path_list_falls_through_to_filename_search() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-path := ['foo.env', 'bar.env']
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write(".env", "KEY=foo")
+    .stdout("foo\n")
+    .success();
+}
+
+#[test]
+fn list_override() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-override
+        set dotenv-path := ['foo.env', 'bar.env']
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .env("KEY", "environment")
+    .write("foo.env", "KEY=foo")
+    .write("bar.env", "KEY=bar")
+    .stdout("bar\n")
+    .success();
+}
+
+#[test]
+fn list_does_not_override_environment() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-path := ['foo.env', 'bar.env']
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .env("KEY", "environment")
+    .write("foo.env", "KEY=foo")
+    .write("bar.env", "KEY=bar")
+    .stdout("environment\n")
+    .success();
+}
+
+#[test]
+fn required_satisfied_by_one_file() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-required
+        set dotenv-path := ['missing.env', 'present.env']
+
+        @foo:
+          echo $KEY
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write("present.env", "KEY=foo")
+    .stdout("foo\n")
+    .success();
+}
+
+#[test]
+fn empty_filename_list_is_unset() {
+  Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-filename := []
+
+        @foo:
+          echo ${KEY:-unset}
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .write(".env", "KEY=foo")
+    .stdout("unset\n")
+    .success();
+}
+
+#[test]
+fn filename_list_requires_lists_setting() {
+  Test::new()
+    .justfile(
+      "
+        set dotenv-filename := ['foo', 'bar']
+
+        foo:
+      ",
+    )
+    .stderr(
+      "
+        error: list literals require `set lists`
+         ——▶ justfile:1:24
+          │
+        1 │ set dotenv-filename := ['foo', 'bar']
+          │                        ^
+      ",
+    )
+    .failure();
+}
diff --git a/tests/json.rs b/tests/json.rs
index a199be05..f25c774d 100644
--- a/tests/json.rs
+++ b/tests/json.rs
@@ -81,6 +81,13 @@ struct Recipe<'a> {
   shebang: bool,
 }
 
+#[derive(Debug, Deserialize, PartialEq, Serialize)]
+#[serde(untagged)]
+enum Dotenv<'a> {
+  Many(Vec<&'a str>),
+  One(&'a str),
+}
+
 #[derive(Debug, Default, Deserialize, PartialEq, Serialize)]
 #[serde(deny_unknown_fields)]
 struct Settings<'a> {
@@ -88,10 +95,10 @@ struct Settings<'a> {
   allow_duplicate_variables: bool,
   default_list: bool,
   default_script: bool,
-  dotenv_filename: Option<&'a str>,
+  dotenv_filename: Option<Dotenv<'a>>,
   dotenv_load: bool,
   dotenv_override: bool,
-  dotenv_path: Option<&'a str>,
+  dotenv_path: Option<Dotenv<'a>>,
   dotenv_required: bool,
   export: bool,
   fallback: bool,
@@ -715,8 +722,8 @@ fn settings() {
         allow_duplicate_recipes: true,
         default_list: true,
         default_script: true,
-        dotenv_filename: Some("filename"),
-        dotenv_path: Some("path"),
+        dotenv_filename: Some(Dotenv::One("filename")),
+        dotenv_path: Some(Dotenv::One("path")),
         dotenv_load: true,
         export: true,
         fallback: true,
@@ -734,6 +741,48 @@ fn settings() {
   );
 }
 
+#[test]
+fn dotenv_filename_list() {
+  let test = Test::new()
+    .justfile(
+      "
+        set lists
+        set dotenv-filename := ['foo', 'bar']
+
+        foo:
+      ",
+    )
+    .env("JUST_UNSTABLE", "1")
+    .args(["--dump", "--dump-format", "json"])
+    .stdout_regex(".*");
+
+  let mut expected = Module {
+    first: Some("foo"),
+    recipes: [(
+      "foo",
+      Recipe {
+        name: "foo",
+        namepath: "foo",
+        ..default()
+      },
+    )]
+    .into(),
+    settings: Settings {
+      dotenv_filename: Some(Dotenv::Many(vec!["foo", "bar"])),
+      lists: true,
+      ..default()
+    },
+    ..default()
+  };
+
+  fix_source(test.tempdir.path(), &mut expected);
+
+  let stdout = test.success().stdout;
+  let actual = serde_json::from_str::<Module>(&stdout).unwrap();
+
+  pretty_assertions::assert_eq!(actual, expected);
+}
+
 #[test]
 fn shebang() {
   case(
```
