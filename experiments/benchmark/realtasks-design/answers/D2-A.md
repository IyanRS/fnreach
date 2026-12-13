Paths below are relative to src/ (cargo's own library layout is flat, with no src/cargo/ prefix).

**Pipeline**

1. CLI: `exec` in bin/cargo/commands/build.rs:48 builds `CompileOptions` (ops/cargo_compile/mod.rs:87). It calls `ops::compile`.
2. Entry: `compile` (ops/cargo_compile/mod.rs:135) calls `compile_with_exec` (:144), which calls `compile_ws` (:164). `compile_ws` is the orchestrator and does the following in order:
   - Resolves the dependency graph with `ops::resolve_ws_with_opts` (ops/resolve.rs:152, called at cargo_compile/mod.rs:329). It returns `WorkspaceResolve` (ops/resolve.rs:96), which holds `Resolve` (resolver/resolve.rs:19), `ResolvedFeatures` (resolver/features.rs:61) and `PackageSet` (workspace/package.rs:316).
   - Picks the root units with `UnitGenerator::generate_root_units` (ops/cargo_compile/unit_generator.rs:777, called at cargo_compile/mod.rs:473).
   - Expands those roots into the full unit graph with `build_unit_dependencies` (compiler/unit_dependencies.rs:89, called at cargo_compile/mod.rs:506).
   - Constructs `BuildContext::new` (called at cargo_compile/mod.rs:686). Then `BuildRunner::new(&bcx)` (:206) and `build_runner.compile(exec)` (:210), or `dry_run`.
3. Execution: `BuildRunner::compile` (compiler/build_runner/mod.rs:175) does the following:
   - It creates `JobQueue::new` (:183).
   - It calls `prepare_units` (:185; defined at :419).
   - For each unit it calls `compiler::compile` (compiler/mod.rs:196). That function calls `fingerprint::prepare_init` (:236), then `fingerprint::prepare_target` (:245), and queues the job with `jobs.enqueue` (:329; enqueue defined at compiler/job_queue/mod.rs:411).
   - Finally it calls `queue.execute` (build_runner/mod.rs:214; defined at compiler/job_queue/mod.rs:496). This runs jobs in dependency order, in parallel, and spawns the rustc processes. Custom build scripts are handled in compiler/custom_build.rs.

**Key types**

- `CompileOptions` (ops/cargo_compile/mod.rs:87) holds the CLI-derived options. It contains `BuildConfig` (compiler/build_config.rs:15).
- `Unit` and `UnitInner` (compiler/unit.rs:54 and :60) are the interned unit of compilation.
- `UnitGraph = HashMap<Unit, Vec<UnitDep>>` (compiler/unit_graph.rs:19), with `UnitDep` at :23.
- `BuildContext` (compiler/build_context/mod.rs:52) is immutable. It carries `unit_graph` (:86), the roots, and `RustcTargetData` (compiler/build_context/target_info.rs:971). `TargetInfo` is at target_info.rs:40.
- `BuildRunner` (compiler/build_runner/mod.rs:41) is the mutable build state. It uses `Layout` (compiler/layout.rs:127) for directories.
- `Job` and `Work` (compiler/job_queue/job.rs:12 and :21) are the work items, and `JobQueue` (job_queue/mod.rs:163) schedules them.
- `Compilation` (compiler/compilation.rs:75) is the output returned to the caller.

**Fresh vs dirty**

The decision is made per unit in `fingerprint::prepare_target` (compiler/fingerprint/mod.rs:462).

- It computes the new `Fingerprint` (struct at fingerprint/mod.rs:636) with `calculate` (:475; defined at :1516). `calculate` recurses into dependencies (:1416).
- It compares that against the on-disk fingerprint with `compare_old_fingerprint` (:477; defined at :2019). The comparison is `Fingerprint::compare` (:1080), with `StaleItem` (:861) and `find_stale_item` (:933). Mtime checks against dep-info are in `check_filesystem` (:1251).
- If nothing changed it returns `Job::new_fresh()` (:502). Otherwise it returns `Job::new_dirty(write_fingerprint, dirty_reason)` (:592).
- The result is stored as the enum `Freshness { Fresh, Dirty(DirtyReason) }` (job_queue/job.rs:107), with constructors at job.rs:58 and :66. `JobQueue` uses it to skip or run the job. A dirty dependency also forces dependents dirty, which comes from the fingerprint's dependency hashes. The queue comment at job_queue/mod.rs:493 says freshness is propagated.
- `DirtyReason` is in fingerprint/dirty_reason.rs.

Confidence: medium-high. I did not read the bodies of `compile_ws`, `prepare_units`, `execute` or `calculate`. The dirty-propagation mechanism is inferred from signatures and comments. I did not look at the `Executor` trait, the build-script flow, or `-Zunit-graph` and artifact-dependency paths.