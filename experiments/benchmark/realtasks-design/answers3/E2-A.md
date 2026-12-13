All paths are under src/ of C:\lodbench\work\scip-cargo.

**1. rustc diagnostic**
- rustc is run through `cmd.exec_with_streaming(on_stdout_line, on_stderr_line, ...)` (compiler/mod.rs:181). The same call is made for rustdoc (:1190) and for cached replay (:507, :2649).
- `on_stderr_line` (compiler/mod.rs:2158) wraps `on_stderr_line_inner` (:2180). It parses each JSON line from rustc. Non-JSON lines go to `state.stderr` (:2194).
- In the human/short/`render_diagnostics` modes it deserializes a local `CompilerMessage` (:2287). It then counts the level, optionally adds the private-dependency note, and calls `state.emit_diag(level, rendered, lint, fixable)` (:2360).
- Future-incompat reports go to `state.future_incompat_report` (:2223). Section timings go to `on_section_timing_emitted` (:2229).
- In the `MessageFormat::Json` branch (:2366) the raw JSON is forwarded to stdout instead.
- `JobState::emit_diag` (compiler/job_queue/job_state.rs:111) takes one of three paths:
  - Allowed lint warnings are only logged with `tracing::warn!` (:118).
  - If the job runs on the main thread (a fresh job), it calls `DiagDedupe::emit_diag` (:121, defined at job_queue/mod.rs:330). That dedupes by hash and prints through `gctx.shell().print_ansi_stderr` (:336).
  - Otherwise it pushes `Message::Diagnostic` (job_state.rs:131; enum at job_queue/mod.rs:362) onto the bounded queue. The main thread's `DrainState::handle_event` (:622) picks it up at :646 and calls `diag_dedupe.emit_diag` (:653).
- Dirty jobs run on worker threads started by `scope.spawn` (:1059) inside `thread::scope` (:560). The main thread runs `drain_the_queue` (:815).
- The final summary comes from `report_warning_count`, called at :702.

**2. Build-script failure**
- `build_work` (compiler/custom_build.rs:332) runs the script with `exec_with_streaming` (:598). The stdout closure collects `cargo::error=` and `cargo::warning=` lines into `log_messages_in_case_of_panic` (:600-607).
- A non-zero exit gets the context "failed to run custom build command" (:623-625).
- `run_to_finish` (job_state.rs:185) pushes `Message::Finish(id, Artifact::All, Err)` (:193 or :216).
- `handle_event` handles it at job_queue/mod.rs:738. It calls `emit_log_messages` (:1064), which prints the collected messages via `shell().error` and `shell().warn` (:1090, :1093). It then returns `ErrorToHandle{print_always: true}`.
- `drain_the_queue` passes that to `handle_error` (:947, called at :858). That calls `crate::display_error` (:955), which is `lib.rs:195`. It prints the error chain with `_display_error` (lib.rs:235).
- The final `AlreadyPrintedError` (job_queue/mod.rs:925) stops the caller printing the error a second time. `error_chain` in `lib.rs` stops at that type (:231).

**3. Resolution error**
- `ResolveError` and `activation_error` are in resolver/errors.rs:19 and :77. The "failed to select a version" text is built at :101 and :256.
- `resolver::resolve` is called at ops/resolve.rs:510 and propagated with `?`. That runs on the main thread, up through `resolve_with_previous` (:404).
- Nothing prints it on the way. The error reaches `cli::main` (bin/cargo/cli.rs:24), then `main` (bin/cargo/main.rs:62, :66), then `cargo::exit_with_error` (lib.rs:175). That calls `display_error` (:188) and then `process::exit`.

**Hook points for a structured file**
- Resolution errors and any error that reaches the top level: `exit_with_error` / `display_error` (lib.rs:175/195). `handle_error` (job_queue/mod.rs:947) also goes through `display_error`, so one hook there covers build errors as well. It would miss the diagnostics, which never pass through `display_error`.
- rustc diagnostics: `on_stderr_line_inner` at mod.rs:2360 and the `Json` branch, because the raw JSON is still available there. Or hook `JobState::emit_diag` (job_state.rs:111), which sees all of them whichever thread and path they take. It does not see the build-script `cargo::warning` messages.
- Build-script messages: `emit_log_messages` (job_queue/mod.rs:1064) and the closure at custom_build.rs:600.
- A single place for everything is `Shell` (cargo_util_terminal). Every path above prints through it. It is stored in the `GlobalContext`, so it could hold a tee sink. That would capture text, though, not structured data.
- Worker threads call `emit_diag` directly, so any file writer needs to be shared and locked (`Arc<Mutex>`), or fed through `messages.push`.

Confidence: medium. I did not verify the `cargo_util_terminal::Shell` internals, how `cli.rs` wraps errors, the `cargo fix` and rustc-wrapper paths (`diagnostic_server`), or the JSON output branch beyond :2366.