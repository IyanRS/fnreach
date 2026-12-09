# `cargo::unused_dependencies` false positive under `cargo test` when the lib produces no rlib

### Problem

`cargo test` reports a dependency as unused when the bin target does not use it, but the lib target does, if the lib `crate-type = ["staticlib"]`.

### Steps

# Minimal repro files

## `Cargo.toml`
```
[package]
name = "repro"
edition = "2024"

[lib]
crate-type = ["staticlib"]

[dependencies]
itoa = "1"
```

## `src/lib.rs`
```
pub fn repro_len() -> usize {
    itoa::Buffer::new().format(42u32).len()
}
```

## `src/main.rs`
```
fn main() {}
```

# Results
```
$ cargo +nightly test --no-run
warning: unused dependency `itoa`
 --> Cargo.toml:9:1
  |
9 | itoa = "1"
  | ^^^^^^^^^^
  |
  = note: `cargo::unused_dependencies` is set to `warn` by default
help: consider removing the dependency on `itoa`
help: to still use for development builds, move to `dev-dependencies`
```

# Expected

no warning, `src/lib.rs` uses itoa (in a public function). The [`unused_dependencies` docs](https://doc.rust-lang.org/cargo/reference/lints.html#unused_dependencies) states:
> Checks for dependencies that are not used by **any** of the cargo targets.

### Possible Solution(s)

_No response_

### Notes

_No response_

### Version

```text
This warning is emitted since `nightly-2026-09-03`, and newer
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/lints/unused_dependencies.rs b/tests/testsuite/lints/unused_dependencies.rs
index 07f8b5f11..58809c960 100644
--- a/tests/testsuite/lints/unused_dependencies.rs
+++ b/tests/testsuite/lints/unused_dependencies.rs
@@ -264,6 +264,186 @@ fn unused_dep_lib_bins() {
 
 "#]])
         .run();
+
+    p.cargo("check --all-targets")
+        .with_stderr_data(str![[r#"
+[CHECKING] foo v0.1.0 ([ROOT]/foo)
+[WARNING] unused dependency `unused`
+ --> Cargo.toml:9:13
+  |
+9 |             unused = "0.1.0"
+  |             ^^^^^^^^^^^^^^^^
+  |
+  = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
+[HELP] consider removing the dependency on `unused`
+[WARNING] `foo` (manifest) generated 1 warning
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+
+    p.cargo("test --no-run")
+        .with_stderr_data(
+            str![[r#"
+[COMPILING] bins_used v0.1.0
+[COMPILING] unused v0.1.0
+[COMPILING] lib_used v0.1.0
+[COMPILING] foo v0.1.0 ([ROOT]/foo)
+[WARNING] unused dependency `unused`
+ --> Cargo.toml:9:13
+  |
+9 |             unused = "0.1.0"
+  |             ^^^^^^^^^^^^^^^^
+  |
+  = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
+[HELP] consider removing the dependency on `unused`
+[WARNING] `foo` (manifest) generated 1 warning
+[FINISHED] `test` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+[EXECUTABLE] unittests src/lib.rs (target/debug/build/foo/[HASH]/out/foo-[HASH][EXE])
+[EXECUTABLE] unittests src/bin/bar.rs (target/debug/build/foo/[HASH]/out/bar-[HASH][EXE])
+[EXECUTABLE] unittests src/bin/foo.rs (target/debug/build/foo/[HASH]/out/foo-[HASH][EXE])
+
+"#]]
+            .unordered(),
+        )
+        .run();
+}
+
+#[cargo_test]
+fn unused_dep_static_lib_only() {
+    // Make sure that dependency uses by both binaries and libraries
+    // are being registered as used
+    Package::new("unused", "0.1.0").publish();
+    Package::new("lib_used", "0.1.0").publish();
+    Package::new("bins_used", "0.1.0").publish();
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+            [package]
+            name = "foo"
+            version = "0.1.0"
+            authors = []
+            edition = "2018"
+
+            [lib]
+            crate-type = ["staticlib"]
+
+            [dependencies]
+            unused = "0.1.0"
+            lib_used = "0.1.0"
+            bins_used = "0.1.0"
+
+            [lints.cargo]
+            default = { level = "allow", priority = -1 }
+            unused_dependencies = "warn"
+        "#,
+        )
+        .file(
+            "src/lib.rs",
+            r#"
+            use lib_used as _;
+            "#,
+        )
+        .file(
+            "src/bin/foo.rs",
+            r#"
+            use bins_used as _;
+            fn main() {}
+            "#,
+        )
+        .file(
+            "src/bin/bar.rs",
+            r#"
+            use bins_used as _;
+            fn main() {}
+            "#,
+        )
+        .build();
+
+    p.cargo("check")
+        .with_stderr_data(
+            str![[r#"
+[UPDATING] `dummy-registry` index
+[LOCKING] 3 packages to highest compatible versions
+[DOWNLOADING] crates ...
+[DOWNLOADED] bins_used v0.1.0 (registry `dummy-registry`)
+[DOWNLOADED] lib_used v0.1.0 (registry `dummy-registry`)
+[DOWNLOADED] unused v0.1.0 (registry `dummy-registry`)
+[CHECKING] bins_used v0.1.0
+[CHECKING] unused v0.1.0
+[CHECKING] lib_used v0.1.0
+[CHECKING] foo v0.1.0 ([ROOT]/foo)
+[WARNING] unused dependency `unused`
+  --> Cargo.toml:12:13
+   |
+12 |             unused = "0.1.0"
+   |             ^^^^^^^^^^^^^^^^
+   |
+   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
+[HELP] consider removing the dependency on `unused`
+[WARNING] `foo` (manifest) generated 1 warning
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]]
+            .unordered(),
+        )
+        .run();
+
+    p.cargo("check --lib")
+        .with_stderr_data(str![[r#"
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+
+    p.cargo("check --bins")
+        .with_stderr_data(str![[r#"
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+
+    p.cargo("check --bin foo")
+        .with_stderr_data(str![[r#"
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+
+    p.cargo("check --all-targets")
+        .with_stderr_data(str![[r#"
+[CHECKING] foo v0.1.0 ([ROOT]/foo)
+[WARNING] unused dependency `unused`
+  --> Cargo.toml:12:13
+   |
+12 |             unused = "0.1.0"
+   |             ^^^^^^^^^^^^^^^^
+   |
+   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
+[HELP] consider removing the dependency on `unused`
+[WARNING] `foo` (manifest) generated 1 warning
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+
+"#]])
+        .run();
+
+    p.cargo("test --no-run")
+        .with_stderr_data(
+            str![[r#"
+[COMPILING] lib_used v0.1.0
+[COMPILING] bins_used v0.1.0
+[COMPILING] unused v0.1.0
+[COMPILING] foo v0.1.0 ([ROOT]/foo)
+[FINISHED] `test` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+[EXECUTABLE] unittests src/lib.rs (target/debug/build/foo/[HASH]/out/foo-[HASH][EXE])
+[EXECUTABLE] unittests src/bin/bar.rs (target/debug/build/foo/[HASH]/out/bar-[HASH][EXE])
+[EXECUTABLE] unittests src/bin/foo.rs (target/debug/build/foo/[HASH]/out/foo-[HASH][EXE])
+
+"#]]
+            .unordered(),
+        )
+        .run();
 }
 
 #[cargo_test]
```
