**Rustc diagnostics**
- The rustc process is run as a job. `Job::run` is called from `JobState::run_to_finish` (src/compiler/job_queue/job_state.rs:185-195). Dirty jobs get a thread via `scope.spawn` (job_queue/mod.rs:1059). Fresh jobs run on the main thread (mod.rs:1056).
- Each stderr line goes to `on_stderr_line` (src/compiler/mod.rs:2158) and then `on_stderr_line_inner` (mod.rs:2180). Lines that don't start with `{` go to `state.stderr` (mod.rs:2193-2195). The JSON `CompilerMessage` is parsed at mod.rs:2324. The warning/error counters (`warnings_seen`, `errors_seen`) are bumped at mod.rs:2350.
- `state.emit_diag(level, rendered, lint, fixable)` at mod.rs:2360 forwards the diagnostic. In `Json` format the JSON line is re-emitted instead, in the branch from mod.rs:2366.
- `JobState::emit_diag` (job_state.rs:111) takes one of two routes:
  - Fresh job (`output` is `Some`): it prints directly through `DiagDedupe::emit_diag` (job_queue/mod.rs:330), which uses `gctx.shell().print_ansi_stderr` (mod.rs:335-337).
  - Worker thread: it does `messages.push_bounded(Message::Diagnostic{..})` (job_state.rs:131). The `Message` enum is at mod.rs:362.
- The main thread's `drain_the_queue` (mod.rs:815) loops over `wait_for_events` and calls `handle_event` (mod.rs:622). The `Message::Diagnostic` arm (mod.rs:646-653) calls `diag_dedupe.emit_diag`.

**Build-script failure**
- `custom_build.rs:598` runs `cmd.exec_with_streaming`, and the failure is wrapped as "failed to run custom build command" at custom_build.rs:623-625. Lines starting with `CARGO_ERROR_SYNTAX` are collected in `log_messages_in_case_of_panic` (custom_build.rs:600).
- The `Err` comes back as `Message::Finish(id, artifact, Err)`. A panic is turned into "worker panicked" by the drop guard at job_state.rs:190-193.
- The main thread handles it at job_queue/mod.rs:738-745. It calls `emit_log_messages` (mod.rs:740), which prints the collected build-script output. It then returns `ErrorToHandle{print_always:true}`.
- `handle_error` (mod.rs:947) calls `crate::display_error` (mod.rs:955), defined at src/lib.rs:195. The error is also counted in `ErrorsDuringDrain`, and `errors.to_error()` is returned (mod.rs:922).

**Resolution error**
- The resolver builds the error with `errors::activation_error` (src/resolver/errors.rs:77), called at src/resolver/mod.rs:350. `ops::resolve_with_previous` calls `resolver::resolve` at src/ops/resolve.rs:510.
- Nothing prints it on the way. It travels as a `CargoResult`/anyhow error up to `cli::main` (src/bin/cargo/cli.rs:24). It reaches `main` (src/bin/cargo/main.rs:26), which calls `cargo::exit_with_error` (main.rs:66), then `lib.rs:175`, then `display_error` (lib.rs:188). All of this is on the main thread.

**Where to hook in**
- Rustc diagnostics: `on_stderr_line_inner` (compiler/mod.rs:2275-2360) is the one place with parsed level and code, and it runs on worker threads. Write there, or in `JobState::emit_diag` (job_state.rs:111). Use a locked or channel-based writer. `Message::Diagnostic` handling (mod.rs:646) is main-thread only, so it would miss fresh-job output and the Json-format branch. Fresh-job replay is also covered because cached lines go through the same function.
- Build-script and resolution errors: `crate::display_error` (lib.rs:195). Build-script errors reach it through `handle_error` (mod.rs:955) and resolution errors through `exit_with_error` (lib.rs:188). It has no unit or package context. You could add a structured record at `handle_error` (mod.rs:947) and at `Message::Finish` Err (mod.rs:738), where the `unit` is known.
- Build-script `cargo::error=` and `cargo::warning=` lines are structured at custom_build.rs:600-607.
- Alternative: the `Shell` (`gctx.shell()`) is the common sink for all three, but it only sees rendered text.

Confidence: medium. I did not read `_display_error` (lib.rs:222 onward), `Job::run` internals, `exec_with_streaming`, or how `cli::main` propagates errors, and I did not check the `--message-format=json` path or `emit_log_messages` in detail.