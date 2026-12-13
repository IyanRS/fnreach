All three kinds of error end up on the shell's stderr. Rustc diagnostics and build-script log lines go through the job queue's main thread. Resolver errors and the final build failure go through `exit_with_error`. There is no single choke point.

**1. rustc diagnostic**
- Each unit's job runs in `JobState::run_to_finish` (src/compiler/job_queue/job_state.rs:185). It runs on a scoped worker thread (`scope.spawn(move || doit(None))`, src/compiler/job_queue/mod.rs:1059), or inline on the main thread for fresh jobs (mod.rs:1053).
- rustc's stderr is read line by line by `on_stderr_line_inner` (src/compiler/mod.rs:2180). A line that doesn't start with `{` is forwarded raw with `state.stderr(...)` (:2187-2189).
- A JSON line is parsed into `CompilerMessage` (:2360 region). `JobState::emit_diag` (job_state.rs:111) then either calls `DiagDedupe::emit_diag` directly (:121) or pushes `Message::Diagnostic` (:131).
- The main thread runs the drain loop `DrainState::drain_the_queue` (mod.rs:815) and `handle_event` (mod.rs:622). Its `Message::Diagnostic` arm (:646-653) calls `DiagDedupe::emit_diag` (mod.rs:330), which dedupes by hash and calls `shell.print_ansi_stderr` (:336).
- Warning and error counts are kept in `bump_warning_count` (:655) and `WarningCount`.

**2. Build-script failure**
- The script runs in the unit's job, on the same worker thread (src/compiler/custom_build.rs:598, `cmd.exec_with_streaming`).
- Its `cargo::error=` and `cargo::warning=` lines are collected into `log_messages_in_case_of_panic` (:600-611).
- A failure gets the context "failed to run custom build command for ..." (:625).
- The job ends with `Message::Finish(id, artifact, Err)` (job_state.rs:193 and :216).
- In `handle_event`, the `Message::Finish` arm with `Err` (mod.rs:738-741) first calls `emit_log_messages` (mod.rs:1064). That prints the collected lines through `gctx.shell().error()` and `.warn()` (about :1087-1092).
- It then returns `ErrorToHandle { error, print_always: true }` (:742).
- `drain_the_queue` passes that to `DrainState::handle_error` (:947; callers at :841, :858, :900 and :918). `handle_error` calls `crate::display_error` (:953), which writes the "Caused by" chain via `_display_error` (src/lib.rs:235).

**3. Dependency-resolution error**
- It arises in `resolver::activation_error` (src/resolver/errors.rs:77), called from `activate_deps_loop` (src/resolver/mod.rs:350). This runs on the main thread.
- The error propagates as `anyhow::Error` up through `ops::resolve::resolve_with_previous` and `resolve_ws`, then through `ops::cargo_compile::create_bcx` and the command's `exec`, into `bin_cargo::cli::main` (src/bin/cargo/cli.rs:24).
- At main.rs:66 it becomes `CliError`. It is printed by `cargo::exit_with_error` (src/lib.rs:175), which calls `display_error` (:195, :188) and then exits.
- The job queue's error is returned as a `CargoResult` after it has already printed its first error. It goes back up the same path.

**Related paths**
- `cargo fix` diagnostics are a separate path. `DiagnosticServer` (src/util/diagnostic_server.rs) runs on its own thread (:275) and pushes `Message::FixDiagnostic` (mod.rs:558). `DiagnosticPrinter::print` (diagnostic_server.rs:106) prints it (called from mod.rs:681).
- The `unused_deps` message also goes through the job queue (mod.rs:764). I did not trace it.

**Where to hook in to write all of them, structured, to a file**
There is no single sink, so use three hooks that share a writer:
- **rustc diagnostics:** `handle_event`'s `Message::Diagnostic` arm (mod.rs:646-653). It runs on the main thread and is before dedupe, so the file can be one line per diagnostic with `id`, `level`, `lint` and the raw JSON.
  - It sees only JSON diagnostics. Raw non-JSON stderr lines don't reach this arm.
  - Under non-human message formats the diagnostics follow a different path, which I did not check.
- **Build-script and unit failures:** `handle_error` (mod.rs:947) and `emit_log_messages` (mod.rs:1087-1092). The first gets the full `anyhow` chain and `print_always`. The second gets the per-package severity and message.
- **Resolver and everything else:** `exit_with_error` and `display_error` in src/lib.rs:175-195. `handle_error` also calls `display_error`, so one hook at `_display_error` (lib.rs:235) would cover both; it also prints warnings, so add a level or kind field.

Confidence: medium. I did not read the `MessageFormat::Json` branch of `on_stderr_line_inner`, `Shell` internals, or the second caller of `DiagDedupe::emit_diag`. I did not check whether other commands print resolution errors without going through `exit_with_error`.