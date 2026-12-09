# Cargo scripts ignore frontmatter when the file starts with a UTF-8 BOM

### Problem

Unlike `rustc`, Cargo's `ScriptSource::parse` does not skip a leading UTF-8 byte order mark (BOM) before parsing the shebang or frontmatter of a Rust script.

As a result, embedded manifests are silently ignored when script files are saved with a BOM. This can occur with editors such as Notepad or Visual Studio, or when using `Out-File -Encoding utf8` in Windows PowerShell 5.1.

### Steps to reproduce

1. Create a Rust script named `foo.rs` containing frontmatter with an external dependency.
2. Save the file using UTF-8 with BOM.
3. Run `cargo +nightly -Zscript foo.rs`.
4. Alternatively, try adding a dependency using `cargo +nightly -Zscript add --manifest-path foo.rs serde`.

### Actual behavior

- `cargo -Zscript` ignores the embedded manifest, resulting in missing dependencies (`error[E0433]: cannot find module or crate`) and an unspecified package edition.
- `cargo -Zscript add` does not recognize the existing frontmatter and inserts a second one before the BOM.
- The resulting source file is rejected by `rustc` with `unknown start of token: \u{feff}`.

### Expected behavior

Cargo should handle a leading UTF-8 BOM consistently with `rustc`, as documented in the Rust Reference's [Input format](https://doc.rust-lang.org/reference/input-format.html).

- Existing frontmatter and shebangs should be recognized.
- Embedded dependencies and package configuration should be respected.
- Manifest modifications should preserve the BOM.
- Newly inserted frontmatter should be placed after the BOM.

### Root cause

`ScriptSource::parse` does not account for a leading UTF-8 BOM before attempting to identify the shebang or frontmatter, unlike the input preprocessing performed by `rustc`.

### Suggested solution

Skip the leading BOM during parsing while keeping span offsets relative to the original file contents. This ensures that manifest editing preserves the BOM and that newly inserted frontmatter is positioned correctly.

A fix is in #17806.

---

🤖 **LLM involvement:** An LLM-based coding assistant was used to identify the bug, develop a reproducer, and draft this report. The findings were reviewed and validated locally by a human.

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/cargo_add/mod.rs b/tests/testsuite/cargo_add/mod.rs
index d097eaf87..fe0ce9aaf 100644
--- a/tests/testsuite/cargo_add/mod.rs
+++ b/tests/testsuite/cargo_add/mod.rs
@@ -151,6 +151,8 @@ mod rustc_incompatible;
 mod rustc_latest;
 mod rustc_older;
 mod script_bare;
+mod script_bom_bare;
+mod script_bom_frontmatter;
 mod script_escape;
 mod script_frontmatter;
 mod script_frontmatter_empty;
