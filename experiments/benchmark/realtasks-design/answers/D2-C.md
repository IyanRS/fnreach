Architecture of `cargo build` (paths under src/):

1. CLI entry. `main` (bin/cargo/main.rs:26) calls `cli::main` (bin/cargo/cli.rs:24). That dispatches through `builtin_exec` (bin/cargo/commands/mod.rs:49, a 39-arm `match cmd`) to `build::exec` (bin/cargo/commands/build.rs:48). `exec` builds `CompileOptions` from the arguments and calls `ops::cargo_compile::compile` (build.rs:68).

2. Ops layer, module ops/cargo_compile/mod.rs. `compile` (:135) calls `compile_with_exec` (:144), which calls `compile_ws` (:164, call at :153). `compile_ws` calls `create_bcx` (:252, call at :199), then `BuildRunner::compile` (call at :210).
   - `create_bcx` loads profiles and target info, then calls `ops::resolve_ws_with_opts` (ops/resolve.rs:152, call at :329). That returns a `WorkspaceResolve` (ops/resolve.rs:96), which holds the `Resolve` and `ResolvedFeatures` (resolver/features.rs:61).
   - It calls `UnitGenerator::generate_root_units` (ops/cargo_compile/unit_generator.rs:777, call at :473) for the root `Unit`s.
   - It calls `build_unit_dependencies` (compiler/unit_dependencies.rs:89, call at :506) to expand them into the full unit graph.
   - It ends with `BuildContext::new` (:686).

3. Compiler layer.
   - `BuildRunner::compile` (compiler/build_runner/mod.rs:175) calls `compiler::compile` (compiler/mod.rs:196, call at build_runner/mod.rs:200) for each unit.
   - `compile` calls `fingerprint::prepare_target` (call at compiler/mod.rs:245) and `JobQueue::enqueue` (call at compiler/mod.rs:329).
   - Later `JobQueue::execute` (compiler/job_queue/mod.rs:496) schedules the jobs.
   - `DrainState::run` (job_queue/mod.rs:1020) runs each job. A fresh job runs inline. A dirty job runs on a new thread (spawn at :1059).
   - `rustc` (compiler/mod.rs:362) builds the invocation. It calls `exec.exec` (compiler/mod.rs:500), implemented by `DefaultExecutor::exec` (compiler/mod.rs:170). That reaches `ProcessBuilder::exec_with_streaming`, which spawns the process (crates/cargo-util/src/process_builder.rs:413).
   - Build scripts take a separate path: `custom_build::prepare` (compiler/custom_build.rs:282).

4. Key types, in the order data flows:
   - `CompileOptions` (ops/cargo_compile/mod.rs:87)
   - `Workspace` (workspace/workspace.rs)
   - `WorkspaceResolve` (ops/resolve.rs:96)
   - `Unit` (compiler/unit.rs:54), a handle on `UnitInner` (:60)
   - `UnitGraph = HashMap<Unit, Vec<UnitDep>>` (compiler/unit_graph.rs:19; `UnitDep` at :23)
   - `BuildContext` (compiler/build_context/mod.rs:52)
   - `BuildRunner` (compiler/build_runner/mod.rs:41)
   - `Fingerprint` (compiler/fingerprint/mod.rs:636)
   - `Job` (compiler/job_queue/job.rs:12), `Work` (:21) and `Freshness` (:107)
   - `Compilation` (compiler/compilation.rs:75), the result.

5. Fresh or dirty decision. It is made in `fingerprint::prepare_target` (compiler/fingerprint/mod.rs:462), once per unit.
   - It calls `calculate` (:1516, call at :475). That dispatches to `calculate_normal` (:1555) or `calculate_run_custom_build` (:1730).
   - It then calls `compare_old_fingerprint` (:2019, call at :477), which compares against the stored fingerprint. `Fingerprint::compare` (:1080) is the detailed comparison that produces a `DirtyReason`.
   - A `FingerprintComparison::Fresh` result gives `Job::new_fresh` (call at :502). Otherwise it gives `Job::new_dirty` (call at :592), carrying the `DirtyReason`.
   - `DrainState::run` only reads that result, through `Freshness::is_fresh` (job_queue/mod.rs:1035).

Confidence: medium-high. Call chains and line numbers come from static analysis of the call graph. I did not read the function bodies, so I did not check what `calculate_normal` compares (mtimes, dep-info and so on). I did not check the `Executor` trait wiring beyond `DefaultExecutor`. `create_bcx` has 53 calls and I saw only about half of them.