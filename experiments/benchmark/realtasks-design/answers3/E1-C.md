Splitting config lookups out of GlobalContext (src/context/mod.rs) touches about 390 functions that take a GlobalContext, and 38 structs hold one as a `gctx` field. The struct is a grab-bag, so the split is easy for most readers and hard for a few. Config reads already go through an inner reader (`get` at mod.rs:1384 calls `config_reader()` at mod.rs:809), which is the natural seam.

**Groups by use**

1. **Shell output.** `shell()` (mod.rs:434) has about 200 callers in all 9 parts. `extra_verbose` (:999) has 11. Heaviest users: bin/cargo (cli.rs:293, 323), compiler/compilation.rs:236 and ops. Output is stateful and goes through a mutable shell, so it cannot move to a read-only struct.
2. **Config values and CLI flags (the split candidate).**
   - `get` has 28 callers in 8 parts. `get_string` (:863) is used at bin/cargo/main.rs:148 and util/network/proxy.rs:23.
   - `cli_unstable()` (:995) has about 100 callers (bin/cargo/cli.rs:341, commands/build.rs:64).
   - Typed configs: `build_config` (:1249, 14 callers), `net_config`, `http_config`, `env_config` and `target_applies_to_host` (:1330, compiler), `get_registry_index` (:1053), `warning_handling` (:1457), `paths_overrides` (:1187, ops/resolve.rs:543), `get_cv_with_env` (:829, ops/cargo_config.rs:66, workspace/profiles.rs:1447).
   - Flags: `offline_flag`, `locked_flag`, `lock_update_allowed`, `network_allowed` (:1003–1025).
   - These can switch if `cli_unstable` and the flags move too. Several are lazy `OnceLock` caches (struct fields near mod.rs:215), which are fine behind `&`.
3. **Environment.** `get_env` (:848, 22 callers) and `get_env_os` (:856, 13 callers) read a snapshot. They can switch (main.rs:353, compilation.rs:426). `env()` is used by ops/cargo_config.rs:104.
4. **Paths.** `cwd` has about 50 callers (commands/build.rs:59, compilation.rs:525). `cargo_home` is at :370 and the git and registry paths at :390–422 (sources/git/source.rs:186, sources/registry/*, workspace/global_cache_tracker.rs:563). `target_dir` (:690), `build_dir` (:723) and `shared_storage_dir` (:816) are used by workspace/workspace.rs:233. These are read-only values, so they could switch, but `cwd` and `cargo_home` change on reload (see "Cannot switch").
5. **Locks.** `acquire_package_cache_lock` (:1420, 18 callers in bin_cargo, compiler, ops and workspace) and `assert_package_cache_locked` (:1399, sources and workspace). These use the `package_cache_lock` field (:~203). The lock takes `self` and is process-wide state with disk effects, so it cannot switch.
6. **Mutable caches.** `updated_sources` (:553, sources/registry/git_remote.rs:206), `credential_cache` (:558, util/auth/mod.rs:187), `registry_config` and `registry_credentials` (:570, :584), `ws_roots` (:1461), `global_cache_tracker` (:1441) and `deferred_global_last_use` (:1449). These are `Mutex` or `OnceLock` shared state. They are interior-mutable, so a read-only struct could still hold them, but they are not config lookups and are better left in the context.
7. **Network and HTTP.** `http` (:1210, sources/registry/git_remote.rs:245) and `http_async` (:1223, ops/registry/mod.rs:149, sources/git/utils.rs:989; effects net, thread, time). This is a lazily built client, so it stays.
8. **Process and toolchain.** `load_global_rustc` (:460, 14 callers: bin/cargo/cli.rs:75, compiler/build_context/target_info.rs:1002), `rustdoc` (:453), `cargo_exe` (:489), `get_tool` (:1136) and `jobserver_from_env` (:1206). These run processes or read env and fs on first use. They use config, but they are not pure lookups, so they stay.

**Cannot switch**
- `configure` (:875), `reload_cwd` (:657), `reload_rooted_at` (:670), `config_mut` (:641) and `GlobalContext::default` (:361). All 44 `&mut` takers in bin_cargo are here (Exec::exec at cli.rs:490, configure_gctx at cli.rs:407, expand_aliases at cli.rs:281), and vendor.rs:64 and install.rs:120–123 mutate the context.
- All shell, lock, HTTP, cache and process users (groups 1, 5–8).

**Can switch**
- ops (87 takers) and workspace (60) take `&GlobalContext` only. They use `cli_unstable` heavily but also `shell()` and locks, so they would need both types or a facade.
- sources and diagnostics could take the read-only struct mostly, except for `shell`, caches and locks.
- Pure-config helpers such as context/target.rs:107 and :185 (`config()`, `config_reader()`) can move cleanly.

**Biggest cost:** the 38 `gctx` struct fields (for example BuildContext, Compilation, Timings) would hold both types, or hold the full context and hand out a config view.

Confidence: medium. I read only the struct fields and the lines around :1384–1460. I did not read the other method bodies. Part names and caller counts come from the call graph. I did not verify whether `cli_unstable` or `cwd` can be made immutable after `configure` and `reload_*`.