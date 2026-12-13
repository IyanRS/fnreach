Splitting config lookups out of GlobalContext (GC) would touch about 390 functions across 9 parts. Few of them would need to change, because most uses are not config lookups.

Where the struct is today: `GlobalContext` is at src/context/mod.rs:150. Its config state is `config: OnceLock<ConfigStore>` and `credentials_config` (:156-158), plus cached typed configs `http_config`, `net_config`, `build_config`, `target_cfgs`, `env_config` and others (:212-220). `get` is at :1384 and just calls `config_reader()?.get(..)`. There is already a `config_reader()` at :809, used at src/context/target.rs:185. That suggests the read-only type partly exists.

Functions that take GC: ops 87, bin_cargo 65 (44 as `&mut`), workspace 60, sources 58, util 52, diagnostics 36, compiler 18. It is also held as a field in 38 structs, for example `BuildContext.gctx` and `Compilation.gctx`.

**Groups**

1. **Config values** (could switch):
   - Direct lookups: `get` (:1384, 28 callers), `get_string` (:863), `get_cv_with_env` (:829), `get_registry_index` (:1053), `default_registry` (:427), `check_registry_index_not_set` (:1071).
   - Typed accessors: `build_config` (:1249, 19 callers), `http_config` (:1230), `net_config` (:1244), `env_config` (:1260), `target_cfgs` (:1316), `future_incompat_config`, `progress_config`, `paths_overrides` (:1187).
   - Callers: src/bin/cargo/main.rs:148, src/compiler/build_context/target_info.rs:861, src/sources/git/utils.rs:712, src/workspace/parser/mod.rs:2220.
   - These only read, but the lazy `OnceLock` caches fill in on first use through `&self` (:1251), so the read-only struct must own those caches. The env snapshot (`get_env`, :848, 23 callers) is read-only too.
2. **Shell output** (could not): `shell()` (:434) has 201 callers in all 9 parts, for example src/bin/cargo/cli.rs:293. It sits behind a Mutex and is used everywhere for warn and status output. `extra_verbose` (:999) and `debug_assert_shell_not_borrowed` (:443, used at src/util/flock.rs:427) belong here too. It is not config.
3. **Paths** (could): `cwd` (:681, 57 callers), `cargo_home` (:370), `git_*_path`, `registry_*_path` (:407-422), `target_dir` (:690), `build_dir` (:723), and `shared_storage_dir` (:816). These are used by src/sources/git/source.rs:186 and src/workspace/global_cache_tracker.rs:563. They are read-only. `target_dir` derives from config, so it would go with it.
4. **Locks** (could not): `acquire_package_cache_lock` (:1420, 18 callers in bin_cargo, compiler, ops and workspace) and `assert_package_cache_locked` (:1399, 12 callers in sources and workspace). Both use `package_cache_lock` and write to disk. The lock and its assertion must be one object, and `CacheLock<'_>` borrows GC.
5. **Network/HTTP** (mixed): `http_async` (:1223, 5 callers) creates the client on first use, and `http` (:1210) creates the curl handle. They are held in `OnceLock`s with net, thread and time effects, so they stay on GC. `http_config` and `net_config` are plain config reads, so they could move (src/sources/git/oxide.rs:287).
6. **Caches** (could not): `updated_sources` (:553), `credential_cache` (:558, src/util/auth/mod.rs:187), `registry_config` (:570), `global_cache_tracker` and `deferred_global_last_use` (:1449). These are Mutex-guarded mutable state.
7. **Process/tooling**: `load_global_rustc` (:460, 14 callers), `rustdoc` (:453), `cargo_exe` (:489), `jobserver_from_env` (:1206), `get_tool` (:1136). They run subprocesses or cache results, so they would stay.
8. **Mutating setup** (could not): `configure` (:875, called at src/bin/cargo/cli.rs:450), `reload_rooted_at` (:670, used at src/bin/cargo/commands/install.rs:120), `reload_cwd` (:657), and `config_mut` (:641, used at src/bin/cargo/commands/vendor.rs:64). Only bin_cargo and `new_gctx_for_completions` (src/util/command_prelude.rs:1493) take `&mut GC`.
9. **Flags**: `cli_unstable` (:995, 100 callers), `network_allowed` (:1003), `offline_flag`, `locked_flag` and `lock_update_allowed` (:1021-1025). They are read-only after `configure` but come from CLI flags merged with config. They could go to the read-only struct, with `cli_unstable` the largest single migration.

**Judgement**: Groups 1, 3 and 9 can switch. Groups 2, 4, 6, 7 and 8 stay on GC. The cost is that every struct holding `gctx` (`BuildContext`, `Compilation`, `Workspace::gctx` at src/workspace/workspace.rs:449) would need both handles. Alternatively GC could hold or deref to the read-only struct, which keeps most call sites unchanged.

Confidence: medium. I did not read function bodies beyond `get` and the lock functions. I did not count which call sites use only config methods, so the number of functions that could change is unknown.