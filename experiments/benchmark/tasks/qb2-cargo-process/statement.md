# Which functions can start a child process?

For each function below, answer whether calling it can start a child process.

Starting a child process means actually running one: `std::process::Command::spawn`, `output` or `status`, `exec` on Unix, or a wrapper that does, such as `cargo_util::ProcessBuilder::exec`, `exec_with_output`, `output` and the like. Only building a `Command` or `ProcessBuilder` without running it does not count.

Functions (paths are relative to the `cargo` crate, `src/`):

- `compiler::job_queue::job::Job::run` (src/compiler/job_queue/job.rs)
- `workspace::package::Downloads::fetch` (src/workspace/package.rs)
- `sources::git::cli::should_checkout_with_cli` (src/sources/git/cli.rs)
- `compiler::compilation::Compilation::rustdoc_process` (src/compiler/compilation.rs)
- `util::auth::login` (src/util/auth/mod.rs)
- `compiler::job_queue::job::Work::then` (src/compiler/job_queue/job.rs)
- `util::auth::cache_token_from_commandline` (src/util/auth/mod.rs)
- `compiler::build_context::target_info::TargetInfo::rustc_outputs` (src/compiler/build_context/target_info.rs)

Rules:
- "Can" means: there is some input, configuration, command line or environment for which it happens.
- Follow calls transitively: a function counts if anything it calls during the call does it, including through trait objects, generics, closures it calls or passes on, callbacks it registers with a library that the library invokes during the call, and `Drop` impls of values dropped during the call.
- A closure or value that is only returned or stored, and not run during the call, does not count. For an `async fn`, count what happens when its future is run to completion. Work handed to a background thread counts if this call is what makes it happen.
- Count code in this repository (the `cargo` crate under `src/` and the helper crates under `crates/` and `credential/`). Do not look for process starts inside third-party libraries beyond the calls named above.
- Count only what the `cargo` process itself does, not what a child process it starts might do.
- Consider every target platform: code under `#[cfg(windows)]`, `#[cfg(unix)]` and so on counts.
- Ignore test-only code (`#[cfg(test)]`, `tests/`).

You do not need to change any code. When you are done, end your final reply with a fenced JSON block that maps each function, written exactly as listed, to `true` or `false`, in this form (with the real names):

```json
{"first::listed::function": true, "second::listed::function": false, ...}
```
