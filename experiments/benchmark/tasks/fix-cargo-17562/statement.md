# Rustup proxy slowdown with Rust-Analyzer

### Problem

When Rust-Analyzer runs cargo, then it goes through the rustup proxy. Then, the rustup proxy checks which rust toolchain needs to be used. It then calls the correct version of cargo or rustc.

However, this rustup proxy comes with a quite a bit of overhead. Luckily cargo implements a fast path to skip the proxy for subsequent calls.

https://github.com/rust-lang/cargo/blob/cc74001909309fff5322b4d91c29c31ef6139df7/src/context/mod.rs#L1831-L1871

However, Rust-Analyzer does something that breaks this fast path. It sets the `RUSTUP_TOOLCHAIN` to an **absolute path**. Thus causing a profile that looks like this

<img width="1485" height="911" alt="Image" src="https://github.com/user-attachments/assets/ca1d7074-a603-4bba-982d-c255c83656e9" />

### Steps

*Quick steps*
1. Set your `RUSTUP_TOOLCHAIN` environment variable to the **absolute path** of one of your Rust toolchains. For example, mine is set to `%RUSTUP_HOME%\toolchains\nightly-x86_64-pc-windows-msvc`
2. Grab a profiler that can trace process creations
3. Open a random Rust project, edit a file, run `cargo check`
5. Inspect the profile. There should be calls to the `rustup` proxy under the cargo process.

*Original steps that I did*
1. Start up a profiler, such as [buildprof](https://github.com/lalitMaganti/buildprof) or [What The Fork](https://danielchasehooper.com/wtf/)
2. Start Rust Analyzer (e.g. tell buildprof to start vscode and then open a rust project)
3. Edit a file
4. Rust Analyzer triggers `cargo check`
5. Inspect the profile. There should be a ton of nested calls to `rustup` under the cargo process.

### Possible Solution(s)

Add support for toolchain paths. There is a comment right there that simply says that toolchain paths are currently not supported.
https://github.com/rust-lang/cargo/blob/cc74001909309fff5322b4d91c29c31ef6139df7/src/context/mod.rs#L1845

### Notes

See PR https://github.com/rust-lang/cargo/pull/11917 for info about the fast path. Apparently setting the `RUSTUP_TOOLCHAIN` environment variable to an absolute path was never brought up.

### Version

```text
~> cargo version --verbose
cargo 1.100.0-nightly (495c385d0 2026-09-16)
release: 1.100.0-nightly
commit-hash: 495c385d0875c4ba51eb72ea0448a2d4c018b8d4
commit-date: 2026-09-16
host: x86_64-pc-windows-msvc
libgit2: 1.9.6 (sys:0.21.0 vendored)
libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:Schannel)
os: Windows 10.0.26200 (Windows 11 Core) [64-bit]
```

<!-- TRIAGEBOT_START -->

<!-- TRIAGEBOT_ASSIGN_START -->

<!-- TRIAGEBOT_ASSIGN_END -->
<!-- TRIAGEBOT_END -->

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/rustup.rs b/tests/testsuite/rustup.rs
index e77a638f2..03dc53c69 100644
--- a/tests/testsuite/rustup.rs
+++ b/tests/testsuite/rustup.rs
@@ -256,6 +256,98 @@ real rustc running
         .run();
 }
 
+#[cargo_test]
+fn absolute_toolchain_path_bypasses_proxy() {
+    let RustupEnvironment {
+        cargo_bin,
+        rustup_home,
+        cargo_toolchain_exe: _,
+    } = RustupEnvironmentBuilder::new().build();
+
+    // Put the toolchain outside RUSTUP_HOME
+    // so it won't be found through named toolchain lookup
+    let toolchain_path = root().join("custom-toolchain");
+    let toolchain_bin = toolchain_path.join("bin");
+    toolchain_bin.mkdir_p();
+    real_rustc_wrapper(&toolchain_bin, "custom toolchain rustc running");
+
+    let p = project().file("src/lib.rs", "").build();
+    let path = prepend_path(&cargo_bin);
+    p.cargo("check")
+        .env("RUSTUP_TOOLCHAIN", &toolchain_path)
+        .env("RUSTUP_HOME", &rustup_home)
+        .env("PATH", &path)
+        .with_stderr_data(str![[r#"
+[CHECKING] foo v0.0.1 ([ROOT]/foo)
+custom toolchain rustc running
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn relative_toolchain_path_uses_proxy() {
+    let RustupEnvironment {
+        cargo_bin,
+        rustup_home,
+        cargo_toolchain_exe: _,
+    } = RustupEnvironmentBuilder::new().build();
+
+    let p = project().file("src/lib.rs", "").build();
+
+    // Create a decoy relative toolchain in cwd to verify Cargo does not
+    // resolve relative toolchain paths against the current directory.
+    let decoy_bin = p.root().join("relative").join("toolchain").join("bin");
+    decoy_bin.mkdir_p();
+    make_exe(
+        &decoy_bin,
+        "rustc",
+        r#"panic!("relative toolchain should not be executed");"#,
+        &[],
+    );
+
+    let path = prepend_path(&cargo_bin);
+    p.cargo("check")
+        .env("RUSTUP_TOOLCHAIN", "relative/toolchain")
+        .env("RUSTUP_HOME", &rustup_home)
+        .env("PATH", &path)
+        .with_stderr_data(str![[r#"
+[CHECKING] foo v0.0.1 ([ROOT]/foo)
+`[..]rustc[EXE]` proxy running
+real rustc running
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn missing_absolute_toolchain_uses_proxy() {
+    let RustupEnvironment {
+        cargo_bin,
+        rustup_home,
+        cargo_toolchain_exe: _,
+    } = RustupEnvironmentBuilder::new().build();
+
+    let missing_toolchain = root().join("non-existent-toolchain");
+
+    let p = project().file("src/lib.rs", "").build();
+    let path = prepend_path(&cargo_bin);
+    p.cargo("check")
+        .env("RUSTUP_TOOLCHAIN", &missing_toolchain)
+        .env("RUSTUP_HOME", &rustup_home)
+        .env("PATH", &path)
+        .with_stderr_data(str![[r#"
+[CHECKING] foo v0.0.1 ([ROOT]/foo)
+`[..]rustc[EXE]` proxy running
+real rustc running
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+}
+
 // This doesn't work on Windows because Cargo forces the PATH to contain the
 // sysroot_libdir, which is actually `bin`, preventing the test from
 // overriding the bin directory.
```
