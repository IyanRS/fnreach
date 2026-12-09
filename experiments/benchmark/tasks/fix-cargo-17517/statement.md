# `cargo metadata` output for feature metadata

### Problem

RFC 3416 and RFC 3485  are both implemented in #15056 and #17447.

A Cargo feature can now be a table with metadata including `enables` and `doc`. However, `cargo metadata` output still doesn't include any of those feature metadata at all. This makes external tools harder to consumer the information.

This was left as an RFC unresolved question that should be figured out before stabilization.



### Proposed Solution

Some possible solutions:


* Add a parallel field mirroring `features` like one map per feature
  (<https://github.com/rust-lang/rfcs/pull/3485#issuecomment-2229613051>, <https://github.com/rust-lang/rfcs/pull/3485#discussion_r2330527551>)
  Downside is that we carry duplicates until format version v2.

  Example:

  ```json
  "features": {
      "default": ["serde"],
      "serde": ["dep:serde"]
  },
  "features_v2": {
      "default": { "enables": ["serde"] },
      "serde": { "enables": ["dep:serde"], "doc": "Enables support for serialization via serde." }
  }
  ```

* Add a parallel field with only the new info.
  Smaller than full mirror field, but consumer need extra work to merge two maps

* Change `features` in place (<https://github.com/rust-lang/rfcs/pull/3485#issuecomment-3262149802>).
  It is a type change though so it may be considered a breaking change, like at least `cargo_metadata` need to update to be able to consume it.

* Bump to format-version 2.
  (<https://github.com/rust-lang/rfcs/pull/3485#issuecomment-2229243153>)
  This is the cleanest one, but we anyway need to support the v1 format forever and v2 would be opt-in.


Before jumping into any solutions, keep in mind that our JSON [compatibility policy](https://doc.rust-lang.org/nightly/cargo/commands/cargo-metadata.html#compatibility) says adding fields is fine within a format version. Type changes are not.

### Notes

Part of #14157 and #17445

<!-- TRIAGEBOT_START -->

<!-- TRIAGEBOT_ASSIGN_START -->

<!-- TRIAGEBOT_ASSIGN_END -->
<!-- TRIAGEBOT_END -->

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/metadata.rs b/tests/testsuite/metadata.rs
index adb0562dc..293b135f1 100644
--- a/tests/testsuite/metadata.rs
+++ b/tests/testsuite/metadata.rs
@@ -4984,3 +4984,77 @@ fn metadata_ignores_build_target_configuration() -> anyhow::Result<()> {
     );
     Ok(())
 }
+
+#[cargo_test]
+fn cargo_metadata_features_v2() {
+    Package::new("serde", "1.0.0").publish();
+    Package::new("log", "1.0.0").publish();
+
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+                cargo-features = ["feature-metadata"]
+
+                [package]
+                name = "foo"
+                version = "0.5.0"
+                edition = "2015"
+
+                [dependencies]
+                serde = { version = "1.0.0", optional = true }
+                log = { version = "1.0.0", optional = true }
+
+                [features]
+                default = ["serde"]
+                empty = []
+                legacy = ["empty"]
+                serde = { enables = ["dep:serde"], doc = "Enables support for serialization via serde." }
+                table_empty = { enables = [] }
+                table_without_doc = { enables = ["empty"] }
+            "#,
+        )
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("metadata --format-version 1")
+        .masquerade_as_nightly_cargo(&["feature-metadata"])
+        .with_stdout_data(
+            str![[r#"
+{
+  "packages": [
+    {
+      "name": "foo",
+      "features": {
+        "default": ["serde"],
+        "empty": [],
+        "legacy": ["empty"],
+        "log": ["dep:log"],
+        "serde": ["dep:serde"],
+        "table_empty": [],
+        "table_without_doc": ["empty"]
+      },
+      "features_v2": {
+        "default": { "enables": ["serde"] },
+        "empty": { "enables": [] },
+        "legacy": { "enables": ["empty"] },
+        "log": { "enables": ["dep:log"] },
+        "serde": {
+          "enables": ["dep:serde"],
+          "doc": "Enables support for serialization via serde."
+        },
+        "table_empty": { "enables": [] },
+        "table_without_doc": { "enables": ["empty"] }
+      },
+      "...": "{...}"
+    },
+    "{...}",
+    "{...}"
+  ],
+  "...": "{...}"
+}
+"#]]
+            .is_json(),
+        )
+        .run();
+}
```
