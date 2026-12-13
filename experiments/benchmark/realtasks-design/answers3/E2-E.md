All three kinds of error end up written through the `Shell` (stderr). The paths differ in which thread prints them.

**rustc diagnostic**
- A rustc process is run by a job closure. `scope.spawn(move || doit(None))` (src/compiler/job_queue/mod.rs:1059) puts non-fresh jobs on a worker thread. Fresh jobs run on the main thread (mod.rs:1054).
- The job calls `exec_with_streaming(on_stdout_line, on_stderr_line, ..)` (src/compiler/mod.rs:181). `on_stderr_line` (mod.rs:2158) calls `on_stderr_line_inner` (mod.rs:2180).
- That function forwards lines that aren't JSON through `state.stderr` (mod.rs:2194). It parses rustc JSON into `CompilerMessage`, counts warnings and errors in `OutputOptions` (mod.rs:2211+), and takes `rendered` as the printable text (mod.rs:2333).
- `JobState::emit_diag` (src/compiler/job_queue/job_state.rs:111) then takes one of three routes:
  - A shared `DiagDedupe` is present (the fresh-job case). `DiagDedupe::emit_diag` (mod.rs:330) prints directly through `gctx.shell().print_ansi_stderr`.
  - No `DiagDedupe` is present. The job pushes `Message::Diagnostic` onto the message queue (job_state.rs:131).
  - A lint warning with `warning_handling == Allow` is only logged with `tracing::warn!` (job_state.rs:112-113).
- The main-thread loop `drain_the_queue` (mod.rs:815) receives these. Events come from `wait_for_events` (mod.rs:797) and go to `DrainState::handle_event` (mod.rs:622), which prints `Message::Diagnostic` via `diag_dedupe.emit_diag` (mod.rs:646-653).
- When rustc fails, the job returns an error with context "could not compile …" (mod.rs:543). It arrives as `Message::Finish(.., Err)` and `handle_event` wraps it in `ErrorToHandle` (mod.rs:738-745). `handle_error` (mod.rs:947) then calls `crate::display_error` (src/lib.rs:195).

**Build-script failure**
- `build_work` (src/compiler/custom_build.rs:332) runs the script with `exec_with_streaming` (custom_build.rs:598). Its stdout callback collects `cargo::error=` and warning lines into `log_messages_in_case_of_panic` (custom_build.rs:600-607).
- Script stdout and stderr are only echoed through `state.stdout`/`state.stderr` when `extra_verbose` is set (custom_build.rs:610-617).
- On a non-zero exit, the error gets the context "failed to run custom build command for …" (custom_build.rs:621-642). If the script logged errors, it bails with "build script logged errors" (custom_build.rs:662-672). In both cases the log messages are stored in the build outputs (custom_build.rs:650-657).
- The error comes back as `Message::Finish(.., Err)` and takes the `Err(error)` arm in `handle_event` (mod.rs:738). That arm calls `emit_log_messages` (mod.rs:1064), which prints each message with `shell().error` or `shell().warn` (mod.rs:1087-1095). The error then goes through `handle_error` and `display_error`.

**Dependency-resolution error**
- `resolver::resolve` is called from `resolve_with_previous` (src/ops/resolve.rs:510). Inside it, a conflict builds the error with `errors::activation_error` (src/resolver/errors.rs:77, called at src/resolver/mod.rs:350).
- The error propagates as an `anyhow::Error` with `?` through `ops::resolve_ws_with_opts` (called at src/ops/cargo_compile/mod.rs:329) to `main`. It is printed once there, via `cargo::exit_with_error` (src/bin/cargo/main.rs:33/51/66) and then `exit_with_error` (src/lib.rs:175) and `display_error` (src/lib.rs:195). No other thread is involved.

**Where to hook in for a structured file**
- All three end in `display_error` (src/lib.rs:195), except lines printed directly by `DiagDedupe::emit_diag` (mod.rs:330-340). Resolution errors reach `display_error` only from `main`.
- The best single points:
  1. In `handle_event`, the `Message::Diagnostic` arm and the `Finish` error arm (mod.rs:646, 738). These all run on the main thread, so the writer needs no locking. They carry `id` and level, but not the structured fields.
  2. In `JobState::emit_diag` (job_state.rs:111), before the dedupe branch. This catches the fresh-job path too. It must tolerate multiple threads.
  3. In `display_error` for the failures of all three kinds.
- Raw rustc JSON (spans, codes) is available only in `on_stderr_line_inner` (mod.rs:2180), so tap there for full structure.
- Build-script messages are best captured in `emit_log_messages` (mod.rs:1087).

Confidence: medium. I read the cited ranges, but I did not read the remainder of `on_stderr_line_inner`. I did not read `display_error`'s internals (`_display_error`) or the `wait_for_events` implementation. I did not verify other error paths, such as `cargo fix`'s diagnostic server, the `--message-format json` path in the compile executor, or `keep_going` ordering.