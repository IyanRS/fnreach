# Tracking Issue for inherit-default-features

### Summary

RFC: [#3945](https://github.com/rust-lang/rfcs/pull/3945)
Original issue: #12162
Implementation: TODO
Documentation: TODO

This allows setting a dependency with `default-features = false` when inheriting from a workspace where default-features is not disabled.



### Unresolved Issues

_No response_

### Future Extensions

_No response_

### About tracking issues

Tracking issues are used to record the overall progress of implementation.
They are also used as hubs connecting to other relevant issues, e.g., bugs or open design questions.
A tracking issue is however *not* meant for large scale discussion, questions, or bug reports about a feature.
Instead, open a dedicated issue for the specific matter and add the relevant feature gate label.

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/Cargo.toml b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/Cargo.toml
new file mode 100644
index 000000000..e407970d1
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/Cargo.toml
@@ -0,0 +1,6 @@
+[workspace]
+members = ["foo", "bar"]
+resolver = "3"
+
+[workspace.dependencies]
+foo = { version = "0.0.0", path = "./foo", default-features = false }
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/bar/Cargo.toml b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/bar/Cargo.toml
new file mode 100644
index 000000000..3bd66f7b4
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/bar/Cargo.toml
@@ -0,0 +1,6 @@
+[package]
+name = "bar"
+version = "0.0.0"
+edition = "2024"
+
+[dependencies]
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/bar/src/lib.rs b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/bar/src/lib.rs
new file mode 100644
index 000000000..8b1378917
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/bar/src/lib.rs
@@ -0,0 +1 @@
+
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/foo/Cargo.toml b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/foo/Cargo.toml
new file mode 100644
index 000000000..c0a92ea13
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/foo/Cargo.toml
@@ -0,0 +1,4 @@
+[package]
+name = "foo"
+version = "0.0.0"
+edition = "2024"
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/foo/src/lib.rs b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/foo/src/lib.rs
new file mode 100644
index 000000000..8b1378917
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/in/foo/src/lib.rs
@@ -0,0 +1 @@
+
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/mod.rs b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/mod.rs
new file mode 100644
index 000000000..390b209ef
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/mod.rs
@@ -0,0 +1,25 @@
+use crate::prelude::*;
+use cargo_test_support::Project;
+use cargo_test_support::compare::assert_ui;
+use cargo_test_support::current_dir;
+use cargo_test_support::file;
+use cargo_test_support::str;
+
+#[cargo_test]
+fn case() {
+    cargo_test_support::registry::init();
+    let project = Project::from_template(current_dir!().join("in"));
+    let project_root = project.root();
+    let cwd = &project_root;
+
+    snapbox::cmd::Command::cargo_ui()
+        .arg("add")
+        .args(["foo", "--default-features", "-p", "bar"])
+        .current_dir(cwd)
+        .assert()
+        .success()
+        .stdout_eq(str![""])
+        .stderr_eq(file!["stderr.term.svg"]);
+
+    assert_ui().subset_matches(current_dir!().join("out"), &project_root);
+}
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/Cargo.toml b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/Cargo.toml
new file mode 100644
index 000000000..e407970d1
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/Cargo.toml
@@ -0,0 +1,6 @@
+[workspace]
+members = ["foo", "bar"]
+resolver = "3"
+
+[workspace.dependencies]
+foo = { version = "0.0.0", path = "./foo", default-features = false }
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/bar/Cargo.toml b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/bar/Cargo.toml
new file mode 100644
index 000000000..d2b90a2d2
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/bar/Cargo.toml
@@ -0,0 +1,7 @@
+[package]
+name = "bar"
+version = "0.0.0"
+edition = "2024"
+
+[dependencies]
+foo = { workspace = true, default-features = true }
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/bar/src/lib.rs b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/bar/src/lib.rs
new file mode 100644
index 000000000..8b1378917
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/bar/src/lib.rs
@@ -0,0 +1 @@
+
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/foo/Cargo.toml b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/foo/Cargo.toml
new file mode 100644
index 000000000..c0a92ea13
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/foo/Cargo.toml
@@ -0,0 +1,4 @@
+[package]
+name = "foo"
+version = "0.0.0"
+edition = "2024"
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/foo/src/lib.rs b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/foo/src/lib.rs
new file mode 100644
index 000000000..8b1378917
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/out/foo/src/lib.rs
@@ -0,0 +1 @@
+
diff --git a/tests/testsuite/cargo_add/inherit_default_features_2024_edition/stderr.term.svg b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/stderr.term.svg
new file mode 100644
index 000000000..6f612421c
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_default_features_2024_edition/stderr.term.svg
@@ -0,0 +1,27 @@
+<svg width="740px" height="56px" xmlns="http://www.w3.org/2000/svg">
+  <style>
+    .fg { fill: #AAAAAA }
+    .bg { fill: #000000 }
+    .fg-bright-green { fill: #55FF55 }
+    .container {
+      padding: 0 10px;
+      line-height: 18px;
+    }
+    .bold { font-weight: bold; }
+    tspan {
+      font: 14px SFMono-Regular, Consolas, Liberation Mono, Menlo, monospace;
+      white-space: pre;
+      line-height: 18px;
+    }
+  </style>
+
+  <rect width="100%" height="100%" y="0" rx="4.5" class="bg" />
+
+  <text xml:space="preserve" class="container fg">
+    <tspan x="10px" y="28px"><tspan class="fg-bright-green bold">      Adding</tspan><tspan> foo (workspace) to dependencies</tspan>
+</tspan>
+    <tspan x="10px" y="46px">
+</tspan>
+  </text>
+
+</svg>
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/Cargo.toml b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/Cargo.toml
new file mode 100644
index 000000000..84ae7d266
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/Cargo.toml
@@ -0,0 +1,6 @@
+[workspace]
+members = ["foo", "bar"]
+resolver = "3"
+
+[workspace.dependencies]
+foo = { version = "0.0.0", path = "./foo", default-features = true }
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/bar/Cargo.toml b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/bar/Cargo.toml
new file mode 100644
index 000000000..3bd66f7b4
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/bar/Cargo.toml
@@ -0,0 +1,6 @@
+[package]
+name = "bar"
+version = "0.0.0"
+edition = "2024"
+
+[dependencies]
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/bar/src/lib.rs b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/bar/src/lib.rs
new file mode 100644
index 000000000..e69de29bb
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/foo/Cargo.toml b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/foo/Cargo.toml
new file mode 100644
index 000000000..c0a92ea13
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/foo/Cargo.toml
@@ -0,0 +1,4 @@
+[package]
+name = "foo"
+version = "0.0.0"
+edition = "2024"
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/foo/src/lib.rs b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/in/foo/src/lib.rs
new file mode 100644
index 000000000..e69de29bb
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/mod.rs b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/mod.rs
new file mode 100644
index 000000000..976fe41d8
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/mod.rs
@@ -0,0 +1,25 @@
+use crate::prelude::*;
+use cargo_test_support::Project;
+use cargo_test_support::compare::assert_ui;
+use cargo_test_support::current_dir;
+use cargo_test_support::file;
+use cargo_test_support::str;
+
+#[cargo_test]
+fn case() {
+    cargo_test_support::registry::init();
+    let project = Project::from_template(current_dir!().join("in"));
+    let project_root = project.root();
+    let cwd = &project_root;
+
+    snapbox::cmd::Command::cargo_ui()
+        .arg("add")
+        .args(["foo", "--no-default-features", "-p", "bar"])
+        .current_dir(cwd)
+        .assert()
+        .success()
+        .stdout_eq(str![""])
+        .stderr_eq(file!["stderr.term.svg"]);
+
+    assert_ui().subset_matches(current_dir!().join("out"), &project_root);
+}
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/Cargo.toml b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/Cargo.toml
new file mode 100644
index 000000000..84ae7d266
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/Cargo.toml
@@ -0,0 +1,6 @@
+[workspace]
+members = ["foo", "bar"]
+resolver = "3"
+
+[workspace.dependencies]
+foo = { version = "0.0.0", path = "./foo", default-features = true }
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/bar/Cargo.toml b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/bar/Cargo.toml
new file mode 100644
index 000000000..04c5dac7e
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/bar/Cargo.toml
@@ -0,0 +1,7 @@
+[package]
+name = "bar"
+version = "0.0.0"
+edition = "2024"
+
+[dependencies]
+foo = { workspace = true, default-features = false }
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/bar/src/lib.rs b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/bar/src/lib.rs
new file mode 100644
index 000000000..e69de29bb
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/foo/Cargo.toml b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/foo/Cargo.toml
new file mode 100644
index 000000000..c0a92ea13
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/foo/Cargo.toml
@@ -0,0 +1,4 @@
+[package]
+name = "foo"
+version = "0.0.0"
+edition = "2024"
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/foo/src/lib.rs b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/out/foo/src/lib.rs
new file mode 100644
index 000000000..e69de29bb
diff --git a/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/stderr.term.svg b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/stderr.term.svg
new file mode 100644
index 000000000..6f612421c
--- /dev/null
+++ b/tests/testsuite/cargo_add/inherit_no_default_features_2024_edition/stderr.term.svg
@@ -0,0 +1,27 @@
+<svg width="740px" height="56px" xmlns="http://www.w3.org/2000/svg">
+  <style>
+    .fg { fill: #AAAAAA }
+    .bg { fill: #000000 }
+    .fg-bright-green { fill: #55FF55 }
+    .container {
+      padding: 0 10px;
+      line-height: 18px;
+    }
+    .bold { font-weight: bold; }
+    tspan {
+      font: 14px SFMono-Regular, Consolas, Liberation Mono, Menlo, monospace;
+      white-space: pre;
+      line-height: 18px;
+    }
+  </style>
+
+  <rect width="100%" height="100%" y="0" rx="4.5" class="bg" />
+
+  <text xml:space="preserve" class="container fg">
+    <tspan x="10px" y="28px"><tspan class="fg-bright-green bold">      Adding</tspan><tspan> foo (workspace) to dependencies</tspan>
+</tspan>
+    <tspan x="10px" y="46px">
+</tspan>
+  </text>
+
+</svg>
diff --git a/tests/testsuite/cargo_add/mod.rs b/tests/testsuite/cargo_add/mod.rs
index bd9024466..d097eaf87 100644
--- a/tests/testsuite/cargo_add/mod.rs
+++ b/tests/testsuite/cargo_add/mod.rs
@@ -48,6 +48,8 @@ mod git_rev;
 mod git_tag;
 mod help;
 mod infer_prerelease;
+mod inherit_default_features_2024_edition;
+mod inherit_no_default_features_2024_edition;
 mod invalid_arg;
 mod invalid_git_name;
 mod invalid_inherited_dependency;
diff --git a/tests/testsuite/inheritable_workspace_fields.rs b/tests/testsuite/inheritable_workspace_fields.rs
index 3ba7082e7..efa3b1acb 100644
--- a/tests/testsuite/inheritable_workspace_fields.rs
+++ b/tests/testsuite/inheritable_workspace_fields.rs
@@ -1539,7 +1539,7 @@ fn warn_inherit_def_feat_true_member_def_feat_false() {
         .build();
 
     p.cargo("check").with_stderr_data(str![[r#"
-[WARNING] Cargo.toml: `default-features` is ignored for dep, since `default-features` was true for `workspace.dependencies.dep`, this could become a hard error in the future
+[WARNING] Cargo.toml: `default-features` is ignored for dep, since `default-features` was true for `workspace.dependencies.dep`; overriding workspace `default-features` to false requires Rust 1.99+ and the 2024 edition
 [WARNING] `bar` (manifest) generated 1 warning
 [UPDATING] `dummy-registry` index
 [LOCKING] 2 packages to highest compatible versions
@@ -1555,7 +1555,7 @@ fn warn_inherit_def_feat_true_member_def_feat_false() {
 }
 
 #[cargo_test]
-fn warn_inherit_def_feat_true_member_def_feat_false_2024_edition() {
+fn inherit_def_feat_true_member_def_feat_false_2024_edition() {
     Package::new("dep", "0.1.0")
         .feature("default", &["fancy_dep"])
         .add_dep(Dependency::new("fancy_dep", "0.2").optional(true))
@@ -1586,15 +1586,14 @@ fn warn_inherit_def_feat_true_member_def_feat_false_2024_edition() {
         .build();
 
     p.cargo("check")
-        .with_status(101)
         .with_stderr_data(str![[r#"
-[ERROR] failed to parse manifest at `[ROOT]/foo/Cargo.toml`
-
-Caused by:
-  error inheriting `dep` from workspace root manifest's `workspace.dependencies.dep`
-
-Caused by:
-  `default-features = false` cannot override workspace's `default-features`
+[UPDATING] `dummy-registry` index
+[LOCKING] 1 package to highest Rust [..] compatible version
+[DOWNLOADING] crates ...
+[DOWNLOADED] dep v0.1.0 (registry `dummy-registry`)
+[CHECKING] dep v0.1.0
+[CHECKING] bar v0.2.0 ([ROOT]/foo)
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
 "#]])
         .run();
@@ -1632,7 +1631,7 @@ fn warn_inherit_simple_member_def_feat_false() {
         .build();
 
     p.cargo("check").with_stderr_data(str![[r#"
-[WARNING] Cargo.toml: `default-features` is ignored for dep, since `default-features` was not specified for `workspace.dependencies.dep`, this could become a hard error in the future
+[WARNING] Cargo.toml: `default-features` is ignored for dep, since `default-features` was not specified for `workspace.dependencies.dep`; overriding workspace `default-features` to false requires Rust 1.99+ and the 2024 edition
 [WARNING] `bar` (manifest) generated 1 warning
 [UPDATING] `dummy-registry` index
 [LOCKING] 2 packages to highest compatible versions
@@ -1648,7 +1647,7 @@ fn warn_inherit_simple_member_def_feat_false() {
 }
 
 #[cargo_test]
-fn warn_inherit_simple_member_def_feat_false_2024_edition() {
+fn inherit_simple_member_def_feat_false_2024_edition() {
     Package::new("dep", "0.1.0")
         .feature("default", &["fancy_dep"])
         .add_dep(Dependency::new("fancy_dep", "0.2").optional(true))
@@ -1679,15 +1678,14 @@ fn warn_inherit_simple_member_def_feat_false_2024_edition() {
         .build();
 
     p.cargo("check")
-        .with_status(101)
         .with_stderr_data(str![[r#"
-[ERROR] failed to parse manifest at `[ROOT]/foo/Cargo.toml`
-
-Caused by:
-  error inheriting `dep` from workspace root manifest's `workspace.dependencies.dep`
-
-Caused by:
-  `default-features = false` cannot override workspace's `default-features`
+[UPDATING] `dummy-registry` index
+[LOCKING] 1 package to highest Rust [..] compatible version
+[DOWNLOADING] crates ...
+[DOWNLOADED] dep v0.1.0 (registry `dummy-registry`)
+[CHECKING] dep v0.1.0
+[CHECKING] bar v0.2.0 ([ROOT]/foo)
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
 "#]])
         .run();
```
