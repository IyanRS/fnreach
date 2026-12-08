# Which functions can use the network?

For each function below, answer whether calling it can do network I/O.

Network I/O means opening a connection or transferring data over a socket: any `std::net` socket (localhost counts), an HTTP transfer with `curl` (`Easy::perform`, `Easy2::perform`, `Multi::perform`), a git fetch with `git2` (`Remote::fetch`) or `gix` (connecting to a remote, receiving a pack), or a call of a `crates_io::Registry` API method. Only creating a client, handle or request without transferring anything does not count. A `git` command that cargo runs as a child process does not count either (that is the child's network use).

Functions (paths are relative to the `cargo` crate, `src/`):

- `sources::git::utils::GitDatabase::copy_to` (src/sources/git/utils.rs)
- `sources::git::source::GitSource::download` (src/sources/git/source.rs)
- `compiler::future_incompat::save_and_display_report` (src/compiler/future_incompat.rs)
- `sources::replaced::ReplacedSource::query` (src/sources/replaced.rs)
- `util::network::http::http_handle` (src/util/network/http.rs)
- `sources::registry::RegistrySource::remote` (src/sources/registry/mod.rs)
- `sources::registry::git_remote::GitRegistry::config` (src/sources/registry/git_remote.rs)
- `context::GlobalContext::http` (src/context/mod.rs)

Rules:
- "Can" means: there is some input, configuration, command line or environment for which it happens.
- Follow calls transitively: a function counts if anything it calls during the call does it, including through trait objects, generics, closures it calls or passes on, callbacks it registers with a library that the library invokes during the call, and `Drop` impls of values dropped during the call.
- A closure or value that is only returned or stored, and not run during the call, does not count. For an `async fn`, count what happens when its future is run to completion. Work handed to a background thread counts if this call is what makes it happen.
- Count code in this repository (the `cargo` crate under `src/` and the helper crates under `crates/` and `credential/`). Do not look for network calls inside third-party libraries beyond the calls named above.
- Count only what the `cargo` process itself does, not what a child process it starts might do.
- Consider every target platform: code under `#[cfg(windows)]`, `#[cfg(unix)]` and so on counts.
- Ignore test-only code (`#[cfg(test)]`, `tests/`).

You do not need to change any code. When you are done, end your final reply with a fenced JSON block that maps each function, written exactly as listed, to `true` or `false`, for example:

```json
{"sources::git::utils::GitDatabase::copy_to": true, "sources::git::source::GitSource::download": true, ...}
```
