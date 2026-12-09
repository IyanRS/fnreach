# `cargo tree` output with feature-unification with workspace shows other workspace members

### Problem

When using `feature-unification = "workspace"`, the `cargo tree` output is showing the entire workspace when requesting the tree for a single member.

### Steps

Using cargo's own workspace as an example, but happens in any workspace:

1. `cargo tree -p cargo --depth=1` — shows just cargo's tree.
2. `CARGO_RESOLVER_FEATURE_UNIFICATION=workspace cargo +nightly tree -p cargo --depth=1   -Zfeature-unification` — Shows separate trees for each workspace member (even unrelated to cargo).

### Possible Solution(s)

_No response_

### Notes

_No response_

### Version

```text
cargo 1.95.0-nightly (fe2f314ae 2026-01-30)
release: 1.95.0-nightly
commit-hash: fe2f314aef06e688a9517da1ac0577bb1854d01f
commit-date: 2026-01-30
host: aarch64-apple-darwin
libgit2: 1.9.2 (sys:0.20.3 vendored)
libcurl: 8.7.1 (sys:0.4.83+curl-8.15.0 system ssl:(SecureTransport) LibreSSL/3.3.6)
ssl: OpenSSL 3.5.4 30 Sep 2025
os: Mac OS 26.2.0 [64-bit]
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/feature_unification.rs b/tests/testsuite/feature_unification.rs
index 2c582a7b1..bc1370d79 100644
--- a/tests/testsuite/feature_unification.rs
+++ b/tests/testsuite/feature_unification.rs
@@ -1283,17 +1283,7 @@ fn feature_unification_cargo_tree() {
     Package::new("outside", "0.1.0")
         .feature("a", &[])
         .feature("b", &[])
-        .file(
-            "src/lib.rs",
-            r#"
-                #[cfg(all(feature = "a", feature = "b"))]
-                compile_error!("features were unified");
-                #[cfg(feature = "a")]
-                pub fn a() {}
-                #[cfg(feature = "b")]
-                pub fn b() {}
-            "#,
-        )
+        .file("src/lib.rs", "")
         .publish();
 
     let p = project()
@@ -1318,17 +1308,7 @@ fn feature_unification_cargo_tree() {
                 b = []
             "#,
         )
-        .file(
-            "common/src/lib.rs",
-            r#"
-                #[cfg(all(feature = "a", feature = "b"))]
-                compile_error!("features were unified");
-                #[cfg(feature = "a")]
-                pub fn a() {}
-                #[cfg(feature = "b")]
-                pub fn b() {}
-            "#,
-        )
+        .file("common/src/lib.rs", "")
         .file(
             "a/Cargo.toml",
             r#"
@@ -1342,7 +1322,7 @@ fn feature_unification_cargo_tree() {
                 outside = { version = "0.1.0", features = ["a"] }
             "#,
         )
-        .file("a/src/lib.rs", "pub use common::a;")
+        .file("a/src/lib.rs", "")
         .file(
             "b/Cargo.toml",
             r#"
@@ -1356,71 +1336,80 @@ fn feature_unification_cargo_tree() {
                 outside = { version = "0.1.0", features = ["b"] }
             "#,
         )
-        .file("b/src/lib.rs", "pub use common::b;")
+        .file("b/src/lib.rs", "")
         .build();
 
-    p.cargo("tree -e features")
+    p.cargo("tree --format")
+        .arg("{p} [{f}]")
         .arg("-Zfeature-unification")
         .masquerade_as_nightly_cargo(&["feature-unification"])
         .env("CARGO_RESOLVER_FEATURE_UNIFICATION", "selected")
         .with_stdout_data(str![[r#"
-a v0.1.0 ([ROOT]/foo/a)
-├── common feature "a"
-│   └── common v0.1.0 ([ROOT]/foo/common)
-├── common feature "default" (command-line)
-│   └── common v0.1.0 ([ROOT]/foo/common)
-├── outside feature "a"
-│   └── outside v0.1.0
-└── outside feature "default"
-    └── outside v0.1.0
+a v0.1.0 ([ROOT]/foo/a) []
+├── common v0.1.0 ([ROOT]/foo/common) [a,b]
+└── outside v0.1.0 [a,b]
 
-b v0.1.0 ([ROOT]/foo/b)
-├── common feature "b"
-│   └── common v0.1.0 ([ROOT]/foo/common)
-├── common feature "default" (command-line) (*)
-├── outside feature "b"
-│   └── outside v0.1.0
-└── outside feature "default" (*)
+b v0.1.0 ([ROOT]/foo/b) []
+├── common v0.1.0 ([ROOT]/foo/common) [a,b]
+└── outside v0.1.0 [a,b]
 
-common v0.1.0 ([ROOT]/foo/common)
+common v0.1.0 ([ROOT]/foo/common) [a,b]
 
 "#]])
         .run();
 
-    p.cargo("tree -e features")
+    p.cargo("tree --format")
+        .arg("{p} [{f}]")
         .arg("-Zfeature-unification")
         .masquerade_as_nightly_cargo(&["feature-unification"])
         .env("CARGO_RESOLVER_FEATURE_UNIFICATION", "workspace")
         .with_stdout_data(str![[r#"
-a v0.1.0 ([ROOT]/foo/a)
-├── common feature "a"
-│   └── common v0.1.0 ([ROOT]/foo/common)
-├── common feature "default" (command-line)
-│   └── common v0.1.0 ([ROOT]/foo/common)
-├── outside feature "a"
-│   └── outside v0.1.0
-└── outside feature "default"
-    └── outside v0.1.0
+a v0.1.0 ([ROOT]/foo/a) []
+├── common v0.1.0 ([ROOT]/foo/common) [a,b]
+└── outside v0.1.0 [a,b]
 
-b v0.1.0 ([ROOT]/foo/b)
-├── common feature "b"
-│   └── common v0.1.0 ([ROOT]/foo/common)
-├── common feature "default" (command-line) (*)
-├── outside feature "b"
-│   └── outside v0.1.0
-└── outside feature "default" (*)
+b v0.1.0 ([ROOT]/foo/b) []
+├── common v0.1.0 ([ROOT]/foo/common) [a,b]
+└── outside v0.1.0 [a,b]
 
-common v0.1.0 ([ROOT]/foo/common)
+common v0.1.0 ([ROOT]/foo/common) [a,b]
 
 "#]])
         .run();
 
-    p.cargo("tree -e features")
+    p.cargo("tree --format")
+        .arg("{p} [{f}]")
         .arg("-Zfeature-unification")
         .masquerade_as_nightly_cargo(&["feature-unification"])
         .env("CARGO_RESOLVER_FEATURE_UNIFICATION", "package")
         .with_stdout_data(str![[r#"
-common v0.1.0 ([ROOT]/foo/common)
+common v0.1.0 ([ROOT]/foo/common) []
+a v0.1.0 ([ROOT]/foo/a) []
+├── common v0.1.0 ([ROOT]/foo/common) [a]
+└── outside v0.1.0 [a]
+b v0.1.0 ([ROOT]/foo/b) []
+├── common v0.1.0 ([ROOT]/foo/common) [b]
+└── outside v0.1.0 [b]
+
+"#]])
+        .run();
+
+    p.cargo("tree -p common --format")
+        .arg("{p} [{f}]")
+        .arg("-Zfeature-unification")
+        .masquerade_as_nightly_cargo(&["feature-unification"])
+        .env("CARGO_RESOLVER_FEATURE_UNIFICATION", "workspace")
+        .with_stdout_data(str![[r#"
+common v0.1.0 ([ROOT]/foo/common) [a,b]
+
+"#]])
+        .run();
+
+    p.cargo("tree -p a -e features")
+        .arg("-Zfeature-unification")
+        .masquerade_as_nightly_cargo(&["feature-unification"])
+        .env("CARGO_RESOLVER_FEATURE_UNIFICATION", "workspace")
+        .with_stdout_data(str![[r#"
 a v0.1.0 ([ROOT]/foo/a)
 ├── common feature "a"
 │   └── common v0.1.0 ([ROOT]/foo/common)
@@ -1428,15 +1417,6 @@ a v0.1.0 ([ROOT]/foo/a)
 │   └── common v0.1.0 ([ROOT]/foo/common)
 ├── outside feature "a"
 │   └── outside v0.1.0
-└── outside feature "default"
-    └── outside v0.1.0
-b v0.1.0 ([ROOT]/foo/b)
-├── common feature "b"
-│   └── common v0.1.0 ([ROOT]/foo/common)
-├── common feature "default"
-│   └── common v0.1.0 ([ROOT]/foo/common)
-├── outside feature "b"
-│   └── outside v0.1.0
 └── outside feature "default"
     └── outside v0.1.0
 
@@ -1745,6 +1725,17 @@ fn feature_unification_of_cli_features_within_workspace() {
         .file("parent/src/lib.rs", "pub use child::a;")
         .build();
 
+    p.cargo("tree -p parent -F grandchild/a")
+        .arg("-Zfeature-unification")
+        .masquerade_as_nightly_cargo(&["feature-unification"])
+        .env("CARGO_RESOLVER_FEATURE_UNIFICATION", "workspace")
+        .with_status(101)
+        .with_stderr_data(str![[r#"
+[ERROR] the package 'parent' does not contain this feature: grandchild/a
+
+"#]])
+        .run();
+
     p.cargo("check -p parent -F grandchild/a")
         .arg("-Zfeature-unification")
         .masquerade_as_nightly_cargo(&["feature-unification"])
```
