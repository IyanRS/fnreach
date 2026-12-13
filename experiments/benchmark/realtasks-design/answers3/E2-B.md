Three failure kinds reach the user through two exits: the coordinator's `handle_error` during a build, and `exit_with_error` in `main` for everything raised before the build.

**rustc diagnostic**
- A job thread runs rustc through `exec_with_streaming` with `on_stderr_line` as the callback (src/compiler/mod.rs:507, 2158). The job is a non-fresh `JobState::run_to_finish` that `scope.spawn` starts (src/compiler/job_queue/mod.rs:1038-1059). A fresh job runs on the coordinator thread instead (mod.rs:1054).
- `on_stderr_line_inner` parses each rustc JSON line (mod.rs:2180). It counts warnings and errors in `OutputOptions` (`warnings_seen` / `errors_seen`). It then calls `state.emit_diag(level, rendered, lint, machine_applicable)` (mod.rs:2360). Non-JSON lines go through `state.stderr` (mod.rs:2197).
- `JobState::emit_diag` (src/compiler/job_queue/job_state.rs:111) does one of three things:
  - A lint-level warning under `warning_handling == Allow` goes to `tracing::warn!` only.
  - With a `DiagDedupe` present (fresh jobs only), it calls `DiagDedupe::emit_diag` (job_queue/mod.rs:330), which prints through `gctx.shell()`.
  - Otherwise it pushes `Message::Diagnostic` onto the bounded message queue (job_state.rs:131; enum at mod.rs:362).
- The coordinator thread runs `drain_the_queue` under `thread::scope` (mod.rs:560). `handle_event` (mod.rs:622, `Message::Diagnostic` arm at 646) calls the same `diag_dedupe.emit_diag`, which prints through the shell's `print_ansi_stderr` (mod.rs:335).

**Build-script failure**
- `build_work` runs the script with `exec_with_streaming` (src/compiler/custom_build.rs:598). Lines prefixed `cargo::error` or `cargo::warning` are collected into `log_messages_in_case_of_panic` (custom_build.rs:600-607). A failed run is wrapped with the context "failed to run custom build command" (custom_build.rs:624-625).
- On failure, the logged messages are stored in the build outputs and the error is returned (custom_build.rs:651-657).
- It arrives as `Message::Finish(.., CargoResult<()>)` (mod.rs:393). In `handle_event`, the `Err(error)` arm calls `emit_log_messages` (mod.rs:738-739, defined at 1064). That prints each message with `shell().error` or `warn`. It also calls `back_compat_notice` (mod.rs:741), then returns `ErrorToHandle { print_always: true }` (mod.rs:742).
- `drain_the_queue` passes that to `handle_error` (mod.rs:858). `handle_error` (mod.rs:947) calls `crate::display_error` (src/lib.rs:195), which uses `_display_error` (lib.rs:235) to print the error chain through `Shell::error`.

**Dependency-resolution error**
- `activation_error` (src/resolver/errors.rs:77) is returned from the backtrack loop when no candidates remain (src/resolver/mod.rs:350). `resolver::resolve` (mod.rs:125) returns it as a `CargoResult`. It is called from `ops::resolve_with_previous` (src/ops/resolve.rs:510).
- The error propagates by `?` on the main thread up through `cli::main`. In `main` (src/bin/cargo/main.rs:65) it reaches `cargo::exit_with_error(e, &mut *gctx.shell())` (lib.rs:175). That calls `display_error` and then `process::exit`.

**Where to hook in**
- Rustc diagnostics: the best point is `on_stderr_line_inner` (mod.rs:2180). It sees the raw JSON before any dedupe or suppression. It runs on job threads, so a shared sink needs a mutex or a channel. Alternatively, handle `Message::Diagnostic` in `handle_event` (mod.rs:646). That is single-threaded, but fresh and deduplicated diagnostics bypass it.
- Build-script output: hook `emit_log_messages` (mod.rs:1064), or the `log_messages` collection at custom_build.rs:600.
- Failures of all three kinds: `display_error` (lib.rs:195) is the shared funnel. `handle_error` (mod.rs:947) and `exit_with_error` (lib.rs:175) both end up there. It only gets an `anyhow::Error` and a `Shell`, not typed diagnostic data. To get structured output, add a sink to `GlobalContext` or `Shell`.

Confidence: medium. I did not read `Shell::print_report` or `Shell::error` in `cargo-util-terminal`, the rest of `emit_log_messages` (past the `shell().error` and `warn` calls), the `ErrorToHandle` conversions, or whether `cli::main` wraps resolver errors on the way up. I also did not check rustdoc or fix paths such as `cargo fix`'s diagnostic server.