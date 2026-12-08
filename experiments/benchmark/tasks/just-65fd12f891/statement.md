# Collect references transitively

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/lazy.rs b/tests/lazy.rs
index b345dd25..4a49a5dd 100644
--- a/tests/lazy.rs
+++ b/tests/lazy.rs
@@ -145,19 +145,57 @@ fn assignment_used_in_function_body_is_only_evaluated_once() {
   Test::new()
     .justfile(
       "
-        set lazy
-        set unstable
+      set lazy
 
-        c := `echo x >> cnt; wc -l < cnt | tr -d ' '`
-        f(y) := y + c
+      c := `echo x >> count; wc -l < count | tr -d ' '`
+      f(y) := y + c
 
-        foo:
-          @echo {{ f('') }}{{ f('') }}
-      ",
+      foo:
+        @echo {{ f('') }}{{ f('') }}
+    ",
     )
+    .unstable()
     .arg("foo")
     .stdout("11\n")
-    .expect_file("cnt", "x\n")
+    .expect_file("count", "x\n")
+    .success();
+
+  Test::new()
+    .justfile(
+      "
+      set lazy
+
+      c := `echo x >> count; wc -l < count | tr -d ' '`
+      f(y) := y + g()
+      g() := c
+
+      foo:
+        @echo {{ f('') }}{{ f('') }}
+    ",
+    )
+    .unstable()
+    .arg("foo")
+    .stdout("11\n")
+    .expect_file("count", "x\n")
+    .success();
+
+  Test::new()
+    .justfile(
+      "
+      set lazy
+
+      c := `echo x >> count; wc -l < count | tr -d ' '`
+      f(y) := y + c
+      a := f('') + f('')
+
+      foo:
+        @echo {{ a }}
+    ",
+    )
+    .unstable()
+    .arg("foo")
+    .stdout("11\n")
+    .expect_file("count", "x\n")
     .success();
 }
 
@@ -300,6 +338,25 @@ fn assignment_with_set_export_is_evaluated() {
     .success();
 }
 
+#[test]
+fn overridden_assignment_dependencies_are_not_evaluated() {
+  Test::new()
+    .justfile(
+      "
+        set lazy
+
+        x := `exit 1`
+        y := x
+
+        foo:
+          @echo {{ y }}
+      ",
+    )
+    .args(["y=bar", "foo"])
+    .stdout("bar\n")
+    .success();
+}
+
 #[test]
 fn submodule_lazy_is_respected() {
   Test::new()
```
