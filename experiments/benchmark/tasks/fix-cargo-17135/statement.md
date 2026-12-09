# indirect artifact dependency with non-default target causes panic

### Problem

My package uses a dependency  (the upcoming version of [`bootloader`](https://github.com/rust-osdev/bootloader)) which itself has a artifact dependency on another package (`bootloader-x86_64-bios`) with a non-default target (`x86_64-unknown-none`). Trying to compile causes a panic:
```console
$ RUST_BACKTRACE=1 cargo run -p runner -- 
thread 'main' panicked at 'no entry found for key', src/tools/cargo/src/cargo/core/compiler/build_context/target_info.rs:875:40
stack backtrace:
   0: rust_begin_unwind
             at /rustc/88860d5474a32f507dde8fba8df35fd2064f11b9/library/std/src/panicking.rs:584:5
   1: core::panicking::panic_fmt
             at /rustc/88860d5474a32f507dde8fba8df35fd2064f11b9/library/core/src/panicking.rs:142:14
   2: core::panicking::panic_display
             at /rustc/88860d5474a32f507dde8fba8df35fd2064f11b9/library/core/src/panicking.rs:72:5
   3: core::panicking::panic_str
             at /rustc/88860d5474a32f507dde8fba8df35fd2064f11b9/library/core/src/panicking.rs:56:5
   4: core::option::expect_failed
             at /rustc/88860d5474a32f507dde8fba8df35fd2064f11b9/library/core/src/option.rs:1855:5
   5: <cargo::core::compiler::build_context::target_info::RustcTargetData>::info
   6: <core::iter::adapters::map::Map<std::collections::hash::set::Iter<cargo::core::compiler::compile_kind::CompileKind>, <cargo::core::compiler::compilation::Compilation>::new::{closure#0}> as core::iter::traits::iterator::Iterator>::fold::<(), core::iter::traits::iterator::Iterator::for_each::call<(cargo::core::compiler::compile_kind::CompileKind, std::path::PathBuf), <hashbrown::map::HashMap<cargo::core::compiler::compile_kind::CompileKind, std::path::PathBuf, std::collections::hash::map::RandomState> as core::iter::traits::collect::Extend<(cargo::core::compiler::compile_kind::CompileKind, std::path::PathBuf)>>::extend<core::iter::adapters::map::Map<std::collections::hash::set::Iter<cargo::core::compiler::compile_kind::CompileKind>, <cargo::core::compiler::compilation::Compilation>::new::{closure#0}>>::{closure#0}>::{closure#0}>
   7: <std::collections::hash::map::HashMap<cargo::core::compiler::compile_kind::CompileKind, std::path::PathBuf> as core::iter::traits::collect::FromIterator<(cargo::core::compiler::compile_kind::CompileKind, std::path::PathBuf)>>::from_iter::<core::iter::adapters::map::Map<std::collections::hash::set::Iter<cargo::core::compiler::compile_kind::CompileKind>, <cargo::core::compiler::compilation::Compilation>::new::{closure#0}>>
   8: <cargo::core::compiler::compilation::Compilation>::new
   9: <cargo::core::compiler::context::Context>::new
  10: cargo::ops::cargo_compile::compile_ws
  11: cargo::ops::cargo_compile::compile
  12: cargo::ops::cargo_run::run
  13: cargo::commands::run::exec
  14: cargo::cli::main
  15: cargo::main
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
```

### Steps

I setup a small project to reproduce this easily:
1. Clone https://github.com/Freax13/bindeps-failure
2. Run `cargo +nightly build -Z bindeps`

### Possible Solution(s)

_No response_

### Notes

AFAICT this code is the root of the problem: It only collects compile kinds for artifact dependencies of direct dependencies of any workspace crate:
https://github.com/rust-lang/cargo/blob/9fa2bba6791f9df06a13dbfe18bf7add9b9b2d1b/src/cargo/core/compiler/build_context/target_info.rs#L796-L819



### Version

```text
cargo 1.60.0 (d1fd9fe 2022-03-01)
release: 1.60.0
commit-hash: d1fd9fe2c40a1a56af9132b5c92ab963ac7ae422
commit-date: 2022-03-01
host: x86_64-unknown-linux-gnu
libgit2: 1.3.0 (sys:0.13.23 vendored)
libcurl: 7.80.0-DEV (sys:0.4.51+curl-7.80.0 vendored ssl:OpenSSL/1.1.1m)
os: Ubuntu 20.04 (focal) [64-bit]
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/artifact_dep.rs b/tests/testsuite/artifact_dep.rs
index db28f921e..4842127bc 100644
--- a/tests/testsuite/artifact_dep.rs
+++ b/tests/testsuite/artifact_dep.rs
@@ -9,7 +9,7 @@ use cargo_test_support::compare::assert_e2e;
 use cargo_test_support::registry::{Package, RegistryBuilder};
 use cargo_test_support::str;
 use cargo_test_support::{
-    Project, basic_bin_manifest, basic_manifest, cross_compile, project, publish, registry,
+    Project, basic_bin_manifest, basic_manifest, cross_compile, git, project, publish, registry,
     rustc_host,
 };
 
@@ -3318,6 +3318,155 @@ Caused by:
         .run();
 }
 
+#[cargo_test]
+fn transitive_artifact_dep_with_target_and_platform_specific_dep() {
+    // Regression test: an artifact dependency reached through a *non-member*
+    // dependency and built for a non-default `target` must not panic during
+    // resolution when the artifact's package has a platform-specific
+    // dependency.
+    //
+    // Target info is gathered up front only from workspace members, so a target
+    // introduced solely by a transitive artifact dependency is unknown. When
+    // such an artifact's package also has a `[target.'cfg(..)'.dependencies]`
+    // entry, collecting the downloadable deps for the artifact's target
+    // platform evaluates that `cfg` against the missing target info, which used
+    // to `unwrap()` a `None` and panic.
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                [package]
+                name = "foo"
+                version = "0.0.0"
+                edition = "2015"
+
+                [dependencies]
+                bar = { path = "bar/" }
+            "#,
+        )
+        .file("src/lib.rs", "")
+        .file(
+            "bar/Cargo.toml",
+            r#"
+                [package]
+                name = "bar"
+                version = "0.0.0"
+                edition = "2015"
+
+                [dependencies]
+                baz = { path = "baz/", artifact = "bin", target = "x86_64-unknown-none" }
+            "#,
+        )
+        .file("bar/src/lib.rs", "")
+        .file(
+            "bar/baz/Cargo.toml",
+            r#"
+                [package]
+                name = "baz"
+                version = "0.0.0"
+                edition = "2015"
+
+                [target.'cfg(unix)'.dependencies]
+                qux = { path = "qux/" }
+            "#,
+        )
+        .file("bar/baz/src/main.rs", "fn main() {}")
+        .file("bar/baz/qux/Cargo.toml", &basic_manifest("qux", "0.0.0"))
+        .file("bar/baz/qux/src/lib.rs", "")
+        .build();
+
+    p.cargo("tree -Z bindeps")
+        .masquerade_as_nightly_cargo(&["bindeps"])
+        .with_stdout_data(str![[r#"
+foo v0.0.0 ([ROOT]/foo)
+└── bar v0.0.0 ([ROOT]/foo/bar)
+    └── baz v0.0.0 ([ROOT]/foo/bar/baz)
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn transitive_build_script_artifact_dep_with_target() {
+    // Regression test for #16881: a git dependency with a build script has a
+    // path artifact build-dependency that introduces a non-default target.
+    // The target is only reachable transitively, so it must still be
+    // registered before dependency collection evaluates target cfgs.
+    if cross_compile_disabled() {
+        return;
+    }
+    let target = cross_compile::alternate();
+    let fdb = git::new("fdb", |project| {
+        project
+            .file(
+                "Cargo.toml",
+                &format!(
+                    r#"
+                        [package]
+                        name = "fdb"
+                        version = "0.0.0"
+                        edition = "2015"
+                        build = "build.rs"
+
+                        [dependencies]
+                        redux_helper32 = {{ path = "redux_helper32/" }}
+
+                        [build-dependencies]
+                        redux_helper32 = {{ path = "redux_helper32/", artifact = "bin", target = "{target}" }}
+                    "#,
+                ),
+            )
+            .file("src/lib.rs", "")
+            .file(
+                "build.rs",
+                r#"fn main() {
+                    let bin = std::env::var_os("CARGO_BIN_FILE_REDUX_HELPER32").unwrap();
+                    assert!(std::path::PathBuf::from(bin).exists());
+                }"#,
+            )
+            .file(
+                "redux_helper32/Cargo.toml",
+                r#"
+                    [package]
+                    name = "redux_helper32"
+                    version = "0.0.0"
+                    edition = "2015"
+
+                    [target.'cfg(unix)'.dependencies]
+                    qux = { path = "qux/" }
+                "#,
+            )
+            .file("redux_helper32/src/lib.rs", "")
+            .file("redux_helper32/src/main.rs", "fn main() {}")
+            .file("redux_helper32/qux/Cargo.toml", &basic_manifest("qux", "0.0.0"))
+            .file("redux_helper32/qux/src/lib.rs", "")
+    });
+
+    let p = project()
+        .file(
+            "Cargo.toml",
+            &format!(
+                r#"
+                    [package]
+                    name = "foo"
+                    version = "0.0.0"
+                    edition = "2015"
+
+                    [dependencies]
+                    fdb = {{ git = '{}' }}
+                "#,
+                fdb.url()
+            ),
+        )
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("check -Z bindeps")
+        .masquerade_as_nightly_cargo(&["bindeps"])
+        .with_status(0)
+        .run();
+}
+
 #[cargo_test]
 fn build_only_specified_artifact_library() {
     // Create a project with:
```
