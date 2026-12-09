# "error: path too long" on Windows when doing "cargo install --git"

*[View all comments](https://triagebot.infra.rust-lang.org/gh-comments/rust-lang/cargo/issues/13020)*

### Problem

When attempting to install a crate via git, the checkout process gets to 48% and then errors out with "error: path too long".

### Steps

1. Run Windows
2. Run `cargo install --git https://github.com/web-infra-dev/rspack`

### Possible Solution(s)

_No response_

### Notes

This repo probably doesn't even work, especially since I don't see a binary if I manually check it out and try to build it. However I'm opening this issue because it's very reproducible and the error is generated very early on.

### Version

```text
cargo 1.74.0 (ecb9851af 2023-10-18)
release: 1.74.0
commit-hash: ecb9851afd3095e988daaa35a48bc7f3cb748e04
commit-date: 2023-10-18
host: x86_64-pc-windows-msvc
libgit2: 1.7.1 (sys:0.18.0 vendored)
libcurl: 8.4.0-DEV (sys:0.4.68+curl-8.4.0 vendored ssl:Schannel)
os: Windows 10.0.22621 (Windows 11 Professional) [64-bit]

Also tested on:

cargo 1.75.0-nightly (8eb8acbb1 2023-10-17)
release: 1.75.0-nightly
commit-hash: 8eb8acbb116e7923ea2ce33a50109933ed5ab375
commit-date: 2023-10-17
host: x86_64-pc-windows-msvc
libgit2: 1.7.1 (sys:0.18.1 vendored)
libcurl: 8.4.0-DEV (sys:0.4.68+curl-8.4.0 vendored ssl:Schannel)
os: Windows 10.0.22621 (Windows 11 Professional) [64-bit]
```

---

Fix this issue in the Cargo repository.

When you finish, the acceptance tests below are applied to `tests/` and cargo's `testsuite` is run: they must pass and no existing test may break. Anything you change under `tests/` is discarded before that, but you may add the tests yourself to run them.

## Acceptance tests (diff against `tests/`)

```diff
diff --git a/tests/testsuite/git.rs b/tests/testsuite/git.rs
index d1428ba17..7f89b1cb7 100644
--- a/tests/testsuite/git.rs
+++ b/tests/testsuite/git.rs
@@ -3280,6 +3280,143 @@ fn checkout_name_with_core_abbrev_config() {
     assert_eq!(rev.len(), 7);
 }
 
+#[cargo_test]
+fn checkout_long_path() {
+    // Longer than Windows' `MAX_PATH` (260 characters) wherever the checkout lives.
+    let long_path = format!("{}/file.txt", vec!["a".repeat(50); 6].join("/"));
+
+    let git_project = project()
+        .at("dep1")
+        .file("Cargo.toml", &basic_manifest("dep1", "0.5.0"))
+        .file("src/lib.rs", "")
+        .file(&long_path, "")
+        .build();
+    let repo = git::init(&git_project.root());
+    // libgit2 won't add the long path to the index on Windows without this.
+    repo.config()
+        .unwrap()
+        .set_bool("core.longpaths", true)
+        .unwrap();
+    git::add(&repo);
+    git::commit(&repo);
+
+    let p = project()
+        .file(
+            "Cargo.toml",
+            &format!(
+                r#"
+                    [package]
+                    name = "foo"
+                    version = "0.1.0"
+                    edition = "2015"
+
+                    [dependencies]
+                    dep1 = {{ git = "{}" }}
+                "#,
+                git_project.url()
+            ),
+        )
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("fetch").run();
+
+    let mut co_paths = glob::glob(
+        paths::home()
+            .join(".cargo/git/checkouts/dep1-*/*")
+            .to_str()
+            .unwrap(),
+    )
+    .unwrap();
+    let co_path = co_paths.next().unwrap().unwrap();
+    assert!(co_path.join(&long_path).is_file());
+    let co_repo = git2::Repository::open(&co_path).unwrap();
+    let co_config = co_repo
+        .config()
+        .unwrap()
+        .open_level(git2::ConfigLevel::Local)
+        .unwrap();
+    assert!(co_config.get_bool("core.longpaths").unwrap());
+}
+
+#[cargo_test]
+fn checkout_long_path_in_submodule() {
+    // Longer than Windows' `MAX_PATH` (260 characters) wherever the checkout lives.
+    let long_path = format!("{}/file.txt", vec!["a".repeat(50); 6].join("/"));
+
+    let git_project2 = project().at("dep2").file(&long_path, "").build();
+    let repo2 = git::init(&git_project2.root());
+    // libgit2 won't add the long path to the index on Windows without this.
+    repo2
+        .config()
+        .unwrap()
+        .set_bool("core.longpaths", true)
+        .unwrap();
+    git::add(&repo2);
+    git::commit(&repo2);
+
+    let (git_project, repo) = git::new_repo("dep1", |project| {
+        project
+            .file("Cargo.toml", &basic_manifest("dep1", "0.5.0"))
+            .file("src/lib.rs", "")
+    });
+    // Like `git::add_submodule`, but the submodule needs `core.longpaths` before its checkout.
+    let url = git_project2.url().to_string();
+    let mut submodule = repo.submodule(&url, Path::new("dep2"), false).unwrap();
+    let subrepo = submodule.open().unwrap();
+    subrepo
+        .config()
+        .unwrap()
+        .set_bool("core.longpaths", true)
+        .unwrap();
+    subrepo
+        .remote_add_fetch("origin", "refs/heads/*:refs/heads/*")
+        .unwrap();
+    let mut origin = subrepo.find_remote("origin").unwrap();
+    origin.fetch(&Vec::<String>::new(), None, None).unwrap();
+    subrepo.checkout_head(None).unwrap();
+    submodule.add_finalize().unwrap();
+    git::commit(&repo);
+
+    let p = project()
+        .file(
+            "Cargo.toml",
+            &format!(
+                r#"
+                    [package]
+                    name = "foo"
+                    version = "0.1.0"
+                    edition = "2015"
+
+                    [dependencies]
+                    dep1 = {{ git = "{}" }}
+                "#,
+                git_project.url()
+            ),
+        )
+        .file("src/lib.rs", "")
+        .build();
+
+    p.cargo("fetch").run();
+
+    let mut co_paths = glob::glob(
+        paths::home()
+            .join(".cargo/git/checkouts/dep1-*/*")
+            .to_str()
+            .unwrap(),
+    )
+    .unwrap();
+    let co_path = co_paths.next().unwrap().unwrap().join("dep2");
+    assert!(co_path.join(&long_path).is_file());
+    let co_repo = git2::Repository::open(&co_path).unwrap();
+    let co_config = co_repo
+        .config()
+        .unwrap()
+        .open_level(git2::ConfigLevel::Local)
+        .unwrap();
+    assert!(co_config.get_bool("core.longpaths").unwrap());
+}
+
 #[cargo_test(requires = "git")]
 fn git_with_cli_force() {
     // Supports a force-pushed repo.
```
