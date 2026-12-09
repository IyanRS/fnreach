# cargo check --all-targets triggers `dead_code_pub_in_binary` on library tests.

### Problem

with cargo check --all-targets, the `dead_code_pub_in_binary` lint fires on the public items of a library, reported against `tmp (lib test)`. 
this is because cargo compiles the library’s unit tests with `--test` and no `--crate-type`, and rustc treats the test harness as an executable. the original report and a minimal repro are in rust-lang/rust#159078.

actual behavior:
warning: function hello is never used, reported for `tmp (lib test)`.

expected behavior:
no warning for the lib test. the lint should still fire for binary-like targets (rust-lang/rust#159078 says unused pub items in examples/ and tests/ should still be linted).

locally reproduced:
```
warning: function `hello` is never used
 --> src\lib.rs:5:8
  |
5 | pub fn hello() {}
  |        ^^^^^

warning: `tmp (lib test)` generated 1 warning
```

### Steps

steps:
1. cargo init --name tmp --lib --vcs=none
2. add this to Cargo.toml:
```toml
[lints] 
rust.dead_code_pub_in_binary = "warn" 
```
3. add an unused `pub fn hello() {}` to `src/lib.rs`, with a test that doesn’t use it
4. run cargo check --all-targets



### Possible Solution(s)

_No response_

### Notes

what i have done:
rustc side, rust-lang/rust#164526: when `--test` is used, rustc consults the crate types given on the command line. with `--test` and no `--crate-type`, it can’t tell a library test harness from a binary one, so it suppresses the lint. this removes the false positive but loses coverage for binary-like test targets.

cargo side, #17608: pass `--crate-type bin` alongside `--test` for test harnesses whose target is a binary (unit tests in `src/main.rs`, and integration tests), so rustc can restore that coverage. `lib` test harnesses are left as they are. `--test` still takes priority over `--crate-type`, so rustc doesn’t reject or ignore the flag.

open question for the cargo team: is passing `--crate-type bin` alongside `--test` an acceptable way to tell rustc that a test target is binary-like, or would you prefer a different signal? [#164526](https://github.com/rust-lang/rust/pull/164526) depends on the answer, and i'm happy to rework #17608.

```
rustc used for the repro:


rustc 1.101.0-nightly (a30aa9064 2026-10-08)
binary: rustc
commit-hash: a30aa9064df6a504b6a323c6884a2f4cfbfff666
commit-date: 2026-10-08
host: x86_64-pc-windows-msvc
release: 1.101.0-nightly
LLVM version: 23.1.3
```

### Version

```text
cargo 1.101.0-nightly (29c5daa1a 2026-10-07)
release: 1.101.0-nightly
commit-hash: 29c5daa1afc262323364e039bb70c83372cc702c
commit-date: 2026-10-07
host: x86_64-pc-windows-msvc
libgit2: 1.9.6 (sys:0.21.0 vendored)
libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:Schannel)
os: Windows 10.0.26200 (Windows 11 Core) [64-bit]
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/check.rs b/tests/testsuite/check.rs
index b4ae6372d..37cd9a5ff 100644
--- a/tests/testsuite/check.rs
+++ b/tests/testsuite/check.rs
@@ -1896,3 +1896,150 @@ fn check_build_should_not_uplift_proc_macro_dylib_deps() {
 
 "#]]);
 }
+
+#[cargo_test]
+fn dead_code_pub_in_binary_library_tests() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                [package]
+                name = "lint_test"
+                version = "0.1.0"
+                edition = "2021"
+
+                [lints.rust]
+                dead_code_pub_in_binary = "warn"
+            "#,
+        )
+        .file(
+            "src/lib.rs",
+            "pub fn unused_library_api() {}
+",
+        )
+        .build();
+
+    p.cargo("check --all-targets")
+        .with_stderr_data(str![[r#"
+[CHECKING] lint_test v0.1.0 ([ROOT]/foo)
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn dead_code_pub_in_binary_library_without_harness() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                [package]
+                name = "lint_test_no_harness"
+                version = "0.1.0"
+                edition = "2021"
+
+                [lib]
+                harness = false
+
+                [lints.rust]
+                dead_code_pub_in_binary = "warn"
+            "#,
+        )
+        .file(
+            "src/lib.rs",
+            "pub fn unused_library_api() {}
+#[cfg(test)]
+fn main() {}
+",
+        )
+        .build();
+
+    p.cargo("check --all-targets")
+        .with_stderr_data(str![[r#"
+[CHECKING] lint_test_no_harness v0.1.0 ([ROOT]/foo)
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn dead_code_pub_in_binary_rustflags() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                [package]
+                name = "lint_rustflags"
+                version = "0.1.0"
+                edition = "2021"
+
+                [lints.rust]
+                dead_code_pub_in_binary = "warn"
+            "#,
+        )
+        .file(
+            "src/lib.rs",
+            "pub fn unused_library_api() {}
+",
+        )
+        .build();
+
+    // Library test units should not warn even when RUSTFLAGS enables the lint.
+    p.cargo("check --all-targets")
+        .env("RUSTFLAGS", "-Wdead_code_pub_in_binary")
+        .with_stderr_data(str![[r#"
+[CHECKING] lint_rustflags v0.1.0 ([ROOT]/foo)
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn dead_code_pub_in_binary_custom_test_harness() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                [package]
+                name = "lint_custom_harness"
+                version = "0.1.0"
+                edition = "2021"
+
+                [[test]]
+                name = "custom"
+                harness = false
+
+                [lints.rust]
+                dead_code_pub_in_binary = "warn"
+            "#,
+        )
+        .file(
+            "src/lib.rs",
+            "pub fn unused_library_api() {}
+",
+        )
+        .file(
+            "tests/custom.rs",
+            "pub fn unused_custom_test_api() {}
+fn main() {}
+",
+        )
+        .build();
+
+    // A custom integration-test harness is still an executable target.
+    // Its unused public items should continue to trigger the lint.
+    p.cargo("check --all-targets")
+        .with_stderr_data(str![[r#"
+[CHECKING] lint_custom_harness v0.1.0 ([ROOT]/foo)
+[WARNING] function `unused_custom_test_api` is never used
+...
+
+[WARNING] `lint_custom_harness` (test "custom") generated 1 warning
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+}
diff --git a/tests/testsuite/profile_targets.rs b/tests/testsuite/profile_targets.rs
index 665275bde..530cf2e72 100644
--- a/tests/testsuite/profile_targets.rs
+++ b/tests/testsuite/profile_targets.rs
@@ -277,7 +277,7 @@ fn profile_selection_build_all_targets_release() {
 [RUNNING] `[..][ROOT]/foo/target/release/build/foo/[HASH]/out/build_script_build`
 [foo 0.0.1] foo custom build PROFILE=release DEBUG=false OPT_LEVEL=3
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--crate-type lib --emit=[..]link[..] -C opt-level=3 -C panic=abort[..]-C codegen-units=2 [..]`
-[RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 --test [..]`
+[RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 --test [..]-Adead_code_pub_in_binary [..]`
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--crate-type lib --emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 [..]`
 [RUNNING] `[..] rustc --crate-name test1 --edition=2015 tests/test1.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 --test [..]`
 [RUNNING] `[..] rustc --crate-name bench1 --edition=2015 benches/bench1.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 --test [..]`
@@ -414,7 +414,7 @@ fn profile_selection_test_release() {
 [foo 0.0.1] foo custom build PROFILE=release DEBUG=false OPT_LEVEL=3
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--crate-type lib --emit=[..]link[..] -C opt-level=3 -C panic=abort[..]-C codegen-units=2 [..]`
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--crate-type lib --emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 [..]`
-[RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 --test [..]`
+[RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 --test [..]-Adead_code_pub_in_binary [..]`
 [RUNNING] `[..] rustc --crate-name test1 --edition=2015 tests/test1.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 --test [..]`
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/main.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 --test [..]`
 [RUNNING] `[..] rustc --crate-name ex1 --edition=2015 examples/ex1.rs [..]--crate-type bin --emit=[..]link[..] -C opt-level=3[..]-C codegen-units=2 [..]`
@@ -486,7 +486,7 @@ fn profile_selection_bench() {
 [foo 0.0.1] foo custom build PROFILE=release DEBUG=false OPT_LEVEL=3
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--crate-type lib --emit=[..]link[..] -C opt-level=3 -C panic=abort[..]-C codegen-units=4 [..]`
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--crate-type lib --emit=[..]link[..] -C opt-level=3[..]-C codegen-units=4 [..]`
-[RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=4 --test [..]`
+[RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=4 --test [..]-Adead_code_pub_in_binary [..]`
 [RUNNING] `[..] rustc --crate-name bench1 --edition=2015 benches/bench1.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=4 --test [..]`
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/main.rs [..]--emit=[..]link[..] -C opt-level=3[..]-C codegen-units=4 --test [..]`
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/main.rs [..]--crate-type bin --emit=[..]link[..] -C opt-level=3 -C panic=abort[..]-C codegen-units=4 [..]`
@@ -608,7 +608,7 @@ fn profile_selection_check_all_targets_release() {
 [foo 0.0.1] foo custom build PROFILE=release DEBUG=false OPT_LEVEL=3
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--crate-type lib --emit=[..]metadata -C opt-level=3 -C panic=abort[..]-C codegen-units=2 [..]
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--crate-type lib --emit=[..]metadata -C opt-level=3[..]-C codegen-units=2 [..]
-[RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--emit=[..]metadata -C opt-level=3[..]-C codegen-units=2 --test [..]
+[RUNNING] `[..] rustc --crate-name foo --edition=2015 src/lib.rs [..]--emit=[..]metadata -C opt-level=3[..]-C codegen-units=2 --test [..]-Adead_code_pub_in_binary [..]
 [RUNNING] `[..] rustc --crate-name test1 --edition=2015 tests/test1.rs [..]--emit=[..]metadata -C opt-level=3[..]-C codegen-units=2 --test [..]
 [RUNNING] `[..] rustc --crate-name foo --edition=2015 src/main.rs [..]--emit=[..]metadata -C opt-level=3[..]-C codegen-units=2 --test [..]
 [RUNNING] `[..] rustc --crate-name bench1 --edition=2015 benches/bench1.rs [..]--emit=[..]metadata -C opt-level=3[..]-C codegen-units=2 --test [..]
```
