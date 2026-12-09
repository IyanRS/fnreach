# Tracking Issue for `-Zmem-stats`

### Summary

Original issue: https://github.com/rust-lang/cargo/issues/17520
Implementation: https://github.com/rust-lang/cargo/pull/17531
Documentation: https://doc.rust-lang.org/nightly/cargo/reference/unstable.html#my-feature

Track "peak memory usage per unit" metric in Cargo timing report, showing the peak resident set size of each build unit’s process.




### Unresolved Issues

* [x] HTML UI polish (merge the table into main unit table; give a table column sort feature) https://github.com/rust-lang/cargo/pull/17631
* [ ] `cargo report timings` and `-Zbuild-analysis` integration

### Future Extensions

* More per-unit metrics like CPU and disk space usage

### About tracking issues

Tracking issues are used to record the overall progress of implementation.
They are also used as hubs connecting to other relevant issues, e.g., bugs or open design questions.
A tracking issue is however *not* meant for large scale discussion, questions, or bug reports about a feature.
Instead, open a dedicated issue for the specific matter and add the relevant feature gate label.

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/build_analysis.rs b/tests/testsuite/build_analysis.rs
index 908d95681..ef18b9bc9 100644
--- a/tests/testsuite/build_analysis.rs
+++ b/tests/testsuite/build_analysis.rs
@@ -102,6 +102,10 @@ fn log_msg_build_started() {
     );
 }
 
