# Ignore disabled indentation settings

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format.rs b/tests/format.rs
index 2016b537..fe5682aa 100644
--- a/tests/format.rs
+++ b/tests/format.rs
@@ -1625,6 +1625,31 @@ foo:
   );
 }
 
+#[cfg(not(windows))]
+#[test]
+fn ignore_disabled_indentation_setting() {
+  Test::new()
+    .justfile(
+      "
+        [windows]
+        set indentation := \"\\t\"
+
+        [unix]
+        set indentation := \"  \"
+
+        foo:
+            echo a
+      ",
+    )
+    .args(["--fmt", "--unstable"])
+    .stderr_regex("wrote justfile to `.*justfile`\n")
+    .expect_file(
+      "justfile",
+      "[windows]\nset indentation := \"\\t\"\n\n[unix]\nset indentation := \"  \"\n\nfoo:\n  echo a\n",
+    )
+    .success();
+}
+
 #[test]
 fn indentation_flag_overrides_setting_dump() {
   Test::new()
```
