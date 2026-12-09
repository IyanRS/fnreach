# Moving CARGO_HOME invalidates target caches

### Problem

When the `CARGO_HOME` folder is moved to a new location, subsequent builds invalidate `target` folder caches because source file paths were updated. This is relevant in CI, where a cache folder can be placed in a new location for every build. If the path changes, there is no way to cache crates, so they must be rebuilt every time.

### Steps

```
$ export CARGO_HOME=$(pwd)/home1
$ cargo new foo
     Created binary (application) `foo` package
$ cd foo
$ echo 'serde = "*"' >> Cargo.toml
$ cargo build
    Updating crates.io index
  Downloaded serde v1.0.140
  Downloaded 1 crate (76.4 KB) in 0.28s
   Compiling serde v1.0.140
   Compiling foo v0.1.0 (/private/tmp/repro/foo)
    Finished dev [unoptimized + debuginfo] target(s) in 2m 33s
$ cd ..
$ mv home1 home2
$ export CARGO_HOME=$(pwd)/home2
$ cd foo
$ cargo build
   Compiling serde v1.0.140
   Compiling foo v0.1.0 (/private/tmp/repro/foo)
    Finished dev [unoptimized + debuginfo] target(s) in 4.74s
```

Note that `serde` is built twice, after the `CARGO_HOME` folder is moved.

### Possible Solution(s)

Perhaps it is possible to have the `CARGO_HOME` portion of crate build paths replaced with something that does not change?

### Notes

_No response_

### Version

