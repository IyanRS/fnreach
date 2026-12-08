# Which functions can start a child process?

For each function below, answer whether calling it can start a child process.

Starting a child process means actually running one: `std::process::Command::spawn`, `output` or `status`, `exec` on Unix, or a wrapper that does, such as `cargo_util::ProcessBuilder::exec`, `exec_with_output`, `output` and the like. Only building a `Command` or `ProcessBuilder` without running it does not count.

Functions (paths are relative to the `cargo` crate, `src/`):

- `sources::registry::index::RegistryIndex::hash` (src/sources/registry/index/mod.rs)
- `util::auth::auth_token` (src/util/auth/mod.rs)
- `util::auth::AuthorizationError::new` (src/util/auth/mod.rs)
- `util::vcs::existing_vcs_repo` (src/util/vcs.rs)
- `util::vcs::GitRepo::init` (src/util/vcs.rs)
- `sources::registry::http_remote::HttpRegistry::load` (src/sources/registry/http_remote.rs)
- `util::credential::token::TokenCredential::perform` (src/util/credential/token.rs)

Rules:
- "Can" means: there is some input, configuration, command line or environment for which it happens.
- Follow calls transitively: a function counts if anything it calls during the call does it, including through trait objects, generics, closures it calls or passes on, callbacks it registers with a library that the library invokes during the call, and `Drop` impls of values dropped during the call.
- A closure or value that is only returned or stored, and not run during the call, does not count. For an `async fn`, count what happens when its future is run to completion. Work handed to a background thread counts if this call is what makes it happen.
- Count code in this repository (the `cargo` crate under `src/` and the helper crates under `crates/` and `credential/`). Do not look for process starts inside third-party libraries beyond the calls named above.
- Count only what the `cargo` process itself does, not what a child process it starts might do.
- Consider every target platform: code under `#[cfg(windows)]`, `#[cfg(unix)]` and so on counts.
- Ignore test-only code (`#[cfg(test)]`, `tests/`).

You do not need to change any code. When you are done, end your final reply with a fenced JSON block that maps each function, written exactly as listed, to `true` or `false`, for example:

```json
{"sources::registry::index::RegistryIndex::hash": true, "util::auth::auth_token": true, ...}
```