+#[cfg_attr(
+    any(target_os = "solaris", target_os = "illumos"),
+    ignore = "`libc::wait4` is not available"
+)]
 #[cargo_test]
 fn log_msg_timing_info() {
     let p = project()
@@ -147,6 +151,13 @@ fn log_msg_timing_info() {
     "run_id": "[..]T[..]Z-[..]",
     "timestamp": "[..]T[..]Z"
   },
+  {
+    "bytes": "{...}",
+    "index": 0,
+    "reason": "unit-peak-memory",
+    "run_id": "[..]T[..]Z-[..]",
+    "timestamp": "[..]T[..]Z"
+  },
   {
     "elapsed": "{...}",
     "index": 0,
@@ -171,6 +182,13 @@ fn log_msg_timing_info() {
     "run_id": "[..]T[..]Z-[..]",
     "timestamp": "[..]T[..]Z"
   },
+  {
+    "bytes": "{...}",
+    "index": 1,
+    "reason": "unit-peak-memory",
+    "run_id": "[..]T[..]Z-[..]",
+    "timestamp": "[..]T[..]Z"
+  },
   {
     "elapsed": "{...}",
     "index": 1,
@@ -185,6 +203,10 @@ fn log_msg_timing_info() {
     );
 }
 
+#[cfg_attr(
+    any(target_os = "solaris", target_os = "illumos"),
+    ignore = "`libc::wait4` is not available"
+)]
 #[cargo_test(nightly, reason = "rustc --json=timings is unstable")]
 fn log_msg_timing_info_section_timings() {
     let p = project()
@@ -247,6 +269,13 @@ fn log_msg_timing_info_section_timings() {
     "section": "codegen",
     "timestamp": "[..]T[..]Z"
   },
+  {
+    "bytes": "{...}",
+    "index": 0,
+    "reason": "unit-peak-memory",
+    "run_id": "[..]T[..]Z-[..]",
+    "timestamp": "[..]T[..]Z"
+  },
   {
     "elapsed": "{...}",
     "index": 0,
@@ -287,6 +316,13 @@ fn log_msg_timing_info_section_timings() {
     "section": "codegen",
     "timestamp": "[..]T[..]Z"
   },
+  {
+    "bytes": "{...}",
+    "index": 1,
+    "reason": "unit-peak-memory",
+    "run_id": "[..]T[..]Z-[..]",
+    "timestamp": "[..]T[..]Z"
+  },
   {
     "elapsed": "{...}",
     "index": 1,
diff --git a/tests/testsuite/cargo/z_help/stdout.term.svg b/tests/testsuite/cargo/z_help/stdout.term.svg
index 448ac276d..3b85dc013 100644
--- a/tests/testsuite/cargo/z_help/stdout.term.svg
+++ b/tests/testsuite/cargo/z_help/stdout.term.svg
@@ -1,4 +1,4 @@
-<svg width="1255px" height="992px" xmlns="http://www.w3.org/2000/svg">
+<svg width="1255px" height="974px" xmlns="http://www.w3.org/2000/svg">
   <style>
     .fg { fill: #AAAAAA }
     .bg { fill: #000000 }
@@ -66,63 +66,61 @@
 </tspan>
     <tspan x="10px" y="460px"><tspan>    -Z json-target-spec            Enable `.json` target spec files</tspan>
 </tspan>
-    <tspan x="10px" y="478px"><tspan>    -Z mem-stats                   Report peak memory usage per build unit in --timings output</tspan>
+    <tspan x="10px" y="478px"><tspan>    -Z minimal-versions            Resolve minimal dependency versions instead of maximum</tspan>
 </tspan>
-    <tspan x="10px" y="496px"><tspan>    -Z minimal-versions            Resolve minimal dependency versions instead of maximum</tspan>
+    <tspan x="10px" y="496px"><tspan>    -Z msrv-policy                 Enable rust-version aware policy within cargo</tspan>
 </tspan>
-    <tspan x="10px" y="514px"><tspan>    -Z msrv-policy                 Enable rust-version aware policy within cargo</tspan>
+    <tspan x="10px" y="514px"><tspan>    -Z mtime-on-use                Configure Cargo to update the mtime of used files</tspan>
 </tspan>
-    <tspan x="10px" y="532px"><tspan>    -Z mtime-on-use                Configure Cargo to update the mtime of used files</tspan>
+    <tspan x="10px" y="532px"><tspan>    -Z no-index-update             Do not update the registry index even if the cache is outdated</tspan>
 </tspan>
-    <tspan x="10px" y="550px"><tspan>    -Z no-index-update             Do not update the registry index even if the cache is outdated</tspan>
+    <tspan x="10px" y="550px"><tspan>    -Z panic-abort-tests           Enable support to run tests with -Cpanic=abort</tspan>
 </tspan>
-    <tspan x="10px" y="568px"><tspan>    -Z panic-abort-tests           Enable support to run tests with -Cpanic=abort</tspan>
+    <tspan x="10px" y="568px"><tspan>    -Z panic-immediate-abort       Enable setting `panic = "immediate-abort"` in profiles</tspan>
 </tspan>
-    <tspan x="10px" y="586px"><tspan>    -Z panic-immediate-abort       Enable setting `panic = "immediate-abort"` in profiles</tspan>
+    <tspan x="10px" y="586px"><tspan>    -Z prerelease                  Allow selecting pre-release versions with `update --precise`</tspan>
 </tspan>
-    <tspan x="10px" y="604px"><tspan>    -Z prerelease                  Allow selecting pre-release versions with `update --precise`</tspan>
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
+    <tspan x="10px" y="856px"><tspan>    -Z term-graphics               Enable the `term.graphics` key in the .cargo/config.toml file</tspan>
 </tspan>
-    <tspan x="10px" y="874px"><tspan>    -Z term-graphics               Enable the `term.graphics` key in the .cargo/config.toml file</tspan>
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
 
diff --git a/tests/testsuite/timings.rs b/tests/testsuite/timings.rs
index 2334f7217..074c8886f 100644
--- a/tests/testsuite/timings.rs
+++ b/tests/testsuite/timings.rs
@@ -136,7 +136,7 @@ fn report_generated_without_any_units() {
     assert!(html.contains("const UNIT_DATA = [];"));
 }
 
-/// Test that peak memory is reported when `--timings` and `-Zmem-stats` are used.
+/// Test that peak memory is reported when `--timings` is used.
 ///
 /// Peak memory reporting relies on OS-specific APIs.
 #[cfg(not(any(target_os = "solaris", target_os = "illumos")))] // `libc::wait4` is not available.
@@ -147,9 +147,7 @@ fn peak_memory_reported() {
         .file("src/lib.rs", "")
         .build();
 
-    p.cargo("build --timings -Zmem-stats")
-        .masquerade_as_nightly_cargo(&["mem-stats"])
-        .run();
+    p.cargo("build --timings").run();
 
     let html = p.read_file("target/cargo-timings/cargo-timing.html");
     // Assert that peak memory was captured and that the memory column is rendered.
@@ -158,21 +156,6 @@ fn peak_memory_reported() {
     assert!(html.contains(r#"<th title="Peak memory (RSS)">Memory</th>"#));
 }
 
-/// Without `-Zmem-stats`, `--timings` should not display peak memory.
-#[cargo_test]
-fn peak_memory_not_reported_without_flag() {
-    let p = project()
-        .file("Cargo.toml", &basic_manifest("foo", "0.0.0"))
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("build --timings").run();
-
-    let html = p.read_file("target/cargo-timings/cargo-timing.html");
-    assert!(!html.contains("peak_memory"));
-    assert!(!html.contains("Peak memory (RSS)"));
-}
-
 /// Peak memory is reported even for a unit whose compilation fails
 #[cfg(not(any(target_os = "solaris", target_os = "illumos")))] // `libc::wait4` is not available.
 #[cargo_test]
@@ -182,8 +165,7 @@ fn peak_memory_reported_on_failure() {
         .file("src/lib.rs", "this is not valid rust")
         .build();
 
-    p.cargo("build --timings -Zmem-stats")
-        .masquerade_as_nightly_cargo(&["mem-stats"])
+    p.cargo("build --timings")
         .with_status(101)
         .with_stderr_contains("[ERROR] could not compile `foo` [..]")
         .run();
```
