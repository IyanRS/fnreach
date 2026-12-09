# In windows, the program by cargo run called don't have JOB_OBJECT_LIMIT_BREAKAWAY_OK flag

My app needs to create a child process with CREATE_BREAKAWAY_FROM_JOB flag, but the program by cargo run called don't have JOB_OBJECT_LIMIT_BREAKAWAY_OK flag, so I got deny error.

see https://msdn.microsoft.com/en-US/library/ms684863

I have to change `cargo run` to `cargo build && .\target\debug\app.exe` to fix this.

Is it a feature, or a bug?

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/run.rs b/tests/testsuite/run.rs
index 20be3a3fc..e97c5693b 100644
--- a/tests/testsuite/run.rs
+++ b/tests/testsuite/run.rs
@@ -27,6 +27,44 @@ hello
     assert!(p.bin("foo").is_file());
 }
 
+#[cfg(windows)]
+#[cargo_test]
+fn explicit_child_breakaway() {
+    let p = project()
+        .file(
+            "src/main.rs",
+            r#"
+                use std::os::windows::process::CommandExt;
+                use std::process::Command;
+
+                const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x01000000;
+
+                fn main() {
+                    if std::env::args().nth(1).as_deref() == Some("child") {
+                        println!("child ran");
+                        return;
+                    }
+
+                    let status = Command::new(std::env::current_exe().unwrap())
+                        .arg("child")
+                        .creation_flags(CREATE_BREAKAWAY_FROM_JOB)
+                        .status()
+                        .unwrap();
+                    assert!(status.success());
+                }
+            "#,
+        )
+        .build();
+
+    p.cargo("run --quiet")
+        .with_stderr_data("")
+        .with_stdout_data(str![[r#"
+child ran
+
+"#]])
+        .run();
+}
+
 #[cargo_test]
 fn quiet_arg() {
     let p = project()
```
