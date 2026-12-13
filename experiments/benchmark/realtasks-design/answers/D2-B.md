`cargo build` runs in five stages, from the subcommand down to the rustc processes.

**1. CLI.** `build::exec` (src/bin/cargo/commands/build.rs:48) is reached through `builtin_exec`, a `match cmd` over 39 subcommands (src/bin/cargo/commands/mod.rs:49). It builds a `Workspace` and a `CompileOptions` (src/ops/cargo_compile/mod.rs:87, constructor at :113). It then calls `ops::compile(&ws, &opts)` (build.rs:68).

**2. Driver.** `compile` (src/ops/cargo_compile/mod.rs:135) calls `compile_with_exec` (:144), which calls `compile_ws` (:164). `compile_ws` does three things:
- it calls `create_bcx` (:252);
- it then calls `BuildRunner::new(&bcx)` (:42 of the `compile_ws` body, which starts at :164);
- it finally calls `build_runner.compile(exec)`.

**3. Planning.** `create_bcx` (src/ops/cargo_compile/mod.rs:252) goes through these steps:
- It resolves dependencies with `ops::resolve_ws_with_opts` (src/ops/resolve.rs:152), called at src/ops/cargo_compile/mod.rs:329. This returns a `WorkspaceResolve` (src/ops/resolve.rs:96), which wraps `PackageSet` and `Resolve`.
- It builds the root units with `UnitGenerator::generate_root_units` (src/ops/cargo_compile/unit_generator.rs:777), called at :473.
- It expands the dependency graph with `build_unit_dependencies` (src/compiler/unit_dependencies.rs:89), called at :506.
- It assembles a `BuildContext` (src/compiler/build_context/mod.rs:52, constructor at :99), called at :686.

**4. Execution.** `BuildRunner::compile` (src/compiler/build_runner/mod.rs:175) takes the package-cache lock and creates a `JobQueue`. It then runs `prepare_units`, `prepare` and `custom_build::build_map`. For each root unit it calls `compiler::compile` (src/compiler/mod.rs:196) at :200 or so. `queue.execute` (build_runner/mod.rs:214, defined at src/compiler/job_queue/mod.rs:496) then runs the jobs. `drain_the_queue` (job_queue/mod.rs:815) and `handle_event` (:622) run the loop.

**5. rustc.** `compiler::rustc` (src/compiler/mod.rs:362) builds the command with `prepare_rustc` (:866) and runs it through `exec.exec` (:500), which spawns rustc. Build scripts go through `custom_build::prepare` (src/compiler/custom_build.rs:291).

**Key types**
- `GlobalContext` (src/context/mod.rs) holds config and is the most widely used type.
- `Workspace` is in src/workspace/workspace.rs.
- `Resolve` is in src/resolver/resolve.rs.
- `Unit` is a thin wrapper (src/compiler/unit.rs:54) around `UnitInner` (:60).
- `UnitDep` (src/compiler/unit_graph.rs:23) is an edge of the unit graph.
- `BuildContext` (src/compiler/build_context/mod.rs:52) is the immutable plan.
- `BuildRunner` (src/compiler/build_runner/mod.rs:41) is the mutable state of the build.
- `Job` (src/compiler/job_queue/job.rs:12) carries `Work` and a `Freshness` (:107), which is `Fresh` or `Dirty`.
- `JobQueue` is at src/compiler/job_queue/mod.rs:163.
- `Fingerprint` is at src/compiler/fingerprint/mod.rs:636.
- `Compilation` (src/compiler/compilation.rs:75) is the result.

**Fresh or dirty decision**
- `fingerprint::prepare_target` (src/compiler/fingerprint/mod.rs:462) makes the decision. It calls `calculate` (:1516), which dispatches to `calculate_normal` (:1555) or `calculate_run_custom_build` (:1730).
- It then calls `compare_old_fingerprint` (:2019), at :477. This compares the new fingerprint with the one on disk via `Fingerprint::compare` (:1080), which returns a `DirtyReason`. `force` (`--force-rebuild` or the executor) also makes the unit dirty.
- `StaleItem` (:861) records file-level staleness. `find_stale_file` (:2156 and following) does the mtime or checksum checks.
- It returns `Job::new_fresh` (:502) or `Job::new_dirty` (:592).
- `compiler::compile` reads `job.freshness().is_dirty()` (src/compiler/mod.rs:~250). A dirty unit gets `rustc(...)` and `link_targets`. A fresh unit only replays the cached output (`replay_output_cache`).

Confidence: medium. I did not read function bodies in depth, and I did not check the exact line of the `compile` call inside the `BuildRunner::compile` loop (about :200). I did not verify the definition lines of `GlobalContext`, `Workspace` and `Resolve` (I only know their modules), the `Executor` trait, or the layout and locking details.