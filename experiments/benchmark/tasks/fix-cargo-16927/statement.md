# Improve error message when wrong package found in a path dependency

When specifying a path dependency, but the path has a different package there, the error message can be a little confusing.

For example:

```toml
[package]
name = "foo"
version = "0.1.0"

[dependencies]
definitely_not_bar = { path = "crates/bar" }
```

and `crates/bar` contains a `bar` package.

This will result in the error message:

```
error: no matching package named `definitely_not_bar` found
location searched: /Users/eric/Temp/foo/crates/bar
required by package `foo v0.1.0 (/Users/eric/Temp/foo)`
```

There are a few issues with this message:

* Doesn't explain that there was a different package found at that location.
* "location searched" implies it was doing a recursive search like it does with a git dependency, but it doesn't do that.
* It would be nice if hitting this situation if cargo could recursive search and tell you what the correct path would be. This recursive search should probably be bounded so it doesn't try too hard to find it.
    * It would be nice if this recursive search also worked for the case where a path dependency points to a directory without a `Cargo.toml`. Currently that error message looks like:
      ```
      error: failed to get `bar` as a dependency of package `foo v0.1.0 (/Users/eric/Temp/foo)`
      
      Caused by:
        failed to load source for dependency `bar`
      
      Caused by:
        Unable to update /Users/eric/Temp/foo/crates
      
      Caused by:
        failed to read `/Users/eric/Temp/foo/crates/Cargo.toml`
      
      Caused by:
        No such file or directory (os error 2)
      ```
      which isn't bad, but it would be nice if it was better and told you where it is found.

This issue came up in https://github.com/rust-lang/cargo/issues/13360, where a user converted a `git` dependency to a `path` dependency, and didn't know cargo wouldn't do a recursive search. The git path happened to have a `Cargo.toml` at the root.

### Proposed Solution

if `bar/Cargo.toml` exists:
```
error: no matching package named `definitely_not_bar` found at `bar/`
note: required by package `foo v0.1.0 (/Users/eric/Temp/foo)`

help: package `bar` exists at `bar/`
```

else if `definitely_not_bar` is in a subdirectory
```
error: no matching package named `definitely_not_bar` found at `bar/`
note: required by package `foo v0.1.0 (/Users/eric/Temp/foo)`

help: package `definitely_not_bar` exists at `bar/definitely_not_bar/`
```

else
```
error: no matching package named `definitely_not_bar` found at `bar/`
note: required by package `foo v0.1.0 (/Users/eric/Temp/foo)`

help: package `alice` exists at `bar/alice/`
help: package `bob` exists at `bar/bob/`
```

### Meta

```
cargo 1.87.0-nightly (2622e844b 2025-02-28)
release: 1.87.0-nightly
commit-hash: 2622e844bc1e2e6123e54e94e4706f7b6195ce3d
commit-date: 2025-02-28
host: aarch64-apple-darwin
libgit2: 1.9.0 (sys:0.20.0 vendored)
libcurl: 8.7.1 (sys:0.4.79+curl-8.12.0 system ssl:(SecureTransport) LibreSSL/3.3.6)
ssl: OpenSSL 3.4.1 11 Feb 2025
os: Mac OS 14.6.1 [64-bit]
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/build.rs b/tests/testsuite/build.rs
index 8db802dbf..06eae2952 100644
--- a/tests/testsuite/build.rs
+++ b/tests/testsuite/build.rs
@@ -1308,6 +1308,7 @@ fn cargo_compile_with_dep_name_mismatch() {
 [ERROR] no matching package named `notquitebar` found
 location searched: [ROOT]/foo/bar
 required by package `foo v0.0.1 ([ROOT]/foo)`
+[HELP] package `bar` exists at `[ROOT]/foo/bar`
 
 "#]])
         .run();
diff --git a/tests/testsuite/cargo_add/invalid_path/stderr.term.svg b/tests/testsuite/cargo_add/invalid_path/stderr.term.svg
index 203ba67dc..f82f0733b 100644
--- a/tests/testsuite/cargo_add/invalid_path/stderr.term.svg
+++ b/tests/testsuite/cargo_add/invalid_path/stderr.term.svg
@@ -1,4 +1,4 @@
-<svg width="1188px" height="218px" xmlns="http://www.w3.org/2000/svg">
+<svg width="2238px" height="56px" xmlns="http://www.w3.org/2000/svg">
   <style>
     .fg { fill: #AAAAAA }
     .bg { fill: #000000 }
@@ -18,27 +18,9 @@
   <rect width="100%" height="100%" y="0" rx="4.5" class="bg" />
 
   <text xml:space="preserve" class="container fg">
-    <tspan x="10px" y="28px"><tspan class="fg-bright-red bold">error</tspan><tspan>: failed to load source for dependency `cargo-list-test-fixture`</tspan>
+    <tspan x="10px" y="28px"><tspan class="fg-bright-red bold">error</tspan><tspan>: the crate `cargo-list-test-fixture@[ROOT]/case/tests/fixtures/local` could not be found at `[ROOT]/case/tests/fixtures/local`</tspan>
 </tspan>
     <tspan x="10px" y="46px">
-</tspan>
-    <tspan x="10px" y="64px"><tspan>Caused by:</tspan>
-</tspan>
-    <tspan x="10px" y="82px"><tspan>  unable to update [ROOT]/case/tests/fixtures/local</tspan>
-</tspan>
-    <tspan x="10px" y="100px">
-</tspan>
-    <tspan x="10px" y="118px"><tspan>Caused by:</tspan>
-</tspan>
-    <tspan x="10px" y="136px"><tspan>  failed to read `[ROOT]/case/tests/fixtures/local/Cargo.toml`</tspan>
-</tspan>
-    <tspan x="10px" y="154px">
-</tspan>
-    <tspan x="10px" y="172px"><tspan>Caused by:</tspan>
-</tspan>
-    <tspan x="10px" y="190px"><tspan>  [..]</tspan>
-</tspan>
-    <tspan x="10px" y="208px">
 </tspan>
   </text>
 
diff --git a/tests/testsuite/install.rs b/tests/testsuite/install.rs
index 9e0e20262..2fd2f5188 100644
--- a/tests/testsuite/install.rs
+++ b/tests/testsuite/install.rs
@@ -1447,9 +1447,6 @@ fn uninstall_cwd_no_project() {
         .with_stderr_data(str![[r#"
 [ERROR] failed to read `[ROOT]/Cargo.toml`
 
-Caused by:
-  [NOT_FOUND]
-
 "#]])
         .run();
 }
diff --git a/tests/testsuite/path.rs b/tests/testsuite/path.rs
index 0305ea58e..5dbd8c2e3 100644
--- a/tests/testsuite/path.rs
+++ b/tests/testsuite/path.rs
@@ -571,19 +571,9 @@ fn error_message_for_missing_manifest() {
     p.cargo("check")
         .with_status(101)
         .with_stderr_data(str![[r#"
-[ERROR] failed to get `bar` as a dependency of package `foo v0.5.0 ([ROOT]/foo)`
-
-Caused by:
-  failed to load source for dependency `bar`
-
-Caused by:
-  unable to update [ROOT]/foo/src/bar
-
-Caused by:
-  failed to read `[ROOT]/foo/src/bar/Cargo.toml`
-
-Caused by:
-  [NOT_FOUND]
+[ERROR] no matching package named `bar` found
+location searched: [ROOT]/foo/src/bar
+required by package `foo v0.5.0 ([ROOT]/foo)`
 
 "#]])
         .run();
@@ -1140,19 +1130,9 @@ fn invalid_path_with_base() {
         .masquerade_as_nightly_cargo(&["path-bases"])
         .with_status(101)
         .with_stderr_data(str![[r#"
-[ERROR] failed to get `bar` as a dependency of package `foo v0.5.0 ([ROOT]/foo)`
-
-Caused by:
-  failed to load source for dependency `bar`
-
-Caused by:
-  unable to update [ROOT]/foo/shared_proj/"
-
-Caused by:
-  failed to read `[ROOT]/foo/shared_proj/"/Cargo.toml`
-
-Caused by:
-  [NOT_FOUND]
+[ERROR] no matching package named `bar` found
+location searched: [ROOT]/foo/shared_proj/"
+required by package `foo v0.5.0 ([ROOT]/foo)`
 
 "#]])
         .run();
@@ -1672,8 +1652,7 @@ fn invalid_path_dep_in_workspace_with_lockfile() {
 [ERROR] no matching package named `bar` found
 location searched: [ROOT]/foo/foo
 required by package `foo v0.5.0 ([ROOT]/foo/foo)`
-[HELP] packages with similar names: foo
-
+[HELP] package `foo` exists at `[ROOT]/foo/foo`
 
 "#]])
         .run();
@@ -1753,22 +1732,12 @@ fn deep_path_error() {
     p.cargo("check")
         .with_status(101)
         .with_stderr_data(str![[r#"
-[ERROR] failed to get `c` as a dependency of package `b v0.1.0 ([ROOT]/foo/b)`
+[ERROR] no matching package named `c` found
+location searched: [ROOT]/foo/c
+required by package `b v0.1.0 ([ROOT]/foo/b)`
     ... which satisfies path dependency `b` of package `a v0.1.0 ([ROOT]/foo/a)`
     ... which satisfies path dependency `a` of package `foo v0.1.0 ([ROOT]/foo)`
 
-Caused by:
-  failed to load source for dependency `c`
-
-Caused by:
-  unable to update [ROOT]/foo/c
-
-Caused by:
-  failed to read `[ROOT]/foo/c/Cargo.toml`
-
-Caused by:
-  [NOT_FOUND]
-
 "#]])
         .run();
 }
@@ -1918,3 +1887,134 @@ foo v1.0.0 ([ROOT]/foo)
 "#]])
         .run();
 }
+
+#[cargo_test]
+fn path_dep_wrong_package_name() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+            [package]
+            name = "foo"
+            version = "0.1.0"
+            edition = "2024"
+            [dependencies]
+            definitely_not_bar = { path = "bar" }
+            "#,
+        )
+        .file("src/lib.rs", "")
+        .file(
+            "bar/Cargo.toml",
+            r#"
+            [package]
+            name = "bar"
+            version = "0.1.0"
+            edition = "2024"
+            "#,
+        )
+        .file("bar/src/lib.rs", "")
+        .build();
+
+    p.cargo("check")
+        .with_status(101)
+        .with_stderr_data(
+            "\
+[ERROR] no matching package named `definitely_not_bar` found
+location searched: [ROOT]/foo/bar
+required by package `foo v0.1.0 ([ROOT]/foo)`
+[HELP] package `bar` exists at `[ROOT]/foo/bar`
+",
+        )
+        .run();
+}
+
+#[cargo_test]
+fn path_dep_package_in_subdirectory() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+            [package]
+            name = "foo"
+            version = "0.1.0"
+            edition = "2024"
+            [dependencies]
+            definitely_not_bar = { path = "bar" }
+            "#,
+        )
+        .file("src/lib.rs", "")
+        .file(
+            "bar/definitely_not_bar/Cargo.toml",
+            r#"
+            [package]
+            name = "definitely_not_bar"
+            version = "0.1.0"
+            edition = "2024"
+            "#,
+        )
+        .file("bar/definitely_not_bar/src/lib.rs", "")
+        .build();
+
+    p.cargo("check")
+        .with_status(101)
+        .with_stderr_data(
+            "\
+[ERROR] no matching package named `definitely_not_bar` found
+location searched: [ROOT]/foo/bar
+required by package `foo v0.1.0 ([ROOT]/foo)`
+[HELP] package `definitely_not_bar` exists at `[ROOT]/foo/bar/definitely_not_bar`
+",
+        )
+        .run();
+}
+
+#[cargo_test]
+fn path_dep_other_packages_nearby() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+            [package]
+            name = "foo"
+            version = "0.1.0"
+            edition = "2024"
+            [dependencies]
+            definitely_not_bar = { path = "bar" }
+            "#,
+        )
+        .file("src/lib.rs", "")
+        .file(
+            "bar/alice/Cargo.toml",
+            r#"
+            [package]
+            name = "alice"
+            version = "0.1.0"
+            edition = "2024"
+            "#,
+        )
+        .file("bar/alice/src/lib.rs", "")
+        .file(
+            "bar/bob/Cargo.toml",
+            r#"
+            [package]
+            name = "bob"
+            version = "0.1.0"
+            edition = "2024"
+            "#,
+        )
+        .file("bar/bob/src/lib.rs", "")
+        .build();
+
+    p.cargo("check")
+        .with_status(101)
+        .with_stderr_data(
+            "\
+[ERROR] no matching package named `definitely_not_bar` found
+location searched: [ROOT]/foo/bar
+required by package `foo v0.1.0 ([ROOT]/foo)`
+[HELP] package `alice` exists at `[ROOT]/foo/bar/alice`
+[HELP] package `bob` exists at `[ROOT]/foo/bar/bob`
+",
+        )
+        .run();
+}
diff --git a/tests/testsuite/workspaces.rs b/tests/testsuite/workspaces.rs
index ed67023cb..1870cf1d4 100644
--- a/tests/testsuite/workspaces.rs
+++ b/tests/testsuite/workspaces.rs
@@ -2479,19 +2479,9 @@ fn invalid_missing() {
     p.cargo("check -q")
         .with_status(101)
         .with_stderr_data(str![[r#"
-[ERROR] failed to get `x` as a dependency of package `foo v0.1.0 ([ROOT]/foo)`
-
-Caused by:
-  failed to load source for dependency `x`
-
-Caused by:
-  unable to update [ROOT]/foo/x
-
-Caused by:
-  failed to read `[ROOT]/foo/x/Cargo.toml`
-
-Caused by:
-  [NOT_FOUND]
+[ERROR] no matching package named `x` found
+location searched: [ROOT]/foo/x
+required by package `foo v0.1.0 ([ROOT]/foo)`
 
 "#]])
         .run();
```
