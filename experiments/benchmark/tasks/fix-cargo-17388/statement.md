# "cargo install" apparently ignores "Cargo.lock" as opposed to "cargo build"

*[View all comments](https://triagebot.infra.rust-lang.org/gh-comments/rust-lang/cargo/issues/7169)*

I've encountered a strange issue today.

Background: The `percent-encoding` crate recently made a new major release. Knowing that stuff could break I held off on updating the crate because I haven't yet had time to check what changed.

**Problem**
When I compile my binary crate using `cargo build` (with and without `--release`) everything builds fine. However, if I compile my binary using `cargo install --path . -f`, compilation fails with an error related to `percent-encoding` (the breaking change warranting the major version bump I assume..). In the output I see that it compiled `percent-encoding v2.0.0` instead of `percent-encoding v1.0.1` as specified in `Cargo.lock`. (Note: The `Cargo.toml` doesn't specify a specific version.)

The crate is the following, if you want to try at home:
https://github.com/df5602/bingers

**Steps**
1. `$ cargo clean`
2. `$ cargo build`
```
...
Compiling percent-encoding v1.0.1
...
Finished dev [unoptimized + debuginfo] target(s) in 48.32s
```
3. `$ cargo build --release`
```
...
Compiling percent-encoding v1.0.1
...
Finished release [optimized] target(s) in 1m 25s
```
4. `$ cargo install --path . -f`
```
  Installing bingers v0.1.0 (/path/to/bingers)
    Updating crates.io index
   Compiling percent-encoding v2.0.0
   Compiling bingers v0.1.0 (/path/to/bingers)
error[E0432]: unresolved import `percent_encoding::QUERY_ENCODE_SET`
  --> src/tvmaze_api.rs:10:45
   |
10 | use percent_encoding::{utf8_percent_encode, QUERY_ENCODE_SET};
   |                                             ^^^^^^^^^^^^^^^^ no `QUERY_ENCODE_SET` in the root

error: aborting due to previous error
```

I can work around it by specifying an explicit version in `Cargo.toml`, but the observed behaviour was surprising to me...

**Notes**

Output of `cargo version`:

`cargo 1.36.0 (c4fcfb725 2019-05-15)`

OS: Mac

<!-- TRIAGEBOT_START -->

<!-- TRIAGEBOT_ASSIGN_START -->

<!-- TRIAGEBOT_ASSIGN_END -->
<!-- TRIAGEBOT_END -->

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/directory.rs b/tests/testsuite/directory.rs
index b9daba0ef..cfbd0c889 100644
--- a/tests/testsuite/directory.rs
+++ b/tests/testsuite/directory.rs
@@ -148,7 +148,6 @@ fn simple_install() {
     cargo_process("install bar")
         .with_stderr_data(str![[r#"
 [INSTALLING] bar v0.1.0
-[LOCKING] 1 package to highest compatible version
 [COMPILING] foo v0.0.1
 [COMPILING] bar v0.1.0
 [FINISHED] `release` profile [optimized] target(s) in [ELAPSED]s
@@ -241,7 +240,6 @@ fn install_without_feature_dep() {
     cargo_process("install bar")
         .with_stderr_data(str![[r#"
 [INSTALLING] bar v0.1.0
-[LOCKING] 1 package to highest compatible version
 [COMPILING] foo v0.0.1
 [COMPILING] bar v0.1.0
 [FINISHED] `release` profile [optimized] target(s) in [ELAPSED]s
diff --git a/tests/testsuite/https.rs b/tests/testsuite/https.rs
index d69c98041..42c699961 100644
--- a/tests/testsuite/https.rs
+++ b/tests/testsuite/https.rs
@@ -173,7 +173,6 @@ fn github_works_cargo_install() {
 [INSTALLING] bitflags-smoke-test [..]
 [WARNING] Cargo.toml: unused manifest key: dependencies.bitflags.all-features
 [WARNING] `bitflags-smoke-test` (manifest) generated 1 warning
-[LOCKING] 1 package to highest compatible version
 ...
 [INSTALLED] package [..]
 ...
diff --git a/tests/testsuite/install.rs b/tests/testsuite/install.rs
index c693b1f6d..fb3b62632 100644
--- a/tests/testsuite/install.rs
+++ b/tests/testsuite/install.rs
@@ -1954,7 +1954,7 @@ fn custom_target_dir_for_git_source() {
 
 #[cargo_test]
 fn install_respects_lock_file() {
-    // `cargo install` now requires --locked to use a Cargo.lock.
+    // Verify `cargo install` uses the packaged Cargo.lock by default.
     Package::new("bar", "0.1.0").publish();
     Package::new("bar", "0.1.1")
         .file("src/lib.rs", "not rust")
@@ -1987,18 +1987,15 @@ dependencies = [
     cargo_process("install foo")
         .with_stderr_data(str![[r#"
 ...
-[..]not rust[..]
+[COMPILING] bar v0.1.0
 ...
 "#]])
-        .with_status(101)
         .run();
-    cargo_process("install --locked foo").run();
 }
 
 #[cargo_test]
 fn install_path_respects_lock_file() {
-    // --path version of install_path_respects_lock_file, --locked is required
-    // to use Cargo.lock.
+    // Verify `cargo install --path` uses Cargo.lock by default.
     Package::new("bar", "0.1.0").publish();
     Package::new("bar", "0.1.1")
         .file("src/lib.rs", "not rust")
@@ -2037,12 +2034,98 @@ dependencies = [
     p.cargo("install --path .")
         .with_stderr_data(str![[r#"
 ...
-[..]not rust[..]
+[COMPILING] bar v0.1.0
+...
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn locked_install_honors_lock_file() {
+    // Verify `--locked` uses the packaged lock file.
+    Package::new("bar", "0.1.0").publish();
+    Package::new("bar", "0.1.1")
+        .file("src/lib.rs", "not rust")
+        .publish();
+    Package::new("foo", "0.1.0")
+        .dep("bar", "0.1")
+        .file("src/lib.rs", "")
+        .file(
+            "src/main.rs",
+            "extern crate foo; extern crate bar; fn main() {}",
+        )
+        .file(
+            "Cargo.lock",
+            r#"
+[[package]]
+name = "bar"
+version = "0.1.0"
+source = "registry+https://github.com/rust-lang/crates.io-index"
+
+[[package]]
+name = "foo"
+version = "0.1.0"
+dependencies = [
+ "bar 0.1.0 (registry+https://github.com/rust-lang/crates.io-index)",
+]
+"#,
+        )
+        .publish();
+
+    cargo_process("install --locked foo")
+        .with_stderr_data(str![[r#"
+...
+[COMPILING] bar v0.1.0
+...
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn locked_install_path_honors_lock_file() {
+    // Verify `--locked` uses Cargo.lock when installing from a path.
+    Package::new("bar", "0.1.0").publish();
+    Package::new("bar", "0.1.1")
+        .file("src/lib.rs", "not rust")
+        .publish();
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+             [package]
+             name = "foo"
+             version = "0.1.0"
+
+             [dependencies]
+             bar = "0.1"
+             "#,
+        )
+        .file("src/main.rs", "extern crate bar; fn main() {}")
+        .file(
+            "Cargo.lock",
+            r#"
+ [[package]]
+ name = "bar"
+ version = "0.1.0"
+ source = "registry+https://github.com/rust-lang/crates.io-index"
+
+ [[package]]
+ name = "foo"
+ version = "0.1.0"
+ dependencies = [
+  "bar 0.1.0 (registry+https://github.com/rust-lang/crates.io-index)",
+ ]
+ "#,
+        )
+        .build();
+
+    p.cargo("install --path . --locked")
+        .with_stderr_data(str![[r#"
+...
+[COMPILING] bar v0.1.0
 ...
 "#]])
-        .with_status(101)
         .run();
-    p.cargo("install --path . --locked").run();
 }
 
 #[cargo_test]
@@ -2469,6 +2552,26 @@ workspace: [ROOT]/foo/Cargo.toml
     assert_has_installed_exe(paths::cargo_home(), "foo");
 }
 
+#[cargo_test]
+fn install_without_published_lockfile() {
+    Package::new("foo", "0.1.0")
+        .file("src/main.rs", "//! Some docs\nfn main() {}")
+        .publish();
+
+    cargo_process("install foo").with_stderr_data(str![[r#"
+[UPDATING] `dummy-registry` index
+[DOWNLOADING] crates ...
+[DOWNLOADED] foo v0.1.0 (registry `dummy-registry`)
+[INSTALLING] foo v0.1.0
+[COMPILING] foo v0.1.0
+[FINISHED] `release` profile [optimized] target(s) in [ELAPSED]s
+[INSTALLING] [ROOT]/home/.cargo/bin/foo[EXE]
+[INSTALLED] package `foo v0.1.0` (executable `foo[EXE]`)
+[WARNING] be sure to add `[ROOT]/home/.cargo/bin` to your PATH to be able to run the installed binaries
+
+"#]]).run();
+}
+
 #[cargo_test]
 fn locked_install_without_published_lockfile() {
     Package::new("foo", "0.1.0")
@@ -2749,8 +2852,6 @@ fn self_referential() {
 [DOWNLOADING] crates ...
 [DOWNLOADED] foo v0.0.2 (registry `dummy-registry`)
 [INSTALLING] foo v0.0.2
-[LOCKING] 1 package to highest compatible version
-[ADDING] foo v0.0.1 (available: v0.0.2)
 [DOWNLOADING] crates ...
 [DOWNLOADED] foo v0.0.1 (registry `dummy-registry`)
 [COMPILING] foo v0.0.1
@@ -2797,7 +2898,6 @@ fn ambiguous_registry_vs_local_package() {
         .with_stderr_data(str![[r#"
 [INSTALLING] foo v0.1.0 ([ROOT]/foo)
 [UPDATING] `dummy-registry` index
-[LOCKING] 1 package to highest compatible version
 [DOWNLOADING] crates ...
 [DOWNLOADED] foo v0.0.1 (registry `dummy-registry`)
 [COMPILING] foo v0.0.1
@@ -3071,7 +3171,6 @@ fn dry_run_incompatible_package_dependency() {
 [INSTALLING] foo v0.1.0 ([ROOT]/foo)
 [WARNING] Cargo.toml: `package.edition` is unspecified, defaulting to `2015` while the latest is `2024`
 [WARNING] `foo` (manifest) generated 1 warning
-[LOCKING] 1 package to highest compatible version
 [ERROR] failed to compile `foo v0.1.0 ([ROOT]/foo)`, intermediate artifacts can be found at `[ROOT]/foo/target`.
 To reuse those artifacts with a future compilation, set the environment variable `CARGO_BUILD_BUILD_DIR` to that path.
 
diff --git a/tests/testsuite/min_publish_age.rs b/tests/testsuite/min_publish_age.rs
index 249c62fda..3e76adc10 100644
--- a/tests/testsuite/min_publish_age.rs
+++ b/tests/testsuite/min_publish_age.rs
@@ -638,7 +638,6 @@ fn cargo_install_allows_too_new_deps() {
 [DOWNLOADING] crates ...
 [DOWNLOADED] foo v1.0.0 (registry `dummy-registry`)
 [INSTALLING] foo v1.0.0
-[LOCKING] 1 package to highest compatible version
 [DOWNLOADING] crates ...
 [DOWNLOADED] bar v1.1.0 (registry `dummy-registry`)
 [COMPILING] bar v1.1.0
@@ -685,8 +684,6 @@ fn cargo_install_path_allows_too_new_deps() {
         .with_stderr_data(str![[r#"
 [INSTALLING] foo v0.0.0 ([ROOT]/foo)
 [UPDATING] `dummy-registry` index
-[LOCKING] 1 package to highest compatible version as of 7 days ago
-[ADDING] bar v1.0.0 (available: v1.1.0, published 2 days ago)
 [DOWNLOADING] crates ...
 [DOWNLOADED] bar v1.0.0 (registry `dummy-registry`)
 [COMPILING] bar v1.0.0
diff --git a/tests/testsuite/publish_lockfile.rs b/tests/testsuite/publish_lockfile.rs
index a2060e943..99b761556 100644
--- a/tests/testsuite/publish_lockfile.rs
+++ b/tests/testsuite/publish_lockfile.rs
@@ -390,8 +390,6 @@ dependencies = [
 [DOWNLOADED] foo v0.1.0 (registry `dummy-registry`)
 [INSTALLING] foo v0.1.0
 [WARNING] package `bar v0.1.0` in Cargo.lock is yanked in registry `crates-io`
-  |
-  = [HELP] consider running without --locked
 [DOWNLOADING] crates ...
 [DOWNLOADED] bar v0.1.0 (registry `dummy-registry`)
 [COMPILING] bar v0.1.0
@@ -404,15 +402,13 @@ dependencies = [
 "#]])
         .run();
 
-    // Try again without --locked, make sure it uses 0.1.1 and does not warn.
+    // Try again without `--locked` to make sure it still uses the locked version.
     cargo_process("install --force foo")
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
 [INSTALLING] foo v0.1.0
-[LOCKING] 1 package to highest compatible version
-[DOWNLOADING] crates ...
-[DOWNLOADED] bar v0.1.1 (registry `dummy-registry`)
-[COMPILING] bar v0.1.1
+[WARNING] package `bar v0.1.0` in Cargo.lock is yanked in registry `crates-io`
+[COMPILING] bar v0.1.0
 [COMPILING] foo v0.1.0
 [FINISHED] `release` profile [optimized] target(s) in [ELAPSED]s
 [REPLACING] [ROOT]/home/.cargo/bin/foo[EXE]
@@ -457,8 +453,6 @@ dependencies = [
         .with_stderr_data(str![[r#"
 ...
 [WARNING] package `bar v0.1.0` in Cargo.lock is yanked in registry `crates-io`
-  |
-  = [HELP] consider running without --locked
 ...
 
 "#]])
diff --git a/tests/testsuite/required_features.rs b/tests/testsuite/required_features.rs
index a5c988005..cb5c4fffb 100644
--- a/tests/testsuite/required_features.rs
+++ b/tests/testsuite/required_features.rs
@@ -1254,7 +1254,7 @@ test result: ok. 0 passed; 0 failed; 0 ignored; 1 measured; 0 filtered out; fini
     p.cargo("install --path .")
         .with_stderr_data(str![[r#"
 [INSTALLING] foo v0.0.1 ([ROOT]/foo)
-[LOCKING] 1 package to highest compatible version
+[WARNING] invalid feature `bar/a` in required-features of target `foo`: dependency `bar` does not exist
 [FINISHED] `release` profile [optimized] target(s) in [ELAPSED]s
 [WARNING] none of the package's binaries are available for install using the selected features
   bin "foo" requires the features: `bar/a`
diff --git a/tests/testsuite/rust_version.rs b/tests/testsuite/rust_version.rs
index 41e250cf4..1ce24811f 100644
--- a/tests/testsuite/rust_version.rs
+++ b/tests/testsuite/rust_version.rs
@@ -916,7 +916,6 @@ fn cargo_install_ignores_msrv_config() {
 [DOWNLOADING] crates ...
 [DOWNLOADED] foo v0.0.1 (registry `dummy-registry`)
 [INSTALLING] foo v0.0.1
-[LOCKING] 1 package to highest compatible version
 [DOWNLOADING] crates ...
 [DOWNLOADED] dep v1.1.0 (registry `dummy-registry`)
 [COMPILING] dep v1.1.0
@@ -953,7 +952,6 @@ fn cargo_install_ignores_resolver_v3_msrv_change() {
 [DOWNLOADING] crates ...
 [DOWNLOADED] foo v0.0.1 (registry `dummy-registry`)
 [INSTALLING] foo v0.0.1
-[LOCKING] 1 package to highest compatible version
 [DOWNLOADING] crates ...
 [DOWNLOADED] dep v1.1.0 (registry `dummy-registry`)
 [COMPILING] dep v1.1.0
@@ -1001,8 +999,6 @@ fn cargo_install_path_honors_msrv_config() {
         .with_stderr_data(str![[r#"
 [INSTALLING] foo v0.0.0 ([ROOT]/foo)
 [UPDATING] `dummy-registry` index
-[LOCKING] 1 package to highest Rust 1.60 compatible version
-[ADDING] dep v1.0.0 (available: v1.1.0, requires Rust 1.70)
 [DOWNLOADING] crates ...
 [DOWNLOADED] dep v1.0.0 (registry `dummy-registry`)
 [COMPILING] dep v1.0.0
```
