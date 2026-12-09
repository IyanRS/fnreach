# "unexpected cargo internal error" on uv release 0.11.16 upload to crates.io

### Problem

Release [job](https://github.com/astral-sh/uv/actions/runs/26253837281/job/77278959282#step:5:320)
```
   Published uv-build v0.11.16 at registry `crates-io`
error: no packages ready to publish but 25 packages remain in plan with 1 awaiting confirmation: uv v0.11.16, uv-audit v0.0.49, uv-bin-install v0.0.49, uv-build-frontend v0.0.49, uv-cache v0.0.49, uv-cli v0.0.49, uv-client v0.0.49, uv-configuration v0.0.49, uv-dispatch v0.0.49, uv-distribution v0.0.49, uv-extract v0.0.49, uv-installer v0.0.49, uv-publish v0.0.49, uv-python v0.0.49, uv-requirements v0.0.49, uv-requirements-txt v0.0.49, uv-resolver v0.0.49, uv-scripts v0.0.49, uv-settings v0.0.49, uv-test v0.0.49, uv-tool v0.0.49, uv-torch v0.0.49, uv-types v0.0.49, uv-virtualenv v0.0.49, and uv-workspace v0.0.49
note: this is an unexpected cargo internal error
note: we would appreciate a bug report: https://github.com/rust-lang/cargo/issues/
note: cargo 1.97.0-nightly (eb94155a9 2026-04-09)
Publishing workspace crate versions that do not exist on crates.io:
  uv@0.11.16
  uv-audit@0.0.49
```

Is this merely a crates.io service timeout with unclear error, different presentation than other times?

Should / can uv request crates.io credentials that allow more uploads from a runner at once?


## Other failures — likely just timeouts

Notably [`0.11.9`](https://github.com/astral-sh/uv/releases/tag/0.11.9) (mentioned) release [job](https://github.com/astral-sh/uv/actions/runs/25359185135/job/74362183138#step:4:308) also recently failed, but logs more clearly report upload timeouts.
```
  = note: the registry may have a backlog that is delaying making the crate available. The crate should be available soon.
error: unable to publish uv v0.11.9, uv-audit v0.0.42, uv-bin-install v0.0.42, uv-build-frontend v0.0.42, uv-cache v0.0.42, uv-cli v0.0.42, uv-client v0.0.42, uv-configuration v0.0.42, uv-dispatch v0.0.42, uv-distribution v0.0.42, uv-distribution-types v0.0.42, uv-extract v0.0.42, uv-git v0.0.42, uv-installer v0.0.42, uv-publish v0.0.42, uv-python v0.0.42, uv-requirements v0.0.42, uv-requirements-txt v0.0.42, uv-resolver v0.0.42, uv-scripts v0.0.42, uv-settings v0.0.42, uv-test v0.0.42, uv-tool v0.0.42, uv-torch v0.0.42, uv-types v0.0.42, uv-virtualenv v0.0.42, and uv-workspace v0.0.42 due to a timeout while waiting for published dependencies to be available.
```



### Steps

_No response_

### Possible Solution(s)

_No response_

### Notes

_No response_

### Version

```text
Github runner, `cargo 1.97.0-nightly (eb94155a9 2026-04-09)`

https://github.com/astral-sh/uv/actions/runs/26253837281/workflow
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/publish.rs b/tests/testsuite/publish.rs
index 6145b3997..57082b967 100644
--- a/tests/testsuite/publish.rs
+++ b/tests/testsuite/publish.rs
@@ -3409,6 +3409,112 @@ fn timeout_waiting_for_publish() {
         .run();
 }
 
+#[cargo_test]
+fn wait_for_workspace_publish() {
+    let arc: Arc<Mutex<u32>> = Arc::new(Mutex::new(0));
+
+    let registry = registry::RegistryBuilder::new()
+        .http_api()
+        .http_index()
+        .add_responder("/index/1/c", move |req, server| {
+            let mut lock = arc.lock().unwrap();
+            *lock += 1;
+            // 3 queries come from resolving `c` during packaging of `a`
+            // 3 more from the wait loop while `b` and `c` are being confirmed
+            // `c` becomes available on the 7th query, unblocking `a`
+            if *lock <= 6 {
+                server.not_found(req)
+            } else {
+                server.index(req)
+            }
+        })
+        .build();
+
+    let p = project()
+        .file(
+            "Cargo.toml",
+            r#"
+            [workspace]
+            members = ["a", "b", "c"]
+            "#,
+        )
+        .file(
+            "a/Cargo.toml",
+            r#"
+            [package]
+            name = "a"
+            version = "1.0.0"
+            edition = "2015"
+            license = "MIT"
+            description = "a"
+            repository = "a"
+
+            [dependencies]
+            b = { version = "1.0", path = "../b" }
+            c = { version = "1.0", path = "../c" }
+            "#,
+        )
+        .file("a/src/lib.rs", "")
+        .file(
+            "b/Cargo.toml",
+            r#"
+            [package]
+            name = "b"
+            version = "1.0.0"
+            edition = "2015"
+            license = "MIT"
+            description = "b"
+            repository = "b"
+            "#,
+        )
+        .file("b/src/lib.rs", "")
+        .file(
+            "c/Cargo.toml",
+            r#"
+            [package]
+            name = "c"
+            version = "1.0.0"
+            edition = "2015"
+            license = "MIT"
+            description = "c"
+            repository = "c"
+            "#,
+        )
+        .file("c/src/lib.rs", "")
+        .build();
+
+    p.cargo("publish --workspace --no-verify")
+        .replace_crates_io(registry.index_url())
+        .with_status(0)
+        .with_stderr_data(str![[r#"
+[UPDATING] crates.io index
+[PACKAGING] b v1.0.0 ([ROOT]/foo/b)
+[PACKAGED] 4 files, [FILE_SIZE]B ([FILE_SIZE]B compressed)
+[PACKAGING] c v1.0.0 ([ROOT]/foo/c)
+[PACKAGED] 4 files, [FILE_SIZE]B ([FILE_SIZE]B compressed)
+[PACKAGING] a v1.0.0 ([ROOT]/foo/a)
+[UPDATING] crates.io index
+[PACKAGED] 4 files, [FILE_SIZE]B ([FILE_SIZE]B compressed)
+[UPLOADING] b v1.0.0 ([ROOT]/foo/b)
+[UPLOADED] b v1.0.0 to registry `crates-io`
+[UPLOADING] c v1.0.0 ([ROOT]/foo/c)
+[UPLOADED] c v1.0.0 to registry `crates-io`
+[NOTE] waiting for b v1.0.0 or c v1.0.0 to be available at registry `crates-io`.
+      1 remaining crate to be published
+[PUBLISHED] b v1.0.0 at registry `crates-io`
+[NOTE] waiting for c v1.0.0 to be available at registry `crates-io`.
+      1 remaining crate to be published
+[PUBLISHED] c v1.0.0 at registry `crates-io`
+[UPLOADING] a v1.0.0 ([ROOT]/foo/a)
+[UPLOADED] a v1.0.0 to registry `crates-io`
+[NOTE] waiting for a v1.0.0 to be available at registry `crates-io`
+[HELP] you may press ctrl-c to skip waiting; the crate should be available shortly
+[PUBLISHED] a v1.0.0 at registry `crates-io`
+
+"#]])
+        .run();
+}
+
 #[cargo_test]
 fn timeout_waiting_for_dependency_publish() {
     // Publish doesn't happen within the timeout window.
```
