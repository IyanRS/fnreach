# Improved consistency between breaking and non-breaking updates

Related to #12425.

This is ensuring more consistent output messages between breaking and non-breaking updates, as well as better error messages, as we are now running the same `ops::update_lockfile` in either case. 

See how the the tests changed for examples. This becomes even more important after adding support for breaking precise updates in #14140, and this PR is necessary to unblock that PR. Here's why:

- Some of the duplicated existing precise tests with the unstable feature enabled are not passing without this PR. In other words, we would be changing the behaviour of the non-breaking precise update.

- Some invocations are silently finishing rather than reporting an error such as this:

```
[ERROR] package ID specification `incompatible@2.0.0` did not match any packages
Did you mean one of these?

  incompatible@0.3.1
```

- The output is generally not consistent with the non-breaking update. For example, without this PR the output changes like this:

```
-[UPDATING] incompatible v0.1.0 -> v0.2.0
-[NOTE] pass `--verbose` to see 1 unchanged dependencies behind latest
+[LOCKING] 1 package to latest compatible version
+[UPDATING] incompatible v0.1.0 -> v0.2.0 (latest: v0.2.1)
```

Requested as a separate PR [here](https://github.com/rust-lang/cargo/pull/14140#issuecomment-2226299518) and [here](https://github.com/rust-lang/cargo/pull/14140#discussion_r1676447754). 

This PR does not introduce an error message if there is nothing to update. Instead, it adds more output, as demonstrated by the test `update_breaking_specific_packages_that_wont_update`:

```
[LOCKING] 0 packages to latest compatible versions
[NOTE] pass `--verbose` to see 5 unchanged dependencies behind latest
```

Whether or not to throw an error is still an item on the TODO list [here](https://github.com/rust-lang/cargo/issues/12425#issuecomment-2186198258). 

<!-- homu-ignore:start -->
<!--
Thanks for submitting a pull request 🎉! Here are some tips for you:

* If this is your first contribution, read "Cargo Contribution Guide" first:
  https://doc.crates.io/contrib/
* Run `cargo fmt --all` to format your code changes.
* Small commits and pull requests are always preferable and easy to review.
* If your idea is large and needs feedback from the community, read how:
  https://doc.crates.io/contrib/process/#working-on-large-features
* Cargo takes care of compatibility. Read our design principles:
  https://doc.crates.io/contrib/design.html
* When changing help text of cargo commands, follow the steps to generate docs:
  https://github.com/rust-lang/cargo/tree/master/src/doc#building-the-man-pages
* If your PR is not finished, set it as "draft" PR or add "WIP" in its title.
* It's ok to use the CI resources to test your PR, but please don't abuse them.

### What does this PR try to resolve?

Explain the motivation behind this change.
A clear overview along with an in-depth explanation are helpful.

You can use `Fixes #<issue number>` to associate this PR to an existing issue.

### How should we test and review this PR?

Demonstrate how you test this change and guide reviewers through your PR.
With a smooth review process, a pull request usually gets reviewed quicker.

If you don't know how to write and run your tests, please read the guide:
https://doc.crates.io/contrib/tests

### Additional information

Other information you want to mention in this PR, such as prior arts,
future extensions, an unresolved problem, or a TODO list.
-->
<!-- homu-ignore:end -->

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/cargo_update/help/stdout.term.svg b/tests/testsuite/cargo_update/help/stdout.term.svg
index 1c3a49fe0..d4e1129df 100644
--- a/tests/testsuite/cargo_update/help/stdout.term.svg
+++ b/tests/testsuite/cargo_update/help/stdout.term.svg
@@ -1,4 +1,4 @@
-<svg width="827px" height="560px" xmlns="http://www.w3.org/2000/svg">
+<svg width="827px" height="542px" xmlns="http://www.w3.org/2000/svg">
   <style>
     .fg { fill: #AAAAAA }
     .bg { fill: #000000 }
@@ -36,49 +36,47 @@
 </tspan>
     <tspan x="10px" y="154px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--precise</tspan><tspan class="fg-cyan"> </tspan><tspan class="fg-cyan">&lt;PRECISE&gt;</tspan><tspan>        Update [SPEC] to exactly PRECISE</tspan>
 </tspan>
-    <tspan x="10px" y="172px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-b</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--breaking</tspan><tspan>                 Update [SPEC] to highest SemVer-breaking version (unstable)</tspan>
+    <tspan x="10px" y="172px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-v</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--verbose</tspan><tspan class="fg-cyan">...</tspan><tspan>               Use verbose output (-vv very verbose/build.rs output)</tspan>
 </tspan>
-    <tspan x="10px" y="190px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-v</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--verbose</tspan><tspan class="fg-cyan">...</tspan><tspan>               Use verbose output (-vv very verbose/build.rs output)</tspan>
+    <tspan x="10px" y="190px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-q</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--quiet</tspan><tspan>                    Do not print cargo log messages</tspan>
 </tspan>
-    <tspan x="10px" y="208px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-q</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--quiet</tspan><tspan>                    Do not print cargo log messages</tspan>
+    <tspan x="10px" y="208px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--color</tspan><tspan class="fg-cyan"> </tspan><tspan class="fg-cyan">&lt;WHEN&gt;</tspan><tspan>             Coloring [possible values: auto, always, never]</tspan>
 </tspan>
-    <tspan x="10px" y="226px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--color</tspan><tspan class="fg-cyan"> </tspan><tspan class="fg-cyan">&lt;WHEN&gt;</tspan><tspan>             Coloring [possible values: auto, always, never]</tspan>
+    <tspan x="10px" y="226px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--config</tspan><tspan class="fg-cyan"> </tspan><tspan class="fg-cyan">&lt;KEY=VALUE|PATH&gt;</tspan><tspan>  Override a configuration value</tspan>
 </tspan>
-    <tspan x="10px" y="244px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--config</tspan><tspan class="fg-cyan"> </tspan><tspan class="fg-cyan">&lt;KEY=VALUE|PATH&gt;</tspan><tspan>  Override a configuration value</tspan>
+    <tspan x="10px" y="244px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-Z</tspan><tspan class="fg-cyan"> </tspan><tspan class="fg-cyan">&lt;FLAG&gt;</tspan><tspan>                      Unstable (nightly-only) flags to Cargo, see 'cargo -Z help' for</tspan>
 </tspan>
-    <tspan x="10px" y="262px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-Z</tspan><tspan class="fg-cyan"> </tspan><tspan class="fg-cyan">&lt;FLAG&gt;</tspan><tspan>                      Unstable (nightly-only) flags to Cargo, see 'cargo -Z help' for</tspan>
+    <tspan x="10px" y="262px"><tspan>                                 details</tspan>
 </tspan>
-    <tspan x="10px" y="280px"><tspan>                                 details</tspan>
+    <tspan x="10px" y="280px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-h</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--help</tspan><tspan>                     Print help</tspan>
 </tspan>
-    <tspan x="10px" y="298px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-h</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--help</tspan><tspan>                     Print help</tspan>
+    <tspan x="10px" y="298px">
 </tspan>
-    <tspan x="10px" y="316px">
+    <tspan x="10px" y="316px"><tspan class="fg-bright-green bold">Package Selection:</tspan>
 </tspan>
-    <tspan x="10px" y="334px"><tspan class="fg-bright-green bold">Package Selection:</tspan>
+    <tspan x="10px" y="334px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-w</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--workspace</tspan><tspan>  Only update the workspace packages</tspan>
 </tspan>
-    <tspan x="10px" y="352px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-w</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--workspace</tspan><tspan>  Only update the workspace packages</tspan>
+    <tspan x="10px" y="352px"><tspan>  </tspan><tspan class="fg-cyan">[SPEC]...</tspan><tspan>        Package to update</tspan>
 </tspan>
-    <tspan x="10px" y="370px"><tspan>  </tspan><tspan class="fg-cyan">[SPEC]...</tspan><tspan>        Package to update</tspan>
+    <tspan x="10px" y="370px">
 </tspan>
-    <tspan x="10px" y="388px">
+    <tspan x="10px" y="388px"><tspan class="fg-bright-green bold">Manifest Options:</tspan>
 </tspan>
-    <tspan x="10px" y="406px"><tspan class="fg-bright-green bold">Manifest Options:</tspan>
+    <tspan x="10px" y="406px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-m</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--manifest-path</tspan><tspan class="fg-cyan"> </tspan><tspan class="fg-cyan">&lt;PATH&gt;</tspan><tspan>  Path to Cargo.toml</tspan>
 </tspan>
-    <tspan x="10px" y="424px"><tspan>  </tspan><tspan class="fg-bright-cyan bold">-m</tspan><tspan>, </tspan><tspan class="fg-bright-cyan bold">--manifest-path</tspan><tspan class="fg-cyan"> </tspan><tspan class="fg-cyan">&lt;PATH&gt;</tspan><tspan>  Path to Cargo.toml</tspan>
+    <tspan x="10px" y="424px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--ignore-rust-version</tspan><tspan>   Ignore `rust-version` specification in packages</tspan>
 </tspan>
-    <tspan x="10px" y="442px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--ignore-rust-version</tspan><tspan>   Ignore `rust-version` specification in packages</tspan>
+    <tspan x="10px" y="442px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--locked</tspan><tspan>                Assert that `Cargo.lock` will remain unchanged</tspan>
 </tspan>
-    <tspan x="10px" y="460px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--locked</tspan><tspan>                Assert that `Cargo.lock` will remain unchanged</tspan>
+    <tspan x="10px" y="460px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--offline</tspan><tspan>               Run without accessing the network</tspan>
 </tspan>
-    <tspan x="10px" y="478px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--offline</tspan><tspan>               Run without accessing the network</tspan>
+    <tspan x="10px" y="478px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--frozen</tspan><tspan>                Equivalent to specifying both --locked and --offline</tspan>
 </tspan>
-    <tspan x="10px" y="496px"><tspan>      </tspan><tspan class="fg-bright-cyan bold">--frozen</tspan><tspan>                Equivalent to specifying both --locked and --offline</tspan>
+    <tspan x="10px" y="496px">
 </tspan>
-    <tspan x="10px" y="514px">
+    <tspan x="10px" y="514px"><tspan>Run `</tspan><tspan class="fg-bright-cyan bold">cargo help update</tspan><tspan>` for more detailed information.</tspan>
 </tspan>
-    <tspan x="10px" y="532px"><tspan>Run `</tspan><tspan class="fg-bright-cyan bold">cargo help update</tspan><tspan>` for more detailed information.</tspan>
-</tspan>
-    <tspan x="10px" y="550px">
+    <tspan x="10px" y="532px">
 </tspan>
   </text>
 
diff --git a/tests/testsuite/update.rs b/tests/testsuite/update.rs
index e63ed2f36..c2af5a674 100644
--- a/tests/testsuite/update.rs
+++ b/tests/testsuite/update.rs
@@ -2,8 +2,7 @@
 
 use crate::prelude::*;
 use cargo_test_support::compare::assert_e2e;
-use cargo_test_support::registry::{self};
-use cargo_test_support::registry::{Dependency, Package};
+use cargo_test_support::registry::{self, Package};
 use cargo_test_support::{basic_lib_manifest, basic_manifest, git, project, str};
 
 #[cargo_test]
@@ -122,7 +121,6 @@ fn transitive_minor_update() {
 "#]])
         .run();
 }
-
 #[cargo_test]
 fn conservative() {
     Package::new("log", "0.1.0").publish();
@@ -2075,518 +2073,13 @@ fn update_with_missing_feature() {
 }
 
 #[cargo_test]
-fn update_breaking_unstable() {
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-                [package]
-                name  =  "foo"
-                version  =  "0.0.1"
-                edition  =  "2015"
-                authors  =  []
-            "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("update --breaking")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] the `--breaking` flag is unstable, pass `-Z unstable-options` to enable it
-See https://github.com/rust-lang/cargo/issues/12425 for more information about the `--breaking` flag.
-
-"#]])
-        .run();
-}
-
-#[cargo_test]
-fn update_breaking_dry_run() {
-    Package::new("incompatible", "1.0.0").publish();
-    Package::new("ws", "1.0.0").publish();
-
-    let root_manifest = r#"
-        # Check if formatting is preserved. Nothing here should change, due to dry-run.
-
-        [workspace]
-        members  =  ["foo"]
-
-        [workspace.dependencies]
-        ws  =  "1.0"  # Preserve formatting
-    "#;
-
-    let crate_manifest = r#"
-        # Check if formatting is preserved. Nothing here should change, due to dry-run.
-
-        [package]
-        name  =  "foo"
-        version  =  "0.0.1"
-        edition  =  "2015"
-        authors  =  []
-
-        [dependencies]
-        incompatible  =  "1.0"  # Preserve formatting
-        ws.workspace  =  true  # Preserve formatting
-    "#;
-
-    let p = project()
-        .file("Cargo.toml", root_manifest)
-        .file("foo/Cargo.toml", crate_manifest)
-        .file("foo/src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-    let lock_file = p.read_file("Cargo.lock");
-
-    Package::new("incompatible", "1.0.1").publish();
-    Package::new("ws", "1.0.1").publish();
-
-    Package::new("incompatible", "2.0.0").publish();
-    Package::new("ws", "2.0.0").publish();
-
-    p.cargo("update -Zunstable-options --dry-run --breaking")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `dummy-registry` index
-[UPGRADING] incompatible ^1.0 -> ^2.0
-[UPGRADING] ws ^1.0 -> ^2.0
-[LOCKING] 2 packages to highest compatible versions
-[UPDATING] incompatible v1.0.0 -> v2.0.0
-[UPDATING] ws v1.0.0 -> v2.0.0
-[WARNING] aborting update due to dry run
-
-"#]])
-        .run();
-
-    let root_manifest_after = p.read_file("Cargo.toml");
-    assert_e2e().eq(&root_manifest_after, root_manifest);
-
-    let crate_manifest_after = p.read_file("foo/Cargo.toml");
-    assert_e2e().eq(&crate_manifest_after, crate_manifest);
-
-    let lock_file_after = p.read_file("Cargo.lock");
-    assert_e2e().eq(&lock_file_after, lock_file);
-}
-
-#[cargo_test]
-fn update_breaking() {
-    registry::alt_init();
-    Package::new("compatible", "1.0.0").publish();
-    Package::new("incompatible", "1.0.0").publish();
-    Package::new("pinned", "1.0.0").publish();
-    Package::new("less-than", "1.0.0").publish();
-    Package::new("renamed-from", "1.0.0").publish();
-    Package::new("pre-release", "1.0.0").publish();
-    Package::new("yanked", "1.0.0").publish();
-    Package::new("ws", "1.0.0").publish();
-    Package::new("shared", "1.0.0").publish();
-    Package::new("multiple-locations", "1.0.0").publish();
-    Package::new("multiple-versions", "1.0.0").publish();
-    Package::new("multiple-versions", "2.0.0").publish();
-    Package::new("alternative-1", "1.0.0")
-        .alternative(true)
-        .publish();
-    Package::new("alternative-2", "1.0.0")
-        .alternative(true)
-        .publish();
-    Package::new("bar", "1.0.0").alternative(true).publish();
-    Package::new("multiple-registries", "1.0.0").publish();
-    Package::new("multiple-registries", "2.0.0")
-        .alternative(true)
-        .publish();
-    Package::new("multiple-source-types", "1.0.0").publish();
-    Package::new("platform-specific", "1.0.0").publish();
-    Package::new("dev", "1.0.0").publish();
-    Package::new("build", "1.0.0").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-                # Check if formatting is preserved
-
-                [workspace]
-                members  =  ["foo", "bar"]
-
-                [workspace.dependencies]
-                ws  =  "1.0"  # This line gets partially rewritten
-            "#,
-        )
-        .file(
-            "foo/Cargo.toml",
-            r#"
-                # Check if formatting is preserved
-
-                [package]
-                name  =  "foo"
-                version  =  "0.0.1"
-                edition  =  "2015"
-                authors  =  []
-
-                [dependencies]
-                compatible  =  "1.0"  # Comment
-                incompatible  =  "1.0"  # Comment
-                pinned  =  "=1.0"  # Comment
-                less-than  =  "<99.0"  # Comment
-                renamed-to  =  { package  =  "renamed-from", version  =  "1.0" }  # Comment
-                pre-release  =  "1.0"  # Comment
-                yanked  =  "1.0"  # Comment
-                ws.workspace  =  true  # Comment
-                shared  =  "1.0"  # Comment
-                multiple-locations  =  { path  =  "../multiple-locations", version  =  "1.0" }  # Comment
-                multiple-versions  =  "1.0"  # Comment
-                alternative-1  =  { registry  =  "alternative", version  =  "1.0" }  # Comment
-                multiple-registries  =  "1.0"  # Comment
-                bar  =  { path  =  "../bar", registry  =  "alternative", version  =  "1.0.0" }  # Comment
-                multiple-source-types  =  { path  =  "../multiple-source-types", version  =  "1.0.0" }  # Comment
-
-                [dependencies.alternative-2]  # Comment
-                version  =  "1.0"  # Comment
-                registry  =  "alternative"  # Comment
-
-                [target.'cfg(unix)'.dependencies]
-                platform-specific  =  "1.0"  # Comment
-
-                [dev-dependencies]
-                dev  =  "1.0"  # Comment
-
-                [build-dependencies]
-                build  =  "1.0"  # Comment
-            "#,
-        )
-        .file("foo/src/lib.rs", "")
-        .file(
-            "bar/Cargo.toml",
-            r#"
-                [package]
-                name = "bar"
-                version = "1.0.0"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                shared = "1.0"
-                multiple-versions = "2.0"
-                multiple-registries  =  { registry  =  "alternative", version  =  "2.0" }  # Comment
-                multiple-source-types  =  "1.0"  # Comment
-            "#,
-        )
-        .file("bar/src/lib.rs", "")
-        .file(
-            "multiple-locations/Cargo.toml",
-            r#"
-                [package]
-                name = "multiple-locations"
-                version = "1.0.0"
-                edition = "2015"
-                authors = []
-            "#,
-        )
-        .file("multiple-locations/src/lib.rs", "")
-        .file(
-            "multiple-source-types/Cargo.toml",
-            r#"
-                [package]
-                name = "multiple-source-types"
-                version = "1.0.0"
-                edition = "2015"
-                authors = []
-            "#,
-        )
-        .file("multiple-source-types/src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-
-    Package::new("compatible", "1.0.1").publish();
-    Package::new("incompatible", "1.0.1").publish();
-    Package::new("pinned", "1.0.1").publish();
-    Package::new("less-than", "1.0.1").publish();
-    Package::new("renamed-from", "1.0.1").publish();
-    Package::new("ws", "1.0.1").publish();
-    Package::new("multiple-locations", "1.0.1").publish();
-    Package::new("multiple-versions", "1.0.1").publish();
-    Package::new("multiple-versions", "2.0.1").publish();
-    Package::new("alternative-1", "1.0.1")
-        .alternative(true)
-        .publish();
-    Package::new("alternative-2", "1.0.1")
-        .alternative(true)
-        .publish();
-    Package::new("platform-specific", "1.0.1").publish();
-    Package::new("dev", "1.0.1").publish();
-    Package::new("build", "1.0.1").publish();
-
-    Package::new("incompatible", "2.0.0").publish();
-    Package::new("pinned", "2.0.0").publish();
-    Package::new("less-than", "2.0.0").publish();
-    Package::new("renamed-from", "2.0.0").publish();
-    Package::new("pre-release", "2.0.0-alpha").publish();
-    Package::new("yanked", "2.0.0").yanked(true).publish();
-    Package::new("ws", "2.0.0").publish();
-    Package::new("shared", "2.0.0").publish();
-    Package::new("multiple-locations", "2.0.0").publish();
-    Package::new("multiple-versions", "3.0.0").publish();
-    Package::new("alternative-1", "2.0.0")
-        .alternative(true)
-        .publish();
-    Package::new("alternative-2", "2.0.0")
-        .alternative(true)
-        .publish();
-    Package::new("bar", "2.0.0").alternative(true).publish();
-    Package::new("multiple-registries", "2.0.0").publish();
-    Package::new("multiple-registries", "3.0.0")
-        .alternative(true)
-        .publish();
-    Package::new("multiple-source-types", "2.0.0").publish();
-    Package::new("platform-specific", "2.0.0").publish();
-    Package::new("dev", "2.0.0").publish();
-    Package::new("build", "2.0.0").publish();
-
-    p.cargo("update -Zunstable-options --breaking")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `alternative` index
-[UPGRADING] multiple-registries ^2.0 -> ^3.0
-[UPDATING] `dummy-registry` index
-[UPGRADING] multiple-source-types ^1.0 -> ^2.0
-[UPGRADING] multiple-versions ^2.0 -> ^3.0
-[UPGRADING] shared ^1.0 -> ^2.0
-[UPGRADING] alternative-1 ^1.0 -> ^2.0
-[UPGRADING] alternative-2 ^1.0 -> ^2.0
-[UPGRADING] incompatible ^1.0 -> ^2.0
-[UPGRADING] multiple-registries ^1.0 -> ^2.0
-[UPGRADING] multiple-versions ^1.0 -> ^3.0
-[UPGRADING] ws ^1.0 -> ^2.0
-[UPGRADING] dev ^1.0 -> ^2.0
-[UPGRADING] build ^1.0 -> ^2.0
-[UPGRADING] platform-specific ^1.0 -> ^2.0
-[LOCKING] 12 packages to highest compatible versions
-[UPDATING] alternative-1 v1.0.0 (registry `alternative`) -> v2.0.0
-[UPDATING] alternative-2 v1.0.0 (registry `alternative`) -> v2.0.0
-[UPDATING] build v1.0.0 -> v2.0.0
-[UPDATING] dev v1.0.0 -> v2.0.0
-[UPDATING] incompatible v1.0.0 -> v2.0.0
-[UPDATING] multiple-registries v2.0.0 (registry `alternative`) -> v3.0.0
-[UPDATING] multiple-registries v1.0.0 -> v2.0.0
-[UPDATING] multiple-source-types v1.0.0 -> v2.0.0
-[ADDING] multiple-versions v3.0.0
-[UPDATING] platform-specific v1.0.0 -> v2.0.0
-[UPDATING] shared v1.0.0 -> v2.0.0
-[UPDATING] ws v1.0.0 -> v2.0.0
-
-"#]])
-        .run();
-
-    let root_manifest = p.read_file("Cargo.toml");
-    assert_e2e().eq(
-        &root_manifest,
-        str![[r#"
-
-                # Check if formatting is preserved
-
-                [workspace]
-                members  =  ["foo", "bar"]
-
-                [workspace.dependencies]
-                ws  =  "2.0"  # This line gets partially rewritten
-            "#]],
-    );
-
-    let foo_manifest = p.read_file("foo/Cargo.toml");
-
-    assert_e2e().eq(
-        &foo_manifest,
-        str![[r#"
-
-                # Check if formatting is preserved
-
-                [package]
-                name  =  "foo"
-                version  =  "0.0.1"
-                edition  =  "2015"
-                authors  =  []
-
-                [dependencies]
-                compatible  =  "1.0"  # Comment
-                incompatible  =  "2.0"  # Comment
-                pinned  =  "=1.0"  # Comment
-                less-than  =  "<99.0"  # Comment
-                renamed-to  =  { package  =  "renamed-from", version  =  "1.0" }  # Comment
-                pre-release  =  "1.0"  # Comment
-                yanked  =  "1.0"  # Comment
-                ws.workspace  =  true  # Comment
-                shared  =  "2.0"  # Comment
-                multiple-locations  =  { path  =  "../multiple-locations", version  =  "1.0" }  # Comment
-                multiple-versions  =  "3.0"  # Comment
-                alternative-1  =  { registry  =  "alternative", version  =  "2.0" }  # Comment
-                multiple-registries  =  "2.0"  # Comment
-                bar  =  { path  =  "../bar", registry  =  "alternative", version  =  "1.0.0" }  # Comment
-                multiple-source-types  =  { path  =  "../multiple-source-types", version  =  "1.0.0" }  # Comment
-
-                [dependencies.alternative-2]  # Comment
-                version  =  "2.0"  # Comment
-                registry  =  "alternative"  # Comment
-
-                [target.'cfg(unix)'.dependencies]
-                platform-specific  =  "2.0"  # Comment
-
-                [dev-dependencies]
-                dev  =  "2.0"  # Comment
-
-                [build-dependencies]
-                build  =  "2.0"  # Comment
-            "#]],
-    );
-
-    let bar_manifest = p.read_file("bar/Cargo.toml");
-
-    assert_e2e().eq(
-        &bar_manifest,
-        str![[r#"
-
-                [package]
-                name = "bar"
-                version = "1.0.0"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                shared = "2.0"
-                multiple-versions = "3.0"
-                multiple-registries  =  { registry  =  "alternative", version  =  "3.0" }  # Comment
-                multiple-source-types  =  "2.0"  # Comment
-            "#]],
-    );
-
-    p.cargo("update")
-        .with_stderr_data(str![[r#"
-[UPDATING] `alternative` index
-[UPDATING] `dummy-registry` index
-[LOCKING] 4 packages to highest compatible versions
-[UPDATING] compatible v1.0.0 -> v1.0.1
-[UPDATING] less-than v1.0.0 -> v2.0.0
-[UPDATING] pinned v1.0.0 -> v1.0.1 (available: v2.0.0)
-[UPDATING] renamed-from v1.0.0 -> v1.0.1 (available: v2.0.0)
-
-"#]])
-        .run();
-}
-
-#[cargo_test]
-fn update_breaking_specific_packages() {
-    Package::new("just-foo", "1.0.0")
-        .add_dep(Dependency::new("transitive-compatible", "1.0.0").build())
-        .add_dep(Dependency::new("transitive-incompatible", "1.0.0").build())
-        .publish();
-    Package::new("just-bar", "1.0.0").publish();
-    Package::new("shared", "1.0.0").publish();
-    Package::new("ws", "1.0.0").publish();
-    Package::new("transitive-compatible", "1.0.0").publish();
-    Package::new("transitive-incompatible", "1.0.0").publish();
+fn prefixed_v_in_version() {
+    Package::new("bar", "1.0.0").publish();
 
     let p = project()
         .file(
             "Cargo.toml",
             r#"
-                [workspace]
-                members = ["foo", "bar"]
-
-                [workspace.dependencies]
-                ws = "1.0"
-            "#,
-        )
-        .file(
-            "foo/Cargo.toml",
-            r#"
-                [package]
-                name = "foo"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                just-foo = "1.0"
-                shared = "1.0"
-                ws.workspace = true
-            "#,
-        )
-        .file("foo/src/lib.rs", "")
-        .file(
-            "bar/Cargo.toml",
-            r#"
-                [package]
-                name = "bar"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                just-bar = "1.0"
-                shared = "1.0"
-                ws.workspace = true
-            "#,
-        )
-        .file("bar/src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-
-    Package::new("just-foo", "1.0.1")
-        .add_dep(Dependency::new("transitive-compatible", "1.0.0").build())
-        .add_dep(Dependency::new("transitive-incompatible", "1.0.0").build())
-        .publish();
-    Package::new("just-bar", "1.0.1").publish();
-    Package::new("shared", "1.0.1").publish();
-    Package::new("ws", "1.0.1").publish();
-    Package::new("transitive-compatible", "1.0.1").publish();
-    Package::new("transitive-incompatible", "1.0.1").publish();
-
-    Package::new("just-foo", "2.0.0")
-        // Upgrading just-foo implies accepting an update of transitive-compatible.
-        .add_dep(Dependency::new("transitive-compatible", "1.0.1").build())
-        // Upgrading just-foo implies accepting a major update of transitive-incompatible.
-        .add_dep(Dependency::new("transitive-incompatible", "2.0.0").build())
-        .publish();
-    Package::new("just-bar", "2.0.0").publish();
-    Package::new("shared", "2.0.0").publish();
-    Package::new("ws", "2.0.0").publish();
-    Package::new("transitive-incompatible", "2.0.0").publish();
-
-    p.cargo("update -Zunstable-options --breaking just-foo shared ws")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `dummy-registry` index
-[UPGRADING] shared ^1.0 -> ^2.0
-[UPGRADING] ws ^1.0 -> ^2.0
-[UPGRADING] just-foo ^1.0 -> ^2.0
-[LOCKING] 5 packages to highest compatible versions
-[UPDATING] just-foo v1.0.0 -> v2.0.0
-[UPDATING] shared v1.0.0 -> v2.0.0
-[UPDATING] transitive-compatible v1.0.0 -> v1.0.1
-[UPDATING] transitive-incompatible v1.0.0 -> v2.0.0
-[UPDATING] ws v1.0.0 -> v2.0.0
-
-"#]])
-        .run();
-}
-
-#[cargo_test]
-fn update_breaking_specific_packages_that_wont_update() {
-    Package::new("compatible", "1.0.0").publish();
-    Package::new("renamed-from", "1.0.0").publish();
-    Package::new("non-semver", "1.0.0").publish();
-    Package::new("bar", "1.0.0")
-        .add_dep(Dependency::new("transitive-compatible", "1.0.0").build())
-        .add_dep(Dependency::new("transitive-incompatible", "1.0.0").build())
-        .publish();
-    Package::new("transitive-compatible", "1.0.0").publish();
-    Package::new("transitive-incompatible", "1.0.0").publish();
-
-    let crate_manifest = r#"
-        # Check if formatting is preserved
-
         [package]
         name  =  "foo"
         version  =  "0.0.1"
@@ -2594,667 +2087,21 @@ fn update_breaking_specific_packages_that_wont_update() {
         authors  =  []
 
         [dependencies]
-        compatible  =  "1.0"  # Comment
-        renamed-to  =  { package  =  "renamed-from", version  =  "1.0" }  # Comment
-        non-semver  =  "~1.0"  # Comment
-        bar  =  "1.0"  # Comment
-    "#;
-
-    let p = project()
-        .file("Cargo.toml", crate_manifest)
+        bar = "1.0.0"
+    "#,
+        )
         .file("src/lib.rs", "")
         .build();
 
     p.cargo("generate-lockfile").run();
-    let lock_file = p.read_file("Cargo.lock");
-
-    Package::new("compatible", "1.0.1").publish();
-    Package::new("renamed-from", "1.0.1").publish();
-    Package::new("non-semver", "1.0.1").publish();
-    Package::new("transitive-compatible", "1.0.1").publish();
-    Package::new("transitive-incompatible", "1.0.1").publish();
-
-    Package::new("renamed-from", "2.0.0").publish();
-    Package::new("non-semver", "2.0.0").publish();
-    Package::new("transitive-incompatible", "2.0.0").publish();
-
-    // Test that transitive dependencies produce helpful errors
-    p.cargo("update -Zunstable-options --breaking transitive-compatible transitive-incompatible")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] package ID specifications did not match any direct dependencies that could be upgraded
-  transitive-compatible
-  transitive-incompatible
-[NOTE] `transitive-compatible` exists as a transitive dependency but those are not available for upgrading through `--breaking`
-[NOTE] `transitive-incompatible` exists as a transitive dependency but those are not available for upgrading through `--breaking`
 
-"#]])
-        .run();
-
-    // Test that renamed, non-semver, no-breaking-update dependencies produce errors
-    p.cargo("update -Zunstable-options --breaking compatible renamed-from non-semver")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
+    Package::new("bar", "1.0.1").publish();
+    p.cargo("update bar --precise v1.0.1")
         .with_status(101)
         .with_stderr_data(str![[r#"
-[UPDATING] `dummy-registry` index
-[ERROR] package ID specifications did not match any direct dependencies that could be upgraded
-  compatible
-  renamed-from
-  non-semver
-
-"#]])
-        .run();
-
-    let crate_manifest_after = p.read_file("Cargo.toml");
-    assert_e2e().eq(&crate_manifest_after, crate_manifest);
-
-    let lock_file_after = p.read_file("Cargo.lock");
-    assert_e2e().eq(&lock_file_after, lock_file);
-
-    p.cargo(
-        "update compatible renamed-from non-semver transitive-compatible transitive-incompatible",
-    )
-    .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[LOCKING] 5 packages to highest compatible versions
-[UPDATING] compatible v1.0.0 -> v1.0.1
-[UPDATING] non-semver v1.0.0 -> v1.0.1 (available: v2.0.0)
-[UPDATING] renamed-from v1.0.0 -> v1.0.1 (available: v2.0.0)
-[UPDATING] transitive-compatible v1.0.0 -> v1.0.1
-[UPDATING] transitive-incompatible v1.0.0 -> v1.0.1
-
-"#]])
-    .run();
-}
-
-#[cargo_test]
-fn update_breaking_without_lock_file() {
-    Package::new("compatible", "1.0.0").publish();
-    Package::new("incompatible", "1.0.0").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-            [package]
-            name  =  "foo"
-            version  =  "0.0.1"
-            edition  =  "2015"
-            authors  =  []
-
-            [dependencies]
-            compatible  =  "1.0"  # Comment
-            incompatible  =  "1.0"  # Comment
-        "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    Package::new("compatible", "1.0.1").publish();
-    Package::new("incompatible", "1.0.1").publish();
-
-    Package::new("incompatible", "2.0.0").publish();
-
-    p.cargo("update -Zunstable-options --breaking")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[UPGRADING] incompatible ^1.0 -> ^2.0
-[LOCKING] 2 packages to highest compatible versions
-
-"#]])
-        .run();
-}
-
-#[cargo_test]
-fn update_breaking_spec_version() {
-    Package::new("compatible", "1.0.0").publish();
-    Package::new("incompatible", "1.0.0").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-            [package]
-            name  =  "foo"
-            version  =  "0.0.1"
-            edition  =  "2015"
-            authors  =  []
-
-            [dependencies]
-            compatible  =  "1.0"  # Comment
-            incompatible  =  "1.0"  # Comment
-        "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
+[ERROR] the version provided, `v1.0.1` is not a valid SemVer version
 
-    Package::new("compatible", "1.0.1").publish();
-    Package::new("incompatible", "1.0.1").publish();
-
-    Package::new("incompatible", "2.0.0").publish();
-
-    // Invalid spec
-    p.cargo("update -Zunstable-options --breaking incompatible@foo")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] invalid package ID specification: `incompatible@foo`
-
-Caused by:
-  expected a version like "1.32"
-
-"#]])
-        .run();
-
-    // Spec version not matching our current dependencies
-    p.cargo("update -Zunstable-options --breaking incompatible@2.0.0")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  incompatible@2.0.0
-
-"#]])
-        .run();
-
-    // Spec source not matching our current dependencies
-    p.cargo("update -Zunstable-options --breaking https://alternative.com#incompatible@1.0.0")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  https://alternative.com/#incompatible@1.0.0
-
-"#]])
-        .run();
-
-    // Accepted spec
-    p.cargo("update -Zunstable-options --breaking incompatible@1.0.0")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[UPGRADING] incompatible ^1.0 -> ^2.0
-[LOCKING] 1 package to highest compatible version
-[UPDATING] incompatible v1.0.0 -> v2.0.0
-
-"#]])
-        .run();
-
-    // Accepted spec, full format
-    Package::new("incompatible", "3.0.0").publish();
-    p.cargo("update -Zunstable-options --breaking https://github.com/rust-lang/crates.io-index#incompatible@2.0.0")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[UPGRADING] incompatible ^2.0 -> ^3.0
-[LOCKING] 1 package to highest compatible version
-[UPDATING] incompatible v2.0.0 -> v3.0.0
-
-"#]])
-        .run();
-
-    // Spec matches a dependency that will not be upgraded
-    p.cargo("update -Zunstable-options --breaking compatible@1.0.0")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  compatible@1.0.0
-
-"#]])
-        .run();
-
-    // Non-existing versions
-    p.cargo("update -Zunstable-options --breaking incompatible@9.0.0")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  incompatible@9.0.0
-
-"#]])
-        .run();
-
-    p.cargo("update -Zunstable-options --breaking compatible@9.0.0")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  compatible@9.0.0
-
-"#]])
-        .run();
-}
-
-#[cargo_test]
-fn update_breaking_spec_version_transitive() {
-    Package::new("dep", "1.0.0").publish();
-    Package::new("dep", "1.1.0").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-                [package]
-                name  =  "foo"
-                version  =  "0.0.1"
-                edition  =  "2015"
-                authors  =  []
-
-                [dependencies]
-                dep  =  "1.0"
-                bar = { path = "bar", version = "0.0.1" }
-            "#,
-        )
-        .file("src/lib.rs", "")
-        .file(
-            "bar/Cargo.toml",
-            r#"
-                [package]
-                name  =  "bar"
-                version  =  "0.0.1"
-                edition  =  "2015"
-                authors  =  []
-
-                [dependencies]
-                dep  =  "1.1"
-            "#,
-        )
-        .file("bar/src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-
-    Package::new("dep", "1.1.1").publish();
-    Package::new("dep", "2.0.0").publish();
-
-    // Will upgrade the direct dependency
-    p.cargo("update -Zunstable-options --breaking dep@1.0")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[UPGRADING] dep ^1.0 -> ^2.0
-[LOCKING] 1 package to highest compatible version
-[ADDING] dep v2.0.0
-
-"#]])
-        .run();
-
-    // But not the transitive one, because bar is not a workspace member
-    p.cargo("update -Zunstable-options --breaking dep@1.1")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  dep@1.1
-
-"#]])
-        .run();
-
-    // A non-breaking update is different, as it will update transitive dependencies
-    p.cargo("update dep@1.1")
-        .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[LOCKING] 1 package to highest compatible version
-[UPDATING] dep v1.1.0 -> v1.1.1
-
-"#]])
-        .run();
-}
-
-#[cargo_test]
-fn update_breaking_mixed_compatibility() {
-    Package::new("mixed-compatibility", "1.0.0").publish();
-    Package::new("mixed-compatibility", "2.0.0").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-                [workspace]
-                members = ["foo", "bar"]
-            "#,
-        )
-        .file(
-            "foo/Cargo.toml",
-            r#"
-                [package]
-                name = "foo"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                mixed-compatibility = "1.0"
-            "#,
-        )
-        .file("foo/src/lib.rs", "")
-        .file(
-            "bar/Cargo.toml",
-            r#"
-                [package]
-                name = "bar"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                mixed-compatibility = "2.0"
-            "#,
-        )
-        .file("bar/src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-
-    Package::new("mixed-compatibility", "2.0.1").publish();
-
-    p.cargo("update -Zunstable-options --breaking")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[UPGRADING] mixed-compatibility ^1.0 -> ^2.0
-[LOCKING] 1 package to highest compatible version
-[ADDING] mixed-compatibility v2.0.1
-
-"#]])
-        .run();
-}
-
-#[cargo_test]
-fn update_breaking_mixed_pinning_renaming() {
-    Package::new("mixed-pinned", "1.0.0").publish();
-    Package::new("mixed-ws-pinned", "1.0.0").publish();
-    Package::new("renamed-from", "1.0.0").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-                [workspace]
-                members = ["pinned", "unpinned", "mixed"]
-
-                [workspace.dependencies]
-                mixed-ws-pinned = "=1.0"
-            "#,
-        )
-        .file(
-            "pinned/Cargo.toml",
-            r#"
-                [package]
-                name = "pinned"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                mixed-pinned = "=1.0"
-                mixed-ws-pinned.workspace = true
-                renamed-to = { package = "renamed-from", version = "1.0" }
-            "#,
-        )
-        .file("pinned/src/lib.rs", "")
-        .file(
-            "unpinned/Cargo.toml",
-            r#"
-                [package]
-                name = "unpinned"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                mixed-pinned = "1.0"
-                mixed-ws-pinned = "1.0"
-                renamed-from = "1.0"
-            "#,
-        )
-        .file("unpinned/src/lib.rs", "")
-        .file(
-            "mixed/Cargo.toml",
-            r#"
-                [package]
-                name = "mixed"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [target.'cfg(windows)'.dependencies]
-                mixed-pinned = "1.0"
-
-                [target.'cfg(unix)'.dependencies]
-                mixed-pinned = "=1.0"
-            "#,
-        )
-        .file("mixed/src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-
-    Package::new("mixed-pinned", "2.0.0").publish();
-    Package::new("mixed-ws-pinned", "2.0.0").publish();
-    Package::new("renamed-from", "2.0.0").publish();
-
-    p.cargo("update -Zunstable-options --breaking")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `[..]` index
-[UPGRADING] mixed-pinned ^1.0 -> ^2.0
-[UPGRADING] mixed-ws-pinned ^1.0 -> ^2.0
-[UPGRADING] renamed-from ^1.0 -> ^2.0
-[LOCKING] 3 packages to highest compatible versions
-[ADDING] mixed-pinned v2.0.0
-[ADDING] mixed-ws-pinned v2.0.0
-[ADDING] renamed-from v2.0.0
-
-"#]])
-        .run();
-
-    let root_manifest = p.read_file("Cargo.toml");
-    assert_e2e().eq(
-        &root_manifest,
-        str![[r#"
-
-                [workspace]
-                members = ["pinned", "unpinned", "mixed"]
-
-                [workspace.dependencies]
-                mixed-ws-pinned = "=1.0"
-            "#]],
-    );
-
-    let pinned_manifest = p.read_file("pinned/Cargo.toml");
-    assert_e2e().eq(
-        &pinned_manifest,
-        str![[r#"
-
-                [package]
-                name = "pinned"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                mixed-pinned = "=1.0"
-                mixed-ws-pinned.workspace = true
-                renamed-to = { package = "renamed-from", version = "1.0" }
-            "#]],
-    );
-
-    let unpinned_manifest = p.read_file("unpinned/Cargo.toml");
-    assert_e2e().eq(
-        &unpinned_manifest,
-        str![[r#"
-
-                [package]
-                name = "unpinned"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                mixed-pinned = "2.0"
-                mixed-ws-pinned = "2.0"
-                renamed-from = "2.0"
-            "#]],
-    );
-
-    let mixed_manifest = p.read_file("mixed/Cargo.toml");
-    assert_e2e().eq(
-        &mixed_manifest,
-        str![[r#"
-
-                [package]
-                name = "mixed"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [target.'cfg(windows)'.dependencies]
-                mixed-pinned = "2.0"
-
-                [target.'cfg(unix)'.dependencies]
-                mixed-pinned = "=1.0"
-            "#]],
-    );
-}
-
-#[cargo_test]
-fn update_breaking_pre_release_downgrade() {
-    Package::new("bar", "2.0.0-beta.21").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-        [package]
-        name  =  "foo"
-        version  =  "0.0.1"
-        edition  =  "2015"
-        authors  =  []
-
-        [dependencies]
-        bar = "2.0.0-beta.21"
-    "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-
-    // The purpose of this test is
-    // to demonstrate that `update --breaking` will not try to downgrade to the latest stable version (1.7.0),
-    // but will error because the dependency uses an exact version (not caret).
-    Package::new("bar", "1.7.0").publish();
-    p.cargo("update -Zunstable-options --breaking bar")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[UPDATING] `dummy-registry` index
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  bar
-
-"#]])
-        .run();
-}
-
-#[cargo_test]
-fn update_breaking_pre_release_upgrade() {
-    Package::new("bar", "2.0.0-beta.21").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-        [package]
-        name  =  "foo"
-        version  =  "0.0.1"
-        edition  =  "2015"
-        authors  =  []
-
-        [dependencies]
-        bar = "2.0.0-beta.21"
-    "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-
-    // `2.0.0-beta.21` cannot be upgraded with --breaking because it uses an exact version (not caret)
-    Package::new("bar", "2.0.0-beta.22").publish();
-    p.cargo("update -Zunstable-options --breaking bar")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[UPDATING] `dummy-registry` index
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  bar
-
-"#]])
-        .run();
-    // `2.0.0-beta.21` cannot be upgraded to `2.0.0` with --breaking because it uses an exact version (not caret)
-    Package::new("bar", "2.0.0").publish();
-    p.cargo("update -Zunstable-options --breaking bar")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[UPDATING] `dummy-registry` index
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  bar
-
-"#]])
-        .run();
-
-    Package::new("bar", "3.0.0").publish();
-    p.cargo("update -Zunstable-options --breaking bar")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `dummy-registry` index
-[UPGRADING] bar ^2.0.0-beta.21 -> ^3.0.0
-[LOCKING] 1 package to highest compatible version
-[UPDATING] bar v2.0.0-beta.21 -> v3.0.0
-
-"#]])
-        .run();
-}
-
-#[cargo_test]
-fn prefixed_v_in_version() {
-    Package::new("bar", "1.0.0").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-        [package]
-        name  =  "foo"
-        version  =  "0.0.1"
-        edition  =  "2015"
-        authors  =  []
-
-        [dependencies]
-        bar = "1.0.0"
-    "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-
-    Package::new("bar", "1.0.1").publish();
-    p.cargo("update bar --precise v1.0.1")
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] the version provided, `v1.0.1` is not a valid SemVer version
-
-[HELP] try changing the version to `1.0.1`
+[HELP] try changing the version to `1.0.1`
 
 Caused by:
   unexpected character 'v' while parsing major version number
@@ -3262,95 +2109,3 @@ Caused by:
 "#]])
         .run();
 }
-
-#[cargo_test]
-fn update_breaking_missing_package_error() {
-    Package::new("bar", "1.0.0").publish();
-    Package::new("transitive", "1.0.0").publish();
-
-    let p = project()
-        .file(
-            "Cargo.toml",
-            r#"
-                [package]
-                name = "foo"
-                version = "0.0.1"
-                edition = "2015"
-                authors = []
-
-                [dependencies]
-                bar = "1.0"
-            "#,
-        )
-        .file("src/lib.rs", "")
-        .build();
-
-    p.cargo("generate-lockfile").run();
-
-    Package::new("bar", "2.0.0")
-        .add_dep(Dependency::new("transitive", "1.0.0").build())
-        .publish();
-
-    // Non-existent package reports an error
-    p.cargo("update -Zunstable-options --breaking no_such_crate")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  no_such_crate
-
-"#]])
-        .run();
-
-    // Valid package processes, invalid package reports error
-    p.cargo("update -Zunstable-options --breaking bar no_such_crate")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[UPDATING] `dummy-registry` index
-[UPGRADING] bar ^1.0 -> ^2.0
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  no_such_crate
-
-"#]])
-        .run();
-
-    // Successfully upgrade bar to add transitive to lockfile
-    p.cargo("update -Zunstable-options --breaking bar")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_stderr_data(str![[r#"
-[UPDATING] `dummy-registry` index
-[UPGRADING] bar ^1.0 -> ^2.0
-[LOCKING] 2 packages to highest compatible versions
-[UPDATING] bar v1.0.0 -> v2.0.0
-[ADDING] transitive v1.0.0
-
-"#]])
-        .run();
-
-    // Transitive dependency reports helpful error
-    p.cargo("update -Zunstable-options --breaking transitive")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] package ID specification did not match any direct dependencies that could be upgraded
-  transitive
-[NOTE] `transitive` exists as a transitive dependency but those are not available for upgrading through `--breaking`
-
-"#]])
-        .run();
-
-    // Multiple error types reported together
-    p.cargo("update -Zunstable-options --breaking no_such_crate transitive another_missing")
-        .masquerade_as_nightly_cargo(&["update-breaking"])
-        .with_status(101)
-        .with_stderr_data(str![[r#"
-[ERROR] package ID specifications did not match any direct dependencies that could be upgraded
-  no_such_crate
-  transitive
-  another_missing
-[NOTE] `transitive` exists as a transitive dependency but those are not available for upgrading through `--breaking`
-
-"#]])
-        .run();
-}
```