diff --git a/tests/testsuite/cargo_add/script_bom_bare/in/cargo-test-fixture.rs b/tests/testsuite/cargo_add/script_bom_bare/in/cargo-test-fixture.rs
new file mode 100644
index 000000000..78a46b278
--- /dev/null
+++ b/tests/testsuite/cargo_add/script_bom_bare/in/cargo-test-fixture.rs
@@ -0,0 +1 @@
+﻿fn main() {}
diff --git a/tests/testsuite/cargo_add/script_bom_bare/mod.rs b/tests/testsuite/cargo_add/script_bom_bare/mod.rs
new file mode 100644
index 000000000..baef47e3d
--- /dev/null
+++ b/tests/testsuite/cargo_add/script_bom_bare/mod.rs
@@ -0,0 +1,39 @@
+use crate::prelude::*;
+use cargo_test_support::Project;
+use cargo_test_support::compare::assert_ui;
+use cargo_test_support::current_dir;
+use cargo_test_support::file;
+use cargo_test_support::str;
+
+#[cargo_test]
+fn case() {
+    cargo_test_support::registry::init();
+    for ver in [
+        "0.1.1+my-package",
+        "0.2.0+my-package",
+        "0.2.3+my-package",
+        "0.4.1+my-package",
+        "20.0.0+my-package",
+        "99999.0.0+my-package",
+        "99999.0.0-alpha.1+my-package",
+    ] {
+        cargo_test_support::registry::Package::new("my-package", ver).publish();
+    }
+
+    let project = Project::from_template(current_dir!().join("in"));
+    let project_root = project.root();
+    let cwd = &project_root;
+
+    snapbox::cmd::Command::cargo_ui()
+        .masquerade_as_nightly_cargo(&["script"])
+        .arg("-Zscript")
+        .arg("add")
+        .arg_line("--manifest-path cargo-test-fixture.rs my-package")
+        .current_dir(cwd)
+        .assert()
+        .success()
+        .stdout_eq(str![""])
+        .stderr_eq(file!["stderr.term.svg"]);
+
+    assert_ui().subset_matches(current_dir!().join("out"), &project_root);
+}
diff --git a/tests/testsuite/cargo_add/script_bom_bare/out/cargo-test-fixture.rs b/tests/testsuite/cargo_add/script_bom_bare/out/cargo-test-fixture.rs
new file mode 100644
index 000000000..d8716cb64
--- /dev/null
+++ b/tests/testsuite/cargo_add/script_bom_bare/out/cargo-test-fixture.rs
@@ -0,0 +1,9 @@
+﻿---
+[package]
+edition = "2024"
+
+[dependencies]
+my-package = "99999.0.0"
+---
+
+fn main() {}
diff --git a/tests/testsuite/cargo_add/script_bom_bare/stderr.term.svg b/tests/testsuite/cargo_add/script_bom_bare/stderr.term.svg
new file mode 100644
index 000000000..0d83dfb1e
--- /dev/null
+++ b/tests/testsuite/cargo_add/script_bom_bare/stderr.term.svg
@@ -0,0 +1,37 @@
+<svg width="1465px" height="128px" xmlns="http://www.w3.org/2000/svg">
+  <style>
+    .fg { fill: #AAAAAA }
+    .bg { fill: #000000 }
+    .fg-bright-cyan { fill: #55FFFF }
+    .fg-bright-green { fill: #55FF55 }
+    .fg-yellow { fill: #AA5500 }
+    .container {
+      padding: 0 10px;
+      line-height: 18px;
+    }
+    .bold { font-weight: bold; }
+    tspan {
+      font: 14px SFMono-Regular, Consolas, Liberation Mono, Menlo, monospace;
+      white-space: pre;
+      line-height: 18px;
+    }
+  </style>
+
+  <rect width="100%" height="100%" y="0" rx="4.5" class="bg" />
+
+  <text xml:space="preserve" class="container fg">
+    <tspan x="10px" y="28px"><tspan class="fg-yellow bold">warning</tspan><tspan>: `package.edition` is unspecified, defaulting to the latest edition (currently `[..]`)</tspan>
+</tspan>
+    <tspan x="10px" y="46px"><tspan class="fg-bright-cyan bold">help</tspan><tspan>: to pin the edition, run `cargo fix --manifest-path [ROOT]/case/cargo-test-fixture.rs`</tspan>
+</tspan>
+    <tspan x="10px" y="64px"><tspan class="fg-bright-green bold">    Updating</tspan><tspan> `dummy-registry` index</tspan>
+</tspan>
+    <tspan x="10px" y="82px"><tspan class="fg-bright-green bold">      Adding</tspan><tspan> my-package v99999.0.0 to dependencies</tspan>
+</tspan>
+    <tspan x="10px" y="100px"><tspan class="fg-bright-green bold">     Locking</tspan><tspan> 1 package to highest Rust [..] compatible version</tspan>
+</tspan>
+    <tspan x="10px" y="118px">
+</tspan>
+  </text>
+
+</svg>
diff --git a/tests/testsuite/cargo_add/script_bom_frontmatter/in/cargo-test-fixture.rs b/tests/testsuite/cargo_add/script_bom_frontmatter/in/cargo-test-fixture.rs
new file mode 100644
index 000000000..eb783719d
--- /dev/null
+++ b/tests/testsuite/cargo_add/script_bom_frontmatter/in/cargo-test-fixture.rs
@@ -0,0 +1,7 @@
+﻿---
+[package]
+edition = "2015"
+---
+
+fn main() {
+}
diff --git a/tests/testsuite/cargo_add/script_bom_frontmatter/mod.rs b/tests/testsuite/cargo_add/script_bom_frontmatter/mod.rs
new file mode 100644
index 000000000..baef47e3d
--- /dev/null
+++ b/tests/testsuite/cargo_add/script_bom_frontmatter/mod.rs
@@ -0,0 +1,39 @@
+use crate::prelude::*;
+use cargo_test_support::Project;
+use cargo_test_support::compare::assert_ui;
+use cargo_test_support::current_dir;
+use cargo_test_support::file;
+use cargo_test_support::str;
+
+#[cargo_test]
+fn case() {
+    cargo_test_support::registry::init();
+    for ver in [
+        "0.1.1+my-package",
+        "0.2.0+my-package",
+        "0.2.3+my-package",
+        "0.4.1+my-package",
+        "20.0.0+my-package",
+        "99999.0.0+my-package",
+        "99999.0.0-alpha.1+my-package",
+    ] {
+        cargo_test_support::registry::Package::new("my-package", ver).publish();
+    }
+
+    let project = Project::from_template(current_dir!().join("in"));
+    let project_root = project.root();
+    let cwd = &project_root;
+
+    snapbox::cmd::Command::cargo_ui()
+        .masquerade_as_nightly_cargo(&["script"])
+        .arg("-Zscript")
+        .arg("add")
+        .arg_line("--manifest-path cargo-test-fixture.rs my-package")
+        .current_dir(cwd)
+        .assert()
+        .success()
+        .stdout_eq(str![""])
+        .stderr_eq(file!["stderr.term.svg"]);
+
+    assert_ui().subset_matches(current_dir!().join("out"), &project_root);
+}
diff --git a/tests/testsuite/cargo_add/script_bom_frontmatter/out/cargo-test-fixture.rs b/tests/testsuite/cargo_add/script_bom_frontmatter/out/cargo-test-fixture.rs
new file mode 100644
index 000000000..278e0b35a
--- /dev/null
+++ b/tests/testsuite/cargo_add/script_bom_frontmatter/out/cargo-test-fixture.rs
@@ -0,0 +1,10 @@
+﻿---
+[package]
+edition = "2015"
+
+[dependencies]
+my-package = "99999.0.0"
+---
+
+fn main() {
+}
diff --git a/tests/testsuite/cargo_add/script_bom_frontmatter/stderr.term.svg b/tests/testsuite/cargo_add/script_bom_frontmatter/stderr.term.svg
new file mode 100644
index 000000000..2efa21328
--- /dev/null
+++ b/tests/testsuite/cargo_add/script_bom_frontmatter/stderr.term.svg
@@ -0,0 +1,31 @@
+<svg width="740px" height="92px" xmlns="http://www.w3.org/2000/svg">
+  <style>
+    .fg { fill: #AAAAAA }
+    .bg { fill: #000000 }
+    .fg-bright-green { fill: #55FF55 }
+    .container {
+      padding: 0 10px;
+      line-height: 18px;
+    }
+    .bold { font-weight: bold; }
+    tspan {
+      font: 14px SFMono-Regular, Consolas, Liberation Mono, Menlo, monospace;
+      white-space: pre;
+      line-height: 18px;
+    }
+  </style>
+
+  <rect width="100%" height="100%" y="0" rx="4.5" class="bg" />
+
+  <text xml:space="preserve" class="container fg">
+    <tspan x="10px" y="28px"><tspan class="fg-bright-green bold">    Updating</tspan><tspan> `dummy-registry` index</tspan>
+</tspan>
+    <tspan x="10px" y="46px"><tspan class="fg-bright-green bold">      Adding</tspan><tspan> my-package v99999.0.0 to dependencies</tspan>
+</tspan>
+    <tspan x="10px" y="64px"><tspan class="fg-bright-green bold">     Locking</tspan><tspan> 1 package to highest compatible version</tspan>
+</tspan>
+    <tspan x="10px" y="82px">
+</tspan>
+  </text>
+
+</svg>
diff --git a/tests/testsuite/script/cargo.rs b/tests/testsuite/script/cargo.rs
index 2163b3c5f..676254e2d 100644
--- a/tests/testsuite/script/cargo.rs
+++ b/tests/testsuite/script/cargo.rs
@@ -306,6 +306,35 @@ Hello world!
         .run();
 }
 
+#[cargo_test(nightly, reason = "-Zscript is unstable")]
+fn clean_output_with_edition_and_bom() {
+    let script = "\u{feff}---
+[package]
+edition = \"2018\"
+---
+
+fn main() {
+    println!(\"Hello world!\");
+}";
+    let p = cargo_test_support::project()
+        .file("script.rs", script)
+        .build();
+
+    p.cargo("-Zscript -v script.rs")
+        .masquerade_as_nightly_cargo(&["script"])
+        .with_stdout_data(str![[r#"
+Hello world!
+
+"#]])
+        .with_stderr_data(str![[r#"
+[COMPILING] script v0.0.0 ([ROOT]/foo/script.rs)
+[FINISHED] `dev` profile [unoptimized + partial debuginfo] target(s) in [ELAPSED]s
+[RUNNING] `[ROOT]/home/.cargo/build/[HASH]/target/debug/script[EXE]`
+
+"#]])
+        .run();
+}
+
 #[cargo_test(nightly, reason = "-Zscript is unstable")]
 fn warning_without_edition() {
     let script = r#"#!/usr/bin/env cargo
```
