# Which functions can write to the filesystem?

For each function below, answer whether calling it can write to the filesystem.

Writing to the filesystem means creating, writing, truncating, renaming or removing files or directories, creating directories, setting permissions or modification times, or opening a file for writing (`OpenOptions` with write, create or append, `File::create`, `std::fs::write`, and wrappers such as `cargo_util::paths::write`, `remove_file` or `create_dir_all`). Opening an existing file read-only, or taking a lock on it, does not count.

Functions (paths are relative to the `cargo` crate, `src/`):

- `util::rustc::Rustc::new` (src/util/rustc.rs)
- `sources::registry::git_remote::GitRegistry::current_version` (src/sources/registry/git_remote.rs)
- `sources::registry::RegistrySource::remote` (src/sources/registry/mod.rs)
- `compiler::rustc` (src/compiler/mod.rs)
- `util::flock::Filesystem::open_ro_shared` (src/util/flock.rs)
- `compiler::future_incompat::OnDiskReports::load` (src/compiler/future_incompat.rs)
- `ops::lockfile::resolve_to_string` (src/ops/lockfile.rs)
- `sources::replaced::ReplacedSource::invalidate_cache` (src/sources/replaced.rs)

Rules:
- "Can" means: there is some input, configuration, command line or environment for which it happens.
- Follow calls transitively: a function counts if anything it calls during the call does it, including through trait objects, generics, closures it calls or passes on, callbacks it registers with a library that the library invokes during the call, and `Drop` impls of values dropped during the call.
- A closure or value that is only returned or stored, and not run during the call, does not count. For an `async fn`, count what happens when its future is run to completion. Work handed to a background thread counts if this call is what makes it happen.
- Count code in this repository (the `cargo` crate under `src/` and the helper crates under `crates/` and `credential/`). Do not look for filesystem writes inside third-party libraries beyond the calls named above.
- Count only what the `cargo` process itself does, not what a child process it starts might do.
- Consider every target platform: code under `#[cfg(windows)]`, `#[cfg(unix)]` and so on counts.
- Ignore test-only code (`#[cfg(test)]`, `tests/`).

You do not need to change any code. When you are done, end your final reply with a fenced JSON block that maps each function, written exactly as listed, to `true` or `false`, for example:

```json
{"util::rustc::Rustc::new": true, "sources::registry::git_remote::GitRegistry::current_version": true, ...}
```
