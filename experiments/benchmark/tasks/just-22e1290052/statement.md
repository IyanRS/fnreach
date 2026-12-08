# Surround interoplation expressions with spaces when formatting

Implement this change in the `just` repository.

When you finish, the acceptance tests below are applied to `tests/` and the integration suite is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/format_string.rs b/tests/format_string.rs
index 7b8c93ed..87707f85 100644
--- a/tests/format_string.rs
+++ b/tests/format_string.rs
@@ -254,9 +254,18 @@ fn dump() {
   case("f''''''");
   case(r#"f"""#);
   case(r#"f"""""""#);
-  case("f'{{'a'}}b{{'c'}}d'");
-  case("f'''{{'a'}}b{{'c'}}d'''");
-  case(r#"f"""{{'a'}}b{{'c'}}d""""#);
+  case("f'{{ 'a' }}b{{ 'c' }}d'");
+  case("f'''{{ 'a' }}b{{ 'c' }}d'''");
+  case(r#"f"""{{ 'a' }}b{{ 'c' }}d""""#);
+}
+
+#[test]
+fn interpolation_expressions_are_formatted_with_spaces() {
+  Test::new()
+    .justfile("foo := f'{{'a'}}'")
+    .arg("--dump")
+    .stdout("foo := f'{{ 'a' }}'\n")
+    .success();
 }
 
 #[test]
```
