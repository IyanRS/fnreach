# shell completion for `--features` shows incorrect help when feature names overlap in workspace

### Problem

The shell completion for `--features` has a problem.

In a workspace, if two crates define features with the same name, the completion only shows one entry. It is labeled as "from \<one of the crate>".

This happens because `ArgValueCandidates` only keeps the first value when there are duplicate names.

### Steps

1. Create a workspace with two crates.
2. Define a feature with the same name in both crates.
3. Use shell completion for `--features`.

### Possible Solution(s)

1. Show two entries with the same feature name, each marked as from its source crate (this may not be supported by current `clap_complete`).
2. Or show a single entry with combined help like "from crate1,crate2". 
  - This could be implemented by checking before the push at https://github.com/rust-lang/cargo/blob/77fb9722e3e5ec33ca7adc1e99c9e15e512bb21f/src/util/command_prelude.rs#L1169-L1173 If it already exists, then update its help field.

### Notes

This issue is mostly a display problem and has no impact on actual usage.

If it is confirmed that this issue should be fixed, I am willing to try to submit a PR.

### Version

```text
cargo 1.99.0-nightly (c79e8f894 2026-08-04)
release: 1.99.0-nightly
commit-hash: c79e8f89441b3e73d6d65d125c0c745792808c74
commit-date: 2026-08-04
host: x86_64-unknown-linux-gnu
libgit2: 1.9.6 (sys:0.21.0 vendored)
libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
ssl: OpenSSL 3.6.3 9 Jun 2026
os: Arch Linux Rolling Release [64-bit]
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/completions.rs b/tests/testsuite/completions.rs
new file mode 100644
index 000000000..6712abb49
--- /dev/null
+++ b/tests/testsuite/completions.rs
@@ -0,0 +1,124 @@
+//! Tests for shell completion.
+
+use crate::prelude::*;
+use cargo_test_support::{project, str};
+
+#[cargo_test]
+fn complete_features_duplicate_in_workspace() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                [workspace]
+                members = ["crate_a", "crate_b", "crate_c"]
+            "#,
+        )
+        .file(
+            "crate_a/Cargo.toml",
+            r#"
+                [package]
+                name = "crate_a"
+                version = "0.1.0"
+                edition = "2021"
+
+                [features]
+                shared_feature = []
+                feature_a = []
+            "#,
+        )
+        .file("crate_a/src/lib.rs", "")
+        .file(
+            "crate_b/Cargo.toml",
+            r#"
+                [package]
+                name = "crate_b"
+                version = "0.1.0"
+                edition = "2021"
+
+                [features]
+                shared_feature = []
+                feature_b = []
+            "#,
+        )
+        .file("crate_b/src/lib.rs", "")
+        .file(
+            "crate_c/Cargo.toml",
+            r#"
+                [package]
+                name = "crate_c"
+                version = "0.1.0"
+                edition = "2021"
+
+                [features]
+                shared_feature = []
+            "#,
+        )
+        .file("crate_c/src/lib.rs", "")
+        .build();
+
+    p.cargo("-- cargo check --features")
+        .arg("")
+        .masquerade_as_nightly_cargo(&["completions"])
+        .env("CARGO_COMPLETE", "fish")
+        .with_stdout_data(str![[r#"
+feature_a	from crate_a
+shared_feature	from crate_a, crate_b, crate_c
+feature_b	from crate_b
+
+"#]])
+        .run();
+}
+
+#[cargo_test]
+fn complete_features_duplicate_in_workspace_from_member() {
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                [workspace]
+                members = ["crate_a", "crate_b"]
+            "#,
+        )
+        .file(
+            "crate_a/Cargo.toml",
+            r#"
+                [package]
+                name = "crate_a"
+                version = "0.1.0"
+                edition = "2021"
+
+                [features]
+                shared_feature = []
+                feature_a = []
+            "#,
+        )
+        .file("crate_a/src/lib.rs", "")
+        .file(
+            "crate_b/Cargo.toml",
+            r#"
+                [package]
+                name = "crate_b"
+                version = "0.1.0"
+                edition = "2021"
+
+                [features]
+                shared_feature = []
+                feature_b = []
+            "#,
+        )
+        .file("crate_b/src/lib.rs", "")
+        .build();
+
+    p.cargo("-- cargo check --features")
+        .arg("")
+        .cwd("crate_b")
+        .masquerade_as_nightly_cargo(&["completions"])
+        .env("CARGO_COMPLETE", "fish")
+        .with_stdout_data(str![[r#"
+shared_feature	from crate_a, crate_b
+feature_b	from crate_b
+feature_a	from crate_a
+
+"#]])
+        .run();
+}
diff --git a/tests/testsuite/main.rs b/tests/testsuite/main.rs
index c73042736..13c7eb186 100644
--- a/tests/testsuite/main.rs
+++ b/tests/testsuite/main.rs
@@ -78,6 +78,7 @@ mod clean;
 mod clean_legacy_layout;
 mod collisions;
 mod compile_time_deps;
+mod completions;
 mod concurrent;
 mod config;
 mod config_cli;
```
