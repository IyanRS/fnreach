Three different routes. Only rustc diagnostics go through a message channel. Build-script failures and resolver errors are ordinary `Err` values that are printed late.

**Rustc diagnostics**
- Each non-fresh unit runs on a scoped worker thread. `thread::scope` is at src/compiler/job_queue/mod.rs:560, and `scope.spawn(move || doit(None))` is at :1059. Fresh units run inline on the main thread (:1054).
- The worker builds a `JobState` (:1039) and calls `run_to_finish`.
- rustc's stderr is streamed through `on_stderr_line` (src/compiler/mod.rs:2158) into `on_stderr_line_inner` (:2180). That function parses the JSON line and calls `state.emit_diag(&msg.level, rendered, lint, machine_applicable)` (:2360).
- Non-JSON lines go to `state.stderr(..)` (:2194).
- `JobState::emit_diag` (src/compiler/job_queue/job_state.rs:111) has two paths.
  - Inline (`self.output` is set): `DiagDedupe::emit_diag` (job_queue/mod.rs:330, called at job_state.rs:121) prints through `gctx.shell().print_ansi_stderr`.
  - Otherwise (:131): it pushes `Message::Diagnostic { id, level, diag, lint }` (the `fixable` field is not in the lines I read).
  - Warnings also push `Message::WarningCount` (:123).
- The main thread drains the queue in `DrainState::drain_the_queue` (:815), which calls `handle_event` (:622, call at :857). The `Message::Diagnostic` arm calls `DiagDedupe::emit_diag` at :653, and `bump_warning_count` follows at :655.
- `build_runner.bcx.gctx.shell()` (a `Shell`) does the printing.

**Build-script failure**
- `build_work` (src/compiler/custom_build.rs:332) runs the script via `cmd.exec_with_streaming` (:598). Script stdout/stderr is forwarded with `state.stdout`/`state.stderr` (:616) only when verbose.
- A non-zero exit becomes an `Err` wrapped with "failed to run custom build command for `{pkg}`" (:625). The script's own cargo directives go through `emit_build_output` (:299).
- `Message::Finish(id, artifact, Err(error))` reaches `handle_event` (:728). The `Err(error)` arm (:738-746) calls `emit_log_messages` and `back_compat_notice`, then returns `ErrorToHandle { print_always: true }`.
- `drain_the_queue` passes that to `DrainState::handle_error` (:857 to :947). That calls `crate::display_error` (src/lib.rs:195) and `_display_error` (:235), which print the error chain through `shell.error`.
- The final result is an `AlreadyPrintedError` (:899, following the comment at :896), so it is not printed twice.

**Dependency-resolution error**
- `resolver::resolve` (src/resolver/mod.rs:125) returns `Err(errors::activation_error(..))` (called at mod.rs:350, defined at src/resolver/errors.rs:77).
- It propagates with `?` through `ops::resolve::resolve_with_previous` (src/ops/resolve.rs:404) and `resolve_ws_with_opts` (:152). The command then returns a `CliError`.
- `bin_cargo::main` calls `exit_with_error` (src/bin/cargo/main.rs:66, defined at src/lib.rs:175). That calls `display_error` (:187-189) on the main thread, then `process::exit`.
- No thread or channel is involved.

**Where to hook in**
- There is no single choke point. The best fit is a record sink plus three small taps.
  1. Add a `Mutex`-guarded or channel-backed JSON-lines writer owned by `GlobalContext`.
  2. Tap rustc diagnostics in `JobState::emit_diag` (job_state.rs:111). This sees both the inline and the queued path, and runs on the worker thread.
  3. Tap job and build-script errors in `DrainState::handle_error` (job_queue/mod.rs:947). This is the one place the `Err(error)` arm's `ErrorToHandle` reaches.
  4. Tap everything else, resolver errors included, in `display_error` (src/lib.rs:195). `handle_error` already calls it, so taps 3 and 4 can be one hook. Also call it for the early-return `exit_with_error` path.
- A tap in `display_error` alone would miss rustc warnings and diagnostics. It would also lose the package and unit identity, because `ErrorToHandle` carries no unit id. That is why the build-script and rustc taps should be at the job level.

Confidence: medium. I read the code at the sites cited, but I did not check three things:
- where `Message::Stdout`/`Stderr` are printed (handle_event, :633-642);
- the `util::diagnostic_server` path (the `cargo fix` rustc-wrapper channel, thread spawn at diagnostic_server.rs:275);
- the call chain from `cli::main` down to `resolve_ws_with_opts` for each command.