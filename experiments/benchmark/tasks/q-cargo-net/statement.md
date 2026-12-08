# Which functions can use the network?

For each function below, answer whether calling it can do network I/O.

Network I/O means opening a connection or transferring data over a socket: any `std::net` socket (localhost counts), an HTTP transfer with `curl` (`Easy::perform`, `Easy2::perform`, `Multi::perform`), a git fetch with `git2` (`Remote::fetch`) or `gix` (connecting to a remote, receiving a pack), or a call of a `crates_io::Registry` API method. Only creating a client, handle or request without transferring anything does not count.

Functions (paths are relative to the `cargo` crate, `src/`):

- `ops::cargo_clean::clean` (src/ops/cargo_clean.rs)
- `ops::cargo_metadata::output_metadata` (src/ops/cargo_metadata.rs)
- `ops::registry::cargo_login::registry_login` (src/ops/registry/cargo_login.rs)
- `ops::cargo_fix::fix_exec_rustc` (src/ops/cargo_fix/mod.rs)
- `ops::cargo_tree::build_and_print` (src/ops/cargo_tree/mod.rs)
- `ops::cargo_update::print_lockfile_changes` (src/ops/cargo_update.rs)
- `ops::registry::cargo_logout::registry_logout` (src/ops/registry/cargo_logout.rs)
- `ops::cargo_new::new` (src/ops/cargo_new.rs)
- `ops::cargo_pkgid::pkgid` (src/ops/cargo_pkgid.rs)
- `ops::cargo_tree::graph::build` (src/ops/cargo_tree/graph.rs)
- `ops::resolve::get_resolved_packages` (src/ops/resolve.rs)
- `ops::cargo_install::install_list` (src/ops/cargo_install.rs)

Rules:
- "Can" means: there is some input, configuration, command line or environment for which it happens.
- Follow calls transitively: a function counts if anything it calls does it, including through trait objects, generics and closures it passes on.
- Count code in this repository (the `cargo` crate under `src/` and the helper crates under `crates/` and `credential/`). Do not look for network calls inside third-party libraries beyond the calls named above.
- Count only what the `cargo` process itself does, not what a child process it starts might do.
- Consider every target platform: code under `#[cfg(windows)]`, `#[cfg(unix)]` and so on counts.
- Ignore test-only code (`#[cfg(test)]`, `tests/`).

You do not need to change any code. When you are done, end your final reply with a fenced JSON block that maps each function, written exactly as listed, to `true` or `false`, for example:

```json
{"ops::cargo_clean::clean": true, "ops::cargo_metadata::output_metadata": true, ...}
```
