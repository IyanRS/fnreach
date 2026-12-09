# Incorrect suggestion-diff for lint `unused_workspace_dependencies`

## Problem

Cargo suggests broken code for short (`one.line`) dependency defs.

```toml
[dependencies]
rand.version = "*"
sub.path = "sub"
```


Diff:
```diff
7 - rand.version = "*"
7 + .version = "*"
...
8 - sub.path = "sub"
8 + .path = "sub"
```



## Steps to reproduce

1. `cargo new --vcs=none --lib --name="main" ./tmp`
2. `cargo new --vcs=none --lib --name="sub" ./tmp/sub`
3. edit main manifest (`tmp/Cargo.toml`), add dependency for `main` crate as well as for `workspace`:
```toml
[dependencies]
sub.path = "sub"

[workspace.dependencies]
sub.path = "sub"
```

4. `cargo check`, read warnings

```text
warning: unused workspace dependency
  --> Cargo.toml:17:1
   |
17 | sub.path = "sub"
   | ^^^
   |
   = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the unused dependency
   |
17 - sub.path = "sub"
17 + .path = "sub"
```

☝🏻 here is two last lines (diff) are totally wrong.



- - -

Version:
```text
cargo 1.97.0-nightly (eb9b60f1f 2026-04-24)
release: 1.97.0-nightly
commit-hash: eb9b60f1f6604b5e022c56be31692c215b8ba11d
commit-date: 2026-04-24
host: aarch64-apple-darwin
```


 - - -