_No response_

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/profile_trim_paths.rs b/tests/testsuite/profile_trim_paths.rs
index 2fdfea835..bd14e5df7 100644
--- a/tests/testsuite/profile_trim_paths.rs
+++ b/tests/testsuite/profile_trim_paths.rs
@@ -2203,3 +2203,180 @@ fn path_dependency_outside_workspace_moved_trim_paths_object() {
 fn path_dependency_outside_workspace_moved_trim_paths_all() {
     path_dep_outside_ws_and_move("all", true);
 }
+
+/// Builds a package and then moves `CARGO_HOME` to a new location.
+fn cargo_home_moved_trim_paths(
+    trim_paths: &str,
+) -> (cargo_test_support::Project, std::path::PathBuf) {
+    Package::new("bar", "0.0.1")
+        .file("Cargo.toml", &basic_manifest("bar", "0.0.1"))
+        .file("src/lib.rs", r#"pub fn f() { println!("{}", file!()); }"#)
+        .publish();
+    let git_project = git::new("baz", |project| {
+        project
+            .file("Cargo.toml", &basic_manifest("baz", "0.0.1"))
+            .file("src/lib.rs", r#"pub fn f() { println!("{}", file!()); }"#)
+    });
+    let url = git_project.url();
+
+    let p = project()
+        .file(
+            "Cargo.toml",
+            &format!(
+                r#"
+                [package]
+                name = "foo"
+                version = "0.0.1"
+                edition = "2015"
+
+                [dependencies]
+                bar = "0.0.1"
+                baz = {{ git = "{url}" }}
+
+                [profile.dev]
+                trim-paths = "{trim_paths}"
+           "#
+            ),
+        )
+        .file("src/main.rs", "fn main() { bar::f(); baz::f(); }")
+        .build();
+
+    p.cargo("build").run();
+
+    let new_cargo_home = paths::home().join(".cargo-moved");
+    std::fs::rename(paths::cargo_home(), &new_cargo_home).unwrap();
+
+    (p, new_cargo_home)
+}
+
+#[cargo_test]
+fn cargo_home_moved_trim_paths_none() {
+    let (p, new_cargo_home) = cargo_home_moved_trim_paths("none");
+
+    p.cargo("build --verbose")
+        .env("CARGO_HOME", &new_cargo_home)
+        .with_stderr_data(
+            str![[r#"
+[DIRTY] bar v0.0.1: the path to the source changed
+[COMPILING] bar v0.0.1
+[RUNNING] `rustc --crate-name bar [..]`
+[DIRTY] baz v0.0.1 ([ROOTURL]/baz#[..]): the path to the source changed
+[COMPILING] baz v0.0.1 ([ROOTURL]/baz#[..])
+[RUNNING] `rustc --crate-name baz [..]`
+[COMPILING] foo v0.0.1 ([ROOT]/foo)
+[RUNNING] `rustc --crate-name foo [..]`
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+[DIRTY] foo v0.0.1 ([ROOT]/foo): info of dependency `[..]` changed
+
+"#]]
+            .unordered(),
+        )
+        .run();
+
+    p.process(&p.bin("foo"))
+        .with_stdout_data(str![[r#"
+[ROOT]/home/.cargo-moved/registry/src/-[..]/bar-0.0.1/src/lib.rs
+[ROOT]/home/.cargo-moved/git/checkouts/baz-[HASH]/[..]/src/lib.rs
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn cargo_home_moved_trim_paths_object() {
+    let (p, new_cargo_home) = cargo_home_moved_trim_paths("object");
+
+    p.cargo("build --verbose")
+        .env("CARGO_HOME", &new_cargo_home)
+        .with_stderr_data(
+            str![[r#"
+[FRESH] bar v0.0.1
+[FRESH] baz v0.0.1 ([ROOTURL]/baz#[..])
+[FRESH] foo v0.0.1 ([ROOT]/foo)
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]]
+            .unordered(),
+        )
+        .run();
+
+    p.process(&p.bin("foo"))
+        .with_stdout_data(str![[r#"
+/cargo/registry/[..]/bar-0.0.1/src/lib.rs
+/cargo/git/[..]/src/lib.rs
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn cargo_home_moved_trim_paths_all() {
+    let (p, new_cargo_home) = cargo_home_moved_trim_paths("all");
+
+    p.cargo("build --verbose")
+        .env("CARGO_HOME", &new_cargo_home)
+        .with_stderr_data(
+            str![[r#"
+[FRESH] bar v0.0.1
+[FRESH] baz v0.0.1 ([ROOTURL]/baz#[..])
+[FRESH] foo v0.0.1 ([ROOT]/foo)
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]]
+            .unordered(),
+        )
+        .run();
+
+    p.process(&p.bin("foo"))
+        .with_stdout_data(str![[r#"
+/cargo/registry/[..]/bar-0.0.1/src/lib.rs
+/cargo/git/[..]/src/lib.rs
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn cargo_home_moved_trim_paths_object_with_diagnostics() {
+    Package::new("bar", "0.0.1")
+        .file("Cargo.toml", &basic_manifest("bar", "0.0.1"))
+        .file("src/lib.rs", "pub fn f() { let unused = 0; }")
+        .publish();
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                [package]
+                name = "foo"
+                version = "0.0.1"
+                edition = "2015"
+
+                [dependencies]
+                bar = "0.0.1"
+
+                [profile.dev]
+                trim-paths = "object"
+           "#,
+        )
+        .file("src/lib.rs", "")
+        .build();
+
+    // `-vv` shows warnings of non-local packages.
+    p.cargo("build -vv").run();
+
+    let new_cargo_home = paths::home().join(".cargo-moved");
+    std::fs::rename(paths::cargo_home(), &new_cargo_home).unwrap();
+
+    // The `object` scope doesn't remap diagnostics,
+    // so cached warning replay still points to old `.cargo` rather than `.cargo-moved`.
+    p.cargo("build -vv")
+        .env("CARGO_HOME", &new_cargo_home)
+        .with_stderr_data(str![[r#"
+...
+[FRESH] bar v0.0.1
+[WARNING] unused variable: `unused`
+ --> [ROOT]/home/.cargo/registry/src/-[..]/bar-0.0.1/src/lib.rs:1:18
+...
+"#]])
+        .run();
+}
```
