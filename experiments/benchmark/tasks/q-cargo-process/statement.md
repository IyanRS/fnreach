# Which functions can start a child process?

For each function below, answer whether calling it can start a child process.

Starting a child process means actually running one: `std::process::Command::spawn`, `output` or `status`, `exec` on Unix, or a wrapper that does, such as `cargo_util::ProcessBuilder::exec`, `exec_with_output`, `output` and the like. Only building a `Command` or `ProcessBuilder` without running it does not count.

Functions (paths are relative to the `cargo` crate, `src/`):

- `ops::cargo_new::new` (src/ops/cargo_new.rs)
- `ops::registry::cargo_logout::registry_logout` (src/ops/registry/cargo_logout.rs)
- `ops::cargo_report::timings::report_timings` (src/ops/cargo_report/timings.rs)
- `ops::cargo_update::print_lockfile_changes` (src/ops/cargo_update.rs)
- `ops::cargo_clean::clean` (src/ops/cargo_clean.rs)
- `ops::cargo_fix::fix_exec_rustc` (src/ops/cargo_fix/mod.rs)
- `ops::cargo_pkgid::pkgid` (src/ops/cargo_pkgid.rs)
- `ops::cargo_tree::graph::build` (src/ops/cargo_tree/graph.rs)
- `ops::lockfile::load_pkg_lockfile` (src/ops/lockfile.rs)
- `ops::cargo_install::install_list` (src/ops/cargo_install.rs)
- `ops::cargo_remove::remove` (src/ops/cargo_remove.rs)
- `ops::resolve::get_resolved_packages` (src/ops/resolve.rs)

Rules:
- "Can" means: there is some input, configuration, command line or environment for which it happens.
- Follow calls transitively: a function counts if anything it calls does it, including through trait objects, generics and closures it passes on.
- Count code in this repository (the `cargo` crate under `src/` and the helper crates under `crates/` and `credential/`). Do not look for process starts inside third-party libraries beyond the calls named above.
- Count only what the `cargo` process itself does, not what a child process it starts might do.
- Consider every target platform: code under `#[cfg(windows)]`, `#[cfg(unix)]` and so on counts.
- Ignore test-only code (`#[cfg(test)]`, `tests/`).

You do not need to change any code. When you are done, end your final reply with a fenced JSON block that maps each function, written exactly as listed, to `true` or `false`, for example:

```json
{"ops::cargo_new::new": true, "ops::registry::cargo_logout::registry_logout": true, ...}
```