Update. Same problem for named dependencies:
```
[dependencies.rand]
version = "*"
```
```diff
9 - [dependencies.rand]
9 + [dependencies.
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/lints/mod.rs b/tests/testsuite/lints/mod.rs
index 3f6ea250d..7fc47efaf 100644
--- a/tests/testsuite/lints/mod.rs
+++ b/tests/testsuite/lints/mod.rs
@@ -484,9 +484,6 @@ fn explicit_lint_level_overrides_default() {
   |
   = [NOTE] `cargo::redundant_homepage` is set to `deny` in `[lints]`
 [HELP] consider removing `package.homepage`
-  |
-8 -             homepage = "https://github.com/rust-lang/cargo/"
-  |
 [ERROR] could not parse `foo` (manifest) due to 1 previous error
 
 "#]])
diff --git a/tests/testsuite/lints/redundant_homepage.rs b/tests/testsuite/lints/redundant_homepage.rs
index ca6161726..22e19ecb1 100644
--- a/tests/testsuite/lints/redundant_homepage.rs
+++ b/tests/testsuite/lints/redundant_homepage.rs
@@ -37,9 +37,6 @@ redundant_homepage = "warn"
   |
   = [NOTE] `cargo::redundant_homepage` is set to `warn` in `[lints]`
 [HELP] consider removing `package.homepage`
-  |
-7 - homepage = "https://github.com/rust-lang/cargo/"
-  |
 [WARNING] `cargo` (manifest) generated 1 warning
 
 "#]])
@@ -81,9 +78,6 @@ redundant_homepage = "warn"
   |
   = [NOTE] `cargo::redundant_homepage` is set to `warn` in `[lints]`
 [HELP] consider removing `package.homepage`
-  |
-7 - homepage = "https://docs.rs/cargo/latest/cargo/"
-  |
 [WARNING] `cargo` (manifest) generated 1 warning
 
 "#]])
@@ -129,9 +123,6 @@ redundant_homepage = "warn"
    |
    = [NOTE] `cargo::redundant_homepage` is set to `warn` in `[lints]`
 [HELP] consider removing `package.homepage`
-   |
-11 - homepage.workspace = true
-   |
 [WARNING] `cargo` (manifest) generated 1 warning
 
 "#]])
diff --git a/tests/testsuite/lints/redundant_readme.rs b/tests/testsuite/lints/redundant_readme.rs
index efff49089..5a0865caa 100644
--- a/tests/testsuite/lints/redundant_readme.rs
+++ b/tests/testsuite/lints/redundant_readme.rs
@@ -35,9 +35,6 @@ redundant_readme = "warn"
   |
   = [NOTE] `cargo::redundant_readme` is set to `warn` in `[lints]`
 [HELP] consider removing `package.readme`
-  |
-7 - readme = "README.md"
-  |
 [WARNING] `foo` (manifest) generated 1 warning
 
 "#]])
diff --git a/tests/testsuite/lints/unused_dependencies.rs b/tests/testsuite/lints/unused_dependencies.rs
index b5d43b6fa..0c1f2aa15 100644
--- a/tests/testsuite/lints/unused_dependencies.rs
+++ b/tests/testsuite/lints/unused_dependencies.rs
@@ -50,10 +50,7 @@ fn unused_dep_normal() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -112,10 +109,7 @@ fn unused_dep_build() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -162,10 +156,7 @@ fn unused_dep_build_no_build_rs() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [UPDATING] `dummy-registry` index
 [LOCKING] 1 package to latest compatible version
@@ -249,10 +240,7 @@ fn unused_dep_lib_bins() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 
 "#]]
@@ -342,10 +330,7 @@ fn unused_dep_build_with_used_dep_normal() {
   |             ^^^^^^^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused_build = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -407,10 +392,7 @@ fn unused_dep_normal_but_implicit_used_dep_dev() {
   |             ^^^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             used_dev = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -428,10 +410,7 @@ fn unused_dep_normal_but_implicit_used_dep_dev() {
   |             ^^^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             used_dev = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [HELP] to still use for development builds, move to `dev-dependencies`
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
@@ -497,10 +476,7 @@ fn unused_dep_normal_but_explicit_used_dep_dev() {
   |             ^^^^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             used_once = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -631,10 +607,7 @@ fn optional_dependency() {
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = { version = "0.1.0", optional = true }
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 
 "#]]
@@ -696,10 +669,7 @@ fn unused_dep_renamed() {
   |             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             baz = { package = "bar", version = "0.1.0" }
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 
 "#]]
@@ -754,10 +724,7 @@ fn warning_replay() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -774,10 +741,7 @@ fn warning_replay() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -841,10 +805,7 @@ fn unused_dep_target() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 
 "#]]
@@ -1132,9 +1093,8 @@ fn package_selection() {
   |             ^^^^^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
+[HELP] consider removing the unused dependency
   |
-9 -             unused_bar = "0.1.0"
   |
 [WARNING] unused dependency
   --> foo/Cargo.toml:11:13
@@ -1143,32 +1103,19 @@ fn package_selection() {
    |             ^^^
    |
    = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
+[HELP] consider removing the unused dependency
    |
-11 -             bar.path = "../bar"
-11 +             .path = "../bar"
    |
 [WARNING] unused dependency
   --> foo/Cargo.toml:12:13
-   |
 12 |             external.path = "../external"
    |             ^^^^^^^^
-   |
-[HELP] remove the dependency
-   |
-12 -             external.path = "../external"
-12 +             .path = "../external"
-   |
+[HELP] consider removing the unused dependency
 [WARNING] unused dependency
  --> foo/Cargo.toml:9:13
-  |
 9 |             unused_foo = "0.1.0"
   |             ^^^^^^^^^^^^^^^^^^^^
-  |
-[HELP] remove the dependency
-  |
-9 -             unused_foo = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `bar` (manifest) generated 1 warning
 [WARNING] `foo` (manifest) generated 3 warnings
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
@@ -1189,32 +1136,21 @@ fn package_selection() {
    |             ^^^
    |
    = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
+[HELP] consider removing the unused dependency
    |
-11 -             bar.path = "../bar"
-11 +             .path = "../bar"
    |
 [WARNING] unused dependency
   --> foo/Cargo.toml:12:13
-   |
 12 |             external.path = "../external"
    |             ^^^^^^^^
-   |
-[HELP] remove the dependency
-   |
-12 -             external.path = "../external"
-12 +             .path = "../external"
-   |
+[HELP] consider removing the unused dependency
 [WARNING] unused dependency
  --> foo/Cargo.toml:9:13
   |
 9 |             unused_foo = "0.1.0"
   |             ^^^^^^^^^^^^^^^^^^^^
   |
-[HELP] remove the dependency
-  |
-9 -             unused_foo = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 3 warnings
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -1234,10 +1170,7 @@ fn package_selection() {
   |             ^^^^^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused_bar = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `bar` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -1431,10 +1364,7 @@ fn allow_rustflags() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -1489,10 +1419,7 @@ fn allow_attribute() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -1546,10 +1473,7 @@ fn deny_in_manifest() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `deny` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [ERROR] could not finalize `foo` (manifest) due to 1 previous error
 
 "#]])
@@ -1603,10 +1527,7 @@ fn deny_rustflags() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -1661,10 +1582,7 @@ fn deny_attribute() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -1719,10 +1637,7 @@ fn forbid_rustflags() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -1777,10 +1692,7 @@ fn forbid_attribute() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
diff --git a/tests/testsuite/lints/unused_workspace_dependencies.rs b/tests/testsuite/lints/unused_workspace_dependencies.rs
index fea445265..9b202b45c 100644
--- a/tests/testsuite/lints/unused_workspace_dependencies.rs
+++ b/tests/testsuite/lints/unused_workspace_dependencies.rs
@@ -86,20 +86,14 @@ workspace = true
    | ^^^^^^^^^^^^^
    |
    = [NOTE] `cargo::unused_workspace_dependencies` is set to `warn` in `[lints]`
-[HELP] consider removing the unused dependency
-   |
-12 - not-inherited = "1"
-   |
+[HELP] consider removing the unused workspace dependency
 [WARNING] unused workspace dependency
   --> Cargo.toml:11:1
    |
 11 | unused = "1"
    | ^^^^^^
    |
-[HELP] consider removing the unused dependency
-   |
-11 - unused = "1"
-   |
+[HELP] consider removing the unused workspace dependency
 [WARNING] workspace (manifest) generated 2 warnings
 [UPDATING] `dummy-registry` index
 [LOCKING] 6 packages to latest compatible versions
diff --git a/tests/testsuite/lints/unused_workspace_package_fields.rs b/tests/testsuite/lints/unused_workspace_package_fields.rs
index 7174d86f0..ab4f38321 100644
--- a/tests/testsuite/lints/unused_workspace_package_fields.rs
+++ b/tests/testsuite/lints/unused_workspace_package_fields.rs
@@ -59,9 +59,6 @@ workspace = true
   |
   = [NOTE] `cargo::unused_workspace_package_fields` is set to `warn` in `[lints]`
 [HELP] consider removing the unused field
-  |
-8 - rust-version = "1.0"
-  |
 [WARNING] unused field in `workspace.package`
  --> Cargo.toml:9:1
   |
@@ -69,9 +66,6 @@ workspace = true
   | ^^^^^^^
   |
 [HELP] consider removing the unused field
-  |
-9 - unknown = "foo"
-  |
 [WARNING] workspace (manifest) generated 2 warnings
 [WARNING] Cargo.toml: unused manifest key: workspace.package.unknown
 [WARNING] `foo` (manifest) generated 1 warning
diff --git a/tests/testsuite/warning_override.rs b/tests/testsuite/warning_override.rs
index dc4f6baae..79d0d613d 100644
--- a/tests/testsuite/warning_override.rs
+++ b/tests/testsuite/warning_override.rs
@@ -268,9 +268,6 @@ fn lint_parse_pass() {
   |
   = [NOTE] `cargo::redundant_homepage` is set to `warn` in `[lints]`
 [HELP] consider removing `package.homepage`
-  |
-8 -             homepage = "https://github.com/rust-lang/cargo/"
-  |
 [WARNING] `foo` (manifest) generated 1 warning
 
 "#]])
@@ -288,9 +285,6 @@ fn lint_parse_pass() {
   |
   = [NOTE] `cargo::redundant_homepage` is set to `warn` in `[lints]`
 [HELP] consider removing `package.homepage`
-  |
-8 -             homepage = "https://github.com/rust-lang/cargo/"
-  |
 [WARNING] `foo` (manifest) generated 1 warning
 [CHECKING] foo v0.1.0 ([ROOT]/foo)
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
@@ -330,9 +324,6 @@ fn lint_parse_pass() {
   |
   = [NOTE] `cargo::redundant_homepage` is set to `warn` in `[lints]`
 [HELP] consider removing `package.homepage`
-  |
-8 -             homepage = "https://github.com/rust-lang/cargo/"
-  |
 [WARNING] `foo` (manifest) generated 1 warning
 [ERROR] warnings are denied by `build.warnings` configuration
 
@@ -354,9 +345,6 @@ fn lint_parse_pass() {
   |
   = [NOTE] `cargo::redundant_homepage` is set to `warn` in `[lints]`
 [HELP] consider removing `package.homepage`
-  |
-8 -             homepage = "https://github.com/rust-lang/cargo/"
-  |
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 [ERROR] warnings are denied by `build.warnings` configuration
@@ -412,10 +400,7 @@ fn lint_build_result_pass() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 
@@ -445,10 +430,7 @@ fn lint_build_result_pass() {
   |             ^^^^^^^^^^^^^^^^
   |
   = [NOTE] `cargo::unused_dependencies` is set to `warn` in `[lints]`
-[HELP] remove the dependency
-  |
-9 -             unused = "0.1.0"
-  |
+[HELP] consider removing the unused dependency
 [WARNING] `foo` (manifest) generated 1 warning
 [FINISHED] `dev` profile [unoptimized + debuginfo] target(s) in [ELAPSED]s
 [ERROR] warnings are denied by `build.warnings` configuration
```
