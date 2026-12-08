# Which functions can write to the filesystem?

For each function below, answer whether calling it can write to the filesystem.

Writing to the filesystem means creating, writing, truncating, renaming or removing files or directories, creating directories, setting permissions or modification times, or opening a file for writing (`OpenOptions` with write, create or append, `File::create`, `std::fs::write`, and wrappers such as `cargo_util::paths::write`, `remove_file` or `create_dir_all`). Opening an existing file read-only does not count, and neither does taking a lock on a file that is already open; creating or opening a lock file for writing does count.

Functions (paths are relative to the `cargo` crate, `src/`):

- `util::command_prelude::get_target_tuples_with_all` (src/util/command_prelude.rs)
- `context::GlobalContext::acquire_package_cache_lock` (src/context/mod.rs)
- `workspace::package::PackageSet::get_one` (src/workspace/package.rs)
- `sources::registry::index::RegistryIndex::query_inner` (src/sources/registry/index/mod.rs)
- `context::GlobalContext::assert_package_cache_locked` (src/context/mod.rs)
- `ops::cargo_install::Transaction::success` (src/ops/cargo_install.rs)
- `compiler::shared_storage::is_same_filesystem` (src/compiler/shared_storage.rs)
- `sources::registry::http_remote::HttpRegistry::config_from_filesystem` (src/sources/registry/http_remote.rs)

Rules:
- "Can" means: there is some input, configuration, command line or environment for which it happens.
- Follow calls transitively: a function counts if anything it calls during the call does it, including through trait objects, generics, closures it calls or passes on, callbacks it registers with a library that the library invokes during the call, and `Drop` impls of values dropped during the call.
- A closure or value that is only returned or stored, and not run during the call, does not count. For an `async fn`, count what happens when its future is run to completion. Work handed to a background thread counts if this call is what makes it happen.
- Count code in this repository (the `cargo` crate under `src/` and the helper crates under `crates/` and `credential/`). Do not look for filesystem writes inside third-party libraries beyond the calls named above.
- Count only what the `cargo` process itself does, not what a child process it starts might do.
- Consider every target platform: code under `#[cfg(windows)]`, `#[cfg(unix)]` and so on counts.
- Ignore test-only code (`#[cfg(test)]`, `tests/`).

You do not need to change any code. When you are done, end your final reply with a fenced JSON block that maps each function, written exactly as listed, to `true` or `false`, in this form (with the real names):

```json
{"first::listed::function": true, "second::listed::function": false, ...}
```
