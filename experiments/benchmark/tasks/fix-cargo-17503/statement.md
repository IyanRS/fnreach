# OUT_DIR is also set when running the program

The docs for `OUT_DIR` say (emphasis mine)

> If the package has a build script, this is set to the folder where the build script should place its output. See below for more information. **(Only set during compilation.)**

However, [in actuality](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&gist=d69cb85aaf815acf8886bc467a26edaf), the environment variable is also set when the program is executed.

Either the docs should be adjusted to match the actual behavior, or the actual behavior should be adjusted to match the docs.

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/run.rs b/tests/testsuite/run.rs
index dfa3c7bdc..20be3a3fc 100644
--- a/tests/testsuite/run.rs
+++ b/tests/testsuite/run.rs
@@ -1973,3 +1973,30 @@ fn run_binary_with_same_name_as_dependency() {
 "#]])
         .run();
 }
+
+#[cargo_test]
+fn cargo_run_does_not_leak_out_dir() {
+    let p = project()
+        .file("build.rs", "fn main() {}")
+        .file(
+            "src/main.rs",
+            r#"
+            fn main() {
+                assert!(
+                    std::env::var("OUT_DIR").is_err(),
+                    "OUT_DIR should not be set at runtime"
+                );
+            }
+            "#,
+        )
+        .build();
+
+    p.cargo("run")
+        .with_stderr_data(str![[r#"
+[COMPILING] foo v0.0.1 ([ROOT]/foo)
+[FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
+[RUNNING] `target/debug/foo[EXE]`
+
+"#]])
+        .run();
+}
diff --git a/tests/testsuite/test.rs b/tests/testsuite/test.rs
index daa869b0e..b22a0e989 100644
--- a/tests/testsuite/test.rs
+++ b/tests/testsuite/test.rs
@@ -5649,7 +5649,7 @@ fn cargo_test_set_out_dir_env_var() {
                 pub mod tests {
                     #[test]
                     fn test_add() {
-                        assert!(std::env::var("OUT_DIR").is_ok());
+                        let _ = env!("OUT_DIR");
                         assert_eq!(foo::add(2, 5), 7);
                     }
                 }
```
