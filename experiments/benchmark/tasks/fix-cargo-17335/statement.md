# Tracking Issue for min-publish-age RFC 3923

### Summary

RFC: [#3923](https://github.com/rust-lang/rfcs/pull/3923)
Original issue: https://github.com/rust-lang/cargo/issues/15973
Implementation: https://github.com/rust-lang/cargo/pull/17012
Documentation: https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#min-publish-age

This RFC adds a configuration to set the minimum publish age used for dependency resolution.


### Unresolved Issues

* [ ] How do we make it clear when things are held back?
  * The "locking" message for [Cargo time machine (generate lock files based on old registry state) #5221](https://github.com/rust-lang/cargo/issues/5221) lists one time but the time here is dependent on where any given package is from
  * We list MSRVs for unselected packages, should we also list publish times? I'm assuming that should be in local time
  * Locking message for [Cargo time machine (generate lock files based on old registry state) #5221](https://github.com/rust-lang/cargo/issues/5221) is in UTC time, see [Tracking Issue for _lockfile-publish-time_ #16271](https://github.com/rust-lang/cargo/issues/16271), when relative time differences likely make local time more relevant
  * "latest" is time based when what we mean is "highest" or "maximum"
* [ ] Implementation wise, will there be much complexity in getting per registry information into `VersionPreferences` and using it?
* [ ] `deny` precedence between this and `incompatible-rust-version`?
  * Both produce errors, but `incompatible-rust-version` will likely be evaluated first to increase the chance of builds succeeding.
* [x] The `registry.min-publish-age` / `registries.min-publish-age` precedence rule
  * `[registry]` table and `[registries.crates-io]` is confusing
  * https://github.com/rust-lang/cargo/pull/17012#discussion_r3410783028
  * Removed and deferred `registry.min-publish-age` if we need that in the future. See <https://github.com/rust-lang/cargo/pull/17353>.
* [ ]  `cargo install` behavior 
  * there were some miscommunication in the RFC. Before the last edit the "skip" was interpreted in two different way: not respecting min-age policy, or not picking too-new versions. Need to decide which direction we go before stabilization
  * https://github.com/rust-lang/cargo/pull/17012#discussion_r3407208298
* [ ] `cargo update --breaking` behavior.
  * Currently not respecting min-policy
  * Not a stabilization blocker unless `--breaking` gets stabilized first.
  * https://github.com/rust-lang/cargo/pull/17012#discussion_r3407324258
* [x] More helps and hints diagnostic needed to match RFC's diagonstic style.
  * https://github.com/rust-lang/cargo/pull/17012#discussion_r3408539323 fixed by https://github.com/rust-lang/cargo/pull/17118
  * https://github.com/rust-lang/cargo/pull/17012#discussion_r3410775996 fixed by https://github.com/rust-lang/cargo/pull/17117


### Future Extensions

- Support `fallback` for `resolver.incompatible-publish-age`
- Add an exclude list for `min-publish-age`
- When all compatible older-than-min-age versions are yanked and a newer non-yanked version exists, Cargo could alert the user that they may want to override with `--precise`.
- Potentially support other source of publish time besides the `pubtime` field from a cargo registry.
- A `resolver.now` field for setting the reference time that `min-publish-age` is compared against. This could be useful for offline workflows where wall-clock time keeps advancing but the registry index may be stale.

(see RFC)


### About tracking issues

Tracking issues are used to record the overall progress of implementation.
They are also used as hubs connecting to other relevant issues, e.g., bugs or open design questions.
A tracking issue is however *not* meant for large scale discussion, questions, or bug reports about a feature.
Instead, open a dedicated issue for the specific matter and add the relevant feature gate label.


<!-- TRIAGEBOT_START -->

<!-- TRIAGEBOT_ASSIGN_START -->

<!-- TRIAGEBOT_ASSIGN_END -->
<!-- TRIAGEBOT_END -->

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/cargo/z_help/stdout.term.svg b/tests/testsuite/cargo/z_help/stdout.term.svg
index 356948d91..80f9e2b4b 100644
--- a/tests/testsuite/cargo/z_help/stdout.term.svg
+++ b/tests/testsuite/cargo/z_help/stdout.term.svg
@@ -1,4 +1,4 @@
-<svg width="1255px" height="992px" xmlns="http://www.w3.org/2000/svg">
+<svg width="1255px" height="974px" xmlns="http://www.w3.org/2000/svg">
   <style>
     .fg { fill: #AAAAAA }
     .bg { fill: #000000 }
@@ -68,61 +68,59 @@
 </tspan>
     <tspan x="10px" y="478px"><tspan>    -Z json-target-spec            Enable `.json` target spec files</tspan>
 </tspan>
-    <tspan x="10px" y="496px"><tspan>    -Z min-publish-age             Enable the `min-publish-age` configuration for dependency version age filtering</tspan>
+    <tspan x="10px" y="496px"><tspan>    -Z minimal-versions            Resolve minimal dependency versions instead of maximum</tspan>
 </tspan>
-    <tspan x="10px" y="514px"><tspan>    -Z minimal-versions            Resolve minimal dependency versions instead of maximum</tspan>
+    <tspan x="10px" y="514px"><tspan>    -Z msrv-policy                 Enable rust-version aware policy within cargo</tspan>
 </tspan>
-    <tspan x="10px" y="532px"><tspan>    -Z msrv-policy                 Enable rust-version aware policy within cargo</tspan>
+    <tspan x="10px" y="532px"><tspan>    -Z mtime-on-use                Configure Cargo to update the mtime of used files</tspan>
 </tspan>
-    <tspan x="10px" y="550px"><tspan>    -Z mtime-on-use                Configure Cargo to update the mtime of used files</tspan>
+    <tspan x="10px" y="550px"><tspan>    -Z no-index-update             Do not update the registry index even if the cache is outdated</tspan>
 </tspan>
-    <tspan x="10px" y="568px"><tspan>    -Z no-index-update             Do not update the registry index even if the cache is outdated</tspan>
+    <tspan x="10px" y="568px"><tspan>    -Z panic-abort-tests           Enable support to run tests with -Cpanic=abort</tspan>
 </tspan>
-    <tspan x="10px" y="586px"><tspan>    -Z panic-abort-tests           Enable support to run tests with -Cpanic=abort</tspan>
+    <tspan x="10px" y="586px"><tspan>    -Z panic-immediate-abort       Enable setting `panic = "immediate-abort"` in profiles</tspan>
 </tspan>
-    <tspan x="10px" y="604px"><tspan>    -Z panic-immediate-abort       Enable setting `panic = "immediate-abort"` in profiles</tspan>
+    <tspan x="10px" y="604px"><tspan>    -Z profile-hint-mostly-unused  Enable the `hint-mostly-unused` setting in profiles to mark a crate as mostly unused.</tspan>
 </tspan>
-    <tspan x="10px" y="622px"><tspan>    -Z profile-hint-mostly-unused  Enable the `hint-mostly-unused` setting in profiles to mark a crate as mostly unused.</tspan>
+    <tspan x="10px" y="622px"><tspan>    -Z profile-rustflags           Enable the `rustflags` option in profiles in .cargo/config.toml file</tspan>
 </tspan>
-    <tspan x="10px" y="640px"><tspan>    -Z profile-rustflags           Enable the `rustflags` option in profiles in .cargo/config.toml file</tspan>
+    <tspan x="10px" y="640px"><tspan>    -Z public-dependency           Respect a dependency's `public` field in Cargo.toml to control public/private dependencies</tspan>
 </tspan>
-    <tspan x="10px" y="658px"><tspan>    -Z public-dependency           Respect a dependency's `public` field in Cargo.toml to control public/private dependencies</tspan>
+    <tspan x="10px" y="658px"><tspan>    -Z publish-timeout             Enable the `publish.timeout` key in .cargo/config.toml file</tspan>
 </tspan>
-    <tspan x="10px" y="676px"><tspan>    -Z publish-timeout             Enable the `publish.timeout` key in .cargo/config.toml file</tspan>
+    <tspan x="10px" y="676px"><tspan>    -Z root-dir                    Set the root directory relative to which paths are printed (defaults to workspace root)</tspan>
 </tspan>
-    <tspan x="10px" y="694px"><tspan>    -Z root-dir                    Set the root directory relative to which paths are printed (defaults to workspace root)</tspan>
+    <tspan x="10px" y="694px"><tspan>    -Z rustc-unicode               Enable `rustc`'s unicode error format in Cargo's error messages</tspan>
 </tspan>
-    <tspan x="10px" y="712px"><tspan>    -Z rustc-unicode               Enable `rustc`'s unicode error format in Cargo's error messages</tspan>
+    <tspan x="10px" y="712px"><tspan>    -Z rustdoc-depinfo             Use dep-info files in rustdoc rebuild detection</tspan>
 </tspan>
-    <tspan x="10px" y="730px"><tspan>    -Z rustdoc-depinfo             Use dep-info files in rustdoc rebuild detection</tspan>
+    <tspan x="10px" y="730px"><tspan>    -Z rustdoc-map                 Allow passing external documentation mappings to rustdoc</tspan>
 </tspan>
-    <tspan x="10px" y="748px"><tspan>    -Z rustdoc-map                 Allow passing external documentation mappings to rustdoc</tspan>
+    <tspan x="10px" y="748px"><tspan>    -Z rustdoc-mergeable-info      Use rustdoc mergeable cross-crate-info files</tspan>
 </tspan>
-    <tspan x="10px" y="766px"><tspan>    -Z rustdoc-mergeable-info      Use rustdoc mergeable cross-crate-info files</tspan>
+    <tspan x="10px" y="766px"><tspan>    -Z rustdoc-scrape-examples     Allows Rustdoc to scrape code examples from reverse-dependencies</tspan>
 </tspan>
-    <tspan x="10px" y="784px"><tspan>    -Z rustdoc-scrape-examples     Allows Rustdoc to scrape code examples from reverse-dependencies</tspan>
+    <tspan x="10px" y="784px"><tspan>    -Z sbom                        Enable the `sbom` option in build config in .cargo/config.toml file</tspan>
 </tspan>
-    <tspan x="10px" y="802px"><tspan>    -Z sbom                        Enable the `sbom` option in build config in .cargo/config.toml file</tspan>
+    <tspan x="10px" y="802px"><tspan>    -Z script                      Enable support for single-file, `.rs` packages</tspan>
 </tspan>
-    <tspan x="10px" y="820px"><tspan>    -Z script                      Enable support for single-file, `.rs` packages</tspan>
+    <tspan x="10px" y="820px"><tspan>    -Z section-timings             Enable support for extended compilation sections in --timings output</tspan>
 </tspan>
-    <tspan x="10px" y="838px"><tspan>    -Z section-timings             Enable support for extended compilation sections in --timings output</tspan>
+    <tspan x="10px" y="838px"><tspan>    -Z target-applies-to-host      Enable the `target-applies-to-host` key in the .cargo/config.toml file</tspan>
 </tspan>
-    <tspan x="10px" y="856px"><tspan>    -Z target-applies-to-host      Enable the `target-applies-to-host` key in the .cargo/config.toml file</tspan>
+    <tspan x="10px" y="856px"><tspan>    -Z trim-paths                  Enable the `trim-paths` option in profiles</tspan>
 </tspan>
-    <tspan x="10px" y="874px"><tspan>    -Z trim-paths                  Enable the `trim-paths` option in profiles</tspan>
+    <tspan x="10px" y="874px"><tspan>    -Z unstable-options            Allow the usage of unstable options</tspan>
 </tspan>
-    <tspan x="10px" y="892px"><tspan>    -Z unstable-options            Allow the usage of unstable options</tspan>
+    <tspan x="10px" y="892px">
 </tspan>
-    <tspan x="10px" y="910px">
+    <tspan x="10px" y="910px"><tspan>Run with `cargo -Z [FLAG] [COMMAND]`</tspan>
 </tspan>
-    <tspan x="10px" y="928px"><tspan>Run with `cargo -Z [FLAG] [COMMAND]`</tspan>
+    <tspan x="10px" y="928px">
 </tspan>
-    <tspan x="10px" y="946px">
+    <tspan x="10px" y="946px"><tspan>See https://doc.rust-lang.org/nightly/cargo/reference/unstable.html for more information about these flags.</tspan>
 </tspan>
-    <tspan x="10px" y="964px"><tspan>See https://doc.rust-lang.org/nightly/cargo/reference/unstable.html for more information about these flags.</tspan>
-</tspan>
-    <tspan x="10px" y="982px">
+    <tspan x="10px" y="964px">
 </tspan>
   </text>
 
diff --git a/tests/testsuite/min_publish_age.rs b/tests/testsuite/min_publish_age.rs
index 82352ab9c..ea57d2a4b 100644
--- a/tests/testsuite/min_publish_age.rs
+++ b/tests/testsuite/min_publish_age.rs
@@ -25,158 +25,6 @@ fn publish_packages() {
         .publish();
 }
 
-#[cargo_test]
-fn feature_gated() {
-    publish_packages();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-                [package]
-                name = "foo"
-                edition = "2021"
-
-                [dependencies]
-                bar = "1.0"
-            "#,
-        )
-        .file(
-            ".cargo/config.toml",
-            r#"
-                [registry]
-                global-min-publish-age = "7 days"
-            "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
-        .env("__CARGO_TEST_INVOCATION_TIME", NOW)
-        .with_stderr_data(str![[r#"
-[WARNING] ignoring `registry.global-min-publish-age` without `-Zmin-publish-age`
-[UPDATING] `dummy-registry` index
-[LOCKING] 1 package to highest compatible version
-
-"#]])
-        .run();
-
-    assert_e2e().eq(
-        p.read_lockfile(),
-        str![[r##"
-# This file is automatically @generated by Cargo.
-# It is not intended for manual editing.
-version = 4
-
-[[package]]
-name = "bar"
-version = "1.1.0"
-source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "2216902cacb5611f65e00da63d917a6b9f4dbb10ddc39ee24c853322ab44b041"
-
-[[package]]
-name = "foo"
-version = "0.0.0"
-dependencies = [
- "bar",
-]
-
-"##]],
-    );
-}
-
-#[cargo_test]
-fn feature_gated_env() {
-    publish_packages();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-                [package]
-                name = "foo"
-                edition = "2021"
-
-                [dependencies]
-                bar = "1.0"
-            "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile")
-        .env("CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE", "7 days")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
-        .env("__CARGO_TEST_INVOCATION_TIME", NOW)
-        .with_stderr_data(str![[r#"
-[WARNING] ignoring `registry.global-min-publish-age` without `-Zmin-publish-age`
-[UPDATING] `dummy-registry` index
-[LOCKING] 1 package to highest compatible version
-
-"#]])
-        .run();
-
-    assert_e2e().eq(
-        p.read_lockfile(),
-        str![[r##"
-# This file is automatically @generated by Cargo.
-# It is not intended for manual editing.
-version = 4
-
-[[package]]
-name = "bar"
-version = "1.1.0"
-source = "registry+https://github.com/rust-lang/crates.io-index"
-checksum = "2216902cacb5611f65e00da63d917a6b9f4dbb10ddc39ee24c853322ab44b041"
-
-[[package]]
-name = "foo"
-version = "0.0.0"
-dependencies = [
- "bar",
-]
-
-"##]],
-    );
-}
-
-#[cargo_test]
-fn warns_on_resolver_config_without_flag() {
-    publish_packages();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-                [package]
-                name = "foo"
-                edition = "2021"
-
-                [dependencies]
-                bar = "1.0"
-            "#,
-        )
-        .file(
-            ".cargo/config.toml",
-            r#"
-                [resolver]
-                incompatible-publish-age = "deny"
-            "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile")
-        .with_stderr_data(str![[r#"
-[WARNING] ignoring `resolver.incompatible-publish-age` without `-Zmin-publish-age`
-[UPDATING] `dummy-registry` index
-[LOCKING] 1 package to highest compatible version
-
-"#]])
-        .run();
-}
-
 #[cargo_test]
 fn filters_too_new_versions() {
     publish_packages();
@@ -203,8 +51,7 @@ fn filters_too_new_versions() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -267,8 +114,7 @@ fn incompatible_publish_age_allow() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -331,8 +177,7 @@ fn incompatible_publish_age_deny() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -406,8 +251,7 @@ fn no_candidates_error() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_status(101)
         .with_stderr_data(str![[r#"
@@ -454,13 +298,11 @@ fn report_unchanged_too_new_version() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .run();
 
-    p.cargo("update --verbose -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("update --verbose")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -511,8 +353,7 @@ fn report_rust_version_note_over_too_new_note() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -573,8 +414,7 @@ dependencies = [
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("check -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("check")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -649,8 +489,7 @@ fn patched_versions_preserved() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `alternative` index
@@ -712,8 +551,7 @@ fn versions_without_pubtime_unaffected() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -757,8 +595,7 @@ fn cargo_install_ignores_min_publish_age() {
         .pubtime("2006-08-06T00:00:00Z")
         .publish();
 
-    cargo_process("install foo -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    cargo_process("install foo")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .env("CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE", "7 days")
         .with_stderr_data(str![[r#"
@@ -793,8 +630,7 @@ fn cargo_install_allows_too_new_deps() {
         .pubtime("2006-07-25T00:00:00Z")
         .publish();
 
-    cargo_process("install foo -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    cargo_process("install foo")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .env("CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE", "7 days")
         .with_stderr_data(str![[r#"
@@ -844,8 +680,7 @@ fn cargo_install_path_allows_too_new_deps() {
         .file("src/main.rs", "extern crate bar; fn main() {}")
         .build();
 
-    p.cargo("install --path . -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("install --path .")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [INSTALLING] foo v0.0.0 ([ROOT]/foo)
@@ -893,8 +728,7 @@ dependencies = [
         .pubtime("2006-07-25T00:00:00Z")
         .publish();
 
-    cargo_process("install --locked foo -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    cargo_process("install --locked foo")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .env("CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE", "7 days")
         .with_stderr_data(str![[r#"
@@ -943,8 +777,7 @@ fn update_precise_to_too_new() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -977,8 +810,7 @@ dependencies = [
 "##]],
     );
 
-    p.cargo("update bar --precise 1.1.0 -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("update bar --precise 1.1.0")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_status(101)
         .with_stderr_data(str![[r#"
@@ -1046,8 +878,7 @@ fn update_precise_with_allow() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -1080,8 +911,7 @@ dependencies = [
 "##]],
     );
 
-    p.cargo("update bar --precise 1.1.0 -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("update bar --precise 1.1.0")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .env("CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE", "allow")
         .with_stderr_data(str![[r#"
@@ -1141,8 +971,7 @@ fn publish_age_zero() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -1201,8 +1030,7 @@ fn publish_age_invalid() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_status(101)
         .with_stderr_data(str![[r#"
@@ -1238,8 +1066,7 @@ fn registries_crates_io() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -1302,8 +1129,7 @@ fn registries_crates_io_overrides_global() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -1370,8 +1196,7 @@ fn registries_alt() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `alternative` index
@@ -1442,8 +1267,7 @@ fn registries_alt_overrides_global() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `alternative` index
@@ -1510,8 +1334,7 @@ fn registries_alt_respects_global() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `alternative` index
@@ -1589,8 +1412,7 @@ fn resolve_with_backtracking() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("generate-lockfile -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("generate-lockfile")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -1656,8 +1478,7 @@ fn cargo_add_skips_too_new() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("add bar -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("add bar")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
@@ -1714,8 +1535,7 @@ fn cargo_add_all_versions_too_new() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("add bar -Zmin-publish-age")
-        .masquerade_as_nightly_cargo(&["min-publish-age"])
+    p.cargo("add bar")
         .env("__CARGO_TEST_INVOCATION_TIME", NOW)
         .with_status(101)
         .with_stderr_data(str![[r#"
@@ -1756,9 +1576,9 @@ fn generate_lockfile_with_publish_time_and_min_publish_age() {
         .build();
 
     p.cargo(&format!(
-        "generate-lockfile --publish-time {NOW} -Zmin-publish-age -Zunstable-options"
+        "generate-lockfile --publish-time {NOW} -Zunstable-options"
     ))
-    .masquerade_as_nightly_cargo(&["publish-time", "min-publish-age"])
+    .masquerade_as_nightly_cargo(&["publish-time"])
     .with_stderr_data(str![[r#"
 [UPDATING] `dummy-registry` index
 [LOCKING] 1 package to highest compatible version as of 7 days before 2006-08-08T00:00:00Z
```
