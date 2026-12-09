# `cargo clean --doc` only cleans top-level `target/doc`

### Problem

I would expect `cargo clean --doc` to clean all documentation for the current target (i.e. respect `--target`/`.cargo/config.toml`/the default target). Instead, it only cleans the documentation in the top-level `target`, i.e. `target/doc`. This means that documentation generated with an explicit `--target` (including `host-target`) is left uncleaned.

Our use-case for `cargo clean --doc` with a specific target (configured through `.cargo/config.toml` is that our search index is bloating hard due to small changes that are always included (this is a separate issue). However, running `cargo clean --doc` just does nothing, since a build target is set by default. Only cleaning the documentation is beneficial because it means we only need to rebuild the docs and can leave the rest of the compiled artifacts alone.

### Steps

1. `cargo init --lib test-doc && cd test-doc`
2. `cargo doc --target host-tuple` 
3. `cargo clean --doc`
4. `cargo clean --doc --target host-tuple` # this has equally little effect
5. Observe that `target/<your-host-tuple>/doc` still exists

### Possible Solution(s)

Make `cargo clean --doc` clean the `doc` folder for the current target, not just `target/doc`.

### Notes

_No response_

### Version

```text
cargo 1.97.1 (c980f4866 2026-06-30)
release: 1.97.1
commit-hash: c980f4866141969fab6254a680546a277789d6f0
commit-date: 2026-06-30
host: x86_64-unknown-linux-gnu
libgit2: 1.9.2 (sys:0.20.4 vendored)
libcurl: 8.20.0-DEV (sys:0.4.88+curl-8.20.0 vendored ssl:OpenSSL/3.6.2)
ssl: OpenSSL 3.6.2 7 Apr 2026
os: Ubuntu 24.4.0 (noble) [64-bit]
```

and seeing the same issue on latest nightly

```text
cargo 1.99.0-nightly (7c83d4cc0 2026-07-29)
release: 1.99.0-nightly
commit-hash: 7c83d4cc0953b81d823e47d640c64da9b8bd4fac
commit-date: 2026-07-29
host: x86_64-unknown-linux-gnu
libgit2: 1.9.6 (sys:0.21.0 vendored)
libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
ssl: OpenSSL 3.6.3 9 Jun 2026
os: Ubuntu 24.4.0 (noble) [64-bit]
```

so the resolution to #16974 doesn't seem to have addressed this bug

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/clean.rs b/tests/testsuite/clean.rs
index 425d09224..44537359d 100644
--- a/tests/testsuite/clean.rs
+++ b/tests/testsuite/clean.rs
@@ -354,6 +354,54 @@ fn clean_doc() {
     assert!(p.build_dir().is_dir());
 }
 
+#[cargo_test]
+fn clean_doc_target() {
+    let target = rustc_host();
+    let p = project()
+        .file("Cargo.toml", &basic_manifest("foo", "0.1.0"))
+        .file("src/lib.rs", "")
+        .build();
+    let doc_path = p.build_dir().join(target).join("doc");
+
+    p.cargo("doc --target")
+        .arg(target)
+        .arg("-Zbuild-dir-new-layout")
+        .masquerade_as_nightly_cargo(&["new build-dir layout"])
+        .run();
+    assert!(doc_path.is_dir());
+
+    p.cargo("clean --doc --target")
+        .arg(target)
+        .with_stderr_data(str![[r#"
+[REMOVED] [FILE_NUM] files, [FILE_SIZE]B total
+
+"#]])
+        .arg("-Zbuild-dir-new-layout")
+        .masquerade_as_nightly_cargo(&["new build-dir layout"])
+        .run();
+    assert!(!doc_path.is_dir());
+
+    p.change_file(
+        ".cargo/config.toml",
+        &format!("[build]\ntarget = \"{target}\""),
+    );
+    p.cargo("doc")
+        .arg("-Zbuild-dir-new-layout")
+        .masquerade_as_nightly_cargo(&["new build-dir layout"])
+        .run();
+    assert!(doc_path.is_dir());
+
+    p.cargo("clean --doc")
+        .with_stderr_data(str![[r#"
+[REMOVED] [FILE_NUM] files, [FILE_SIZE]B total
+
+"#]])
+        .arg("-Zbuild-dir-new-layout")
+        .masquerade_as_nightly_cargo(&["new build-dir layout"])
+        .run();
+    assert!(!doc_path.is_dir());
+}
+
 #[cargo_test]
 fn build_script() {
     let p = project()
diff --git a/tests/testsuite/clean_legacy_layout.rs b/tests/testsuite/clean_legacy_layout.rs
index ec22805e4..e5f37e84c 100644
--- a/tests/testsuite/clean_legacy_layout.rs
+++ b/tests/testsuite/clean_legacy_layout.rs
@@ -483,6 +483,50 @@ fn clean_doc() {
     assert!(p.build_dir().is_dir());
 }
 
+#[cargo_test]
+fn clean_doc_target() {
+    let target = rustc_host();
+    let p = project()
+        .file("Cargo.toml", &basic_manifest("foo", "0.1.0"))
+        .file("src/lib.rs", "")
+        .build();
+    let doc_path = p.build_dir().join(target).join("doc");
+
+    p.cargo("doc --target")
+        .arg(target)
+        .env("__CARGO_TEMPORARY_BUILD_DIR_NEW_LAYOUT_OPT_OUT", "1")
+        .run();
+    assert!(doc_path.is_dir());
+
+    p.cargo("clean --doc --target")
+        .arg(target)
+        .with_stderr_data(str![[r#"
+[REMOVED] [FILE_NUM] files, [FILE_SIZE]B total
+
+"#]])
+        .env("__CARGO_TEMPORARY_BUILD_DIR_NEW_LAYOUT_OPT_OUT", "1")
+        .run();
+    assert!(!doc_path.is_dir());
+
+    p.change_file(
+        ".cargo/config.toml",
+        &format!("[build]\ntarget = \"{target}\""),
+    );
+    p.cargo("doc")
+        .env("__CARGO_TEMPORARY_BUILD_DIR_NEW_LAYOUT_OPT_OUT", "1")
+        .run();
+    assert!(doc_path.is_dir());
+
+    p.cargo("clean --doc")
+        .with_stderr_data(str![[r#"
+[REMOVED] [FILE_NUM] files, [FILE_SIZE]B total
+
+"#]])
+        .env("__CARGO_TEMPORARY_BUILD_DIR_NEW_LAYOUT_OPT_OUT", "1")
+        .run();
+    assert!(!doc_path.is_dir());
+}
+
 #[cargo_test]
 fn build_script() {
     let p = project()
```
