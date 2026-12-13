Stages of `cargo build`, from the command to the rustc processes. Paths are relative to `src/`.

1. **CLI.** `main` is at `bin/cargo/main.rs:26` and calls `cli::main` (`bin/cargo/cli.rs:24`, called at `main.rs:62`). The subcommand is found with `commands::builtin_exec` (`cli.rs:287`, `cli.rs:480`). `commands/build.rs:48` (`exec`) builds `CompileOptions` via `args.compile_options` (`build.rs:51`), then calls `ops::compile` (`build.rs:68`).

2. **Driver.** `ops/cargo_compile/mod.rs`: `compile` (`:135`) calls `compile_with_exec` (`:144`), which calls `compile_ws` (`:164`). `compile_ws` does two things:
   - It calls `create_bcx` (`:252`; call at `:36`) to produce the `BuildContext`.
   - It then calls `BuildRunner::new(&bcx)` (`:206`) followed by `build_runner.compile(exec)` (`:210`).

3. **Planning, inside `create_bcx`.**
   - Resolve: `ops::resolve_ws_with_opts` (`:329`, defined at `ops/resolve.rs:152`). It returns `WorkspaceResolve` (`ops/resolve.rs:96`), which holds `Resolve` (`resolver/resolve.rs:19`), `ResolvedFeatures` (`resolver/features.rs:61`) and `PackageSet` (`workspace/package.rs:316`).
   - Root units: `UnitGenerator::generate_root_units` (`ops/cargo_compile/unit_generator.rs:777`, called at `mod.rs:473`).
   - Dependency walk: `build_unit_dependencies` (`compiler/unit_dependencies.rs:89`, called at `mod.rs:506`). It fills the `UnitGraph`.
   - `BuildContext::new` (`mod.rs:686`).

4. **Execution.** `BuildRunner::compile` (`compiler/build_runner/mod.rs:175`) creates `JobQueue::new` (`:183`). For each root unit it calls the free function `compiler::compile` (`compiler/mod.rs:196`; call at `build_runner/mod.rs:200`). That function does the following:
   - It calls `fingerprint::prepare_init` (`mod.rs:236`).
   - It calls `fingerprint::prepare_target` (`mod.rs:245`) to get a `Job`.
   - It enqueues the job with `jobs.enqueue` (`mod.rs:329`), then recurses into dependencies (`mod.rs:335`).
   - `JobQueue::execute` (`job_queue/mod.rs:496`) drives the queue through `drain_the_queue` (`:815`).
   - The rustc command is built in `rustc` (`compiler/mod.rs:362`) and run through `Executor::exec` (trait at `mod.rs:134`; call at `mod.rs:500`).

**Key types**
- `CompileOptions`: `ops/cargo_compile/mod.rs:87`.
- `WorkspaceResolve`: `ops/resolve.rs:96`.
- `Unit` and `UnitInner`: `compiler/unit.rs:54` and `:60`. `UnitInterner` is at `:229`.
- `UnitGraph` is `HashMap<Unit, Vec<UnitDep>>` (`compiler/unit_graph.rs:19`). `UnitDep` is at `:23`.
- `BuildContext`: `compiler/build_context/mod.rs:52`.
- `BuildRunner`: `compiler/build_runner/mod.rs:41`. `CompilationFiles` (`compiler/build_runner/compilation_files.rs:130`) and `Layout` (`compiler/layout.rs:127`) give the output paths.
- `Fingerprint`: `compiler/fingerprint/mod.rs:636`.
- `Job` and `Work`: `compiler/job_queue/job.rs:12` and `:21`.
- `JobQueue`: `compiler/job_queue/mod.rs:163`.
- `Compilation` (the result): `compiler/compilation.rs:75`.

**Fresh or dirty decision.**
- `prepare_target` (`compiler/fingerprint/mod.rs:462`) calls `compare_old_fingerprint` (`:477`, defined at `:2019`).
- It returns `Job::new_fresh()` (`:502`) or `Job::new_dirty(write_fingerprint, reason)` (`:592`).
- `job.rs:107` defines `Freshness::{Fresh, Dirty(DirtyReason)}`.
- The new fingerprint is computed by `calculate` (`:1516`, memoized) and `calculate_normal` (`:1555`). Build-script runs go through `calculate_run_custom_build` (`:1730`).
- `Fingerprint::compare` (`:1080`) yields a `DirtyReason`: rustc changed, features changed, and so on.
- `check_filesystem` (`:1251`) does the mtime and dep-info check.
- `force_rebuild` is passed down from `BuildRunner::compile` (`mod.rs:200`).
- The `Fresh` or `Dirty` outcome also decides whether dependents rebuild. That handling is in the job queue (`job_queue/mod.rs`), and I did not read it.

Confidence: medium. I did not read the bodies of `check_filesystem`, `drain_the_queue` or `create_bcx`, so I did not confirm the order of their internals. I also did not look at build-script (`run-custom-build`) scheduling or at `Executor` implementations.