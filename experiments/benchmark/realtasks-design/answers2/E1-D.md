**What a read-only split would touch.** GlobalContext (src/context/mod.rs:150) has 84 methods and appears in 397 signatures across 9 parts (ops, workspace, compiler, sources, util, bin_cargo, diagnostics, resolver, context). The usage groups below are ordered by how many call sites each has.

**1. Shell output (not movable).** `shell()` has about 201 callers (mod.rs:434), for example cli.rs:293 and cli.rs:323. It wraps `Mutex<Shell>` (mod.rs:154), which is mutable state. `debug_assert_shell_not_borrowed` is used at flock.rs:427 and workspace/registry.rs:253.

**2. Config values (can switch).**
- `get` (mod.rs:1384) has 38 callers in 8 parts, for example cli.rs:610, install.rs:241, cargo_new.rs:727, cargo_publish.rs:290, sources/config.rs:62, open.rs:18, gc.rs:268, source_id.rs:290, workspace.rs:526 and context/target.rs:58-182.
- Other lookups in this group are `get_string` (main.rs:148, proxy.rs:23), `get_cv_with_env` (cargo_config.rs:66, profiles.rs:1447), `config()` and `config_reader()` (target.rs:107, 185), `paths_overrides` (resolve.rs:543), `get_registry_index` (rustdoc.rs:98) and `get_tool`.
- The cached typed sections are `build_config` (19 callers, for example build.rs:56), `net_config`, `http_config` (oxide.rs:287), `env_config` (fingerprint/mod.rs:974), `target_cfgs`, `target_applies_to_host` (11 callers), `doc_extern_map`, `future_incompat_config`, `warning_handling` (job_queue/mod.rs:627) and `progress_config` (progress.rs:57).
- All of these take `&self` and fill `OnceLock` caches (mod.rs:156-220). The read-only struct would need to own `config`, `credentials_config`, `env`, `cwd` and those OnceLocks. It would also have to carry the `-Z` flags, because `get` and `cli_unstable` are intertwined.
- `configure` (mod.rs:875, called at cli.rs:450 and command_prelude.rs:1506) and `reload_cwd` and `reload_rooted_at` (install.rs:120, run.rs:187) are writers. `config_mut` (vendor.rs:64) is also a writer. They must stay on the full type or become builders.

**3. Flags, environment and paths (can switch).**
- Flags: `cli_unstable` (100 callers, for example build.rs:64), `extra_verbose` (compilation.rs:236), `network_allowed` (git/source.rs:199), `offline_flag`, `locked_flag` (lockfile.rs:57), `lock_update_allowed` (lockfile.rs:230) and `version_req_match_mode` (resolve.rs:713).
- Environment: `get_env` (23 callers, for example target_info.rs:824) and `get_env_os` (18 callers, for example main.rs:353).
- Paths: `cwd` (57 callers), `cargo_home`, `target_dir` (workspace.rs:233), `build_dir` (workspace.rs:234) and the registry and git path helpers (git/source.rs:186, registry/mod.rs:485, global_cache_tracker.rs:563-568). `shared_storage_dir` also belongs here.

**4. Locks and caches (not movable).**
- Package cache locks: `acquire_package_cache_lock` (18 callers, for example clean.rs:223 and build_runner/mod.rs:155), `assert_package_cache_locked` (12 callers, for example git/source.rs:259 and download.rs:38) and `try_acquire_package_cache_lock` (gc.rs:75).
- Global cache tracker: `global_cache_tracker` (gc.rs:85) and `deferred_global_last_use` (resolve.rs:530).
- Mutable maps behind Mutexes: `updated_sources` (git_remote.rs:206-215), `credential_cache` (auth/mod.rs:187, 275, 418), `registry_config` and `ws_roots` (parser/mod.rs:95).
- These touch the filesystem or interior-mutable state.

**5. Network and HTTP (not movable).** `http` (git_remote.rs:245) and `http_async` (ops/registry/mod.rs:149, git/utils.rs:989) lazily build clients, and `disables_multiplexing_for_bad_curl` (mod.rs:1791) is part of that setup. `http_config` and `net_config` only read, so they could move.

**6. Credentials (mixed).** `registry_credentials` (auth/mod.rs:42, token.rs:32) and `registry_config` read config. `save_credentials` (mod.rs:1596, token.rs:50) writes the filesystem, so it must stay on the full type.

**7. Tools and process (partly movable).** `load_global_rustc` has 14 callers (cli.rs:75, target_info.rs:1002, cargo_add/mod.rs:918). It spawns rustc and writes a cache (process and fs.write effects), so it stays on the full type. `rustdoc` and `cargo_exe` only resolve paths and could move. `jobserver_from_env` (main.rs:324, build_config.rs:79) is process-global.

**8. Timing (can switch).** `invocation_instant` (timings/mod.rs:86) and `invocation_time` (logger.rs:127).

**Verdict.**
- Groups 2, 3 and 8, plus the pure readers in groups 6 and 7, could move to the read-only struct. This is most of `get`'s 38 callers.
- Groups 1, 4 and 5, plus the writers and `load_global_rustc`, must keep the full GlobalContext.
- The hard part is that many functions use both kinds, for example `Workspace::new`, source_id.rs and target_info.rs. Their signatures would need both types, or a handle that derefs to the read-only one.
- I counted no caller totals for the full 397 signatures.

Confidence: medium. I did not verify, by reading the code, that the `get` OnceLock caches can be separated from the `-Z` flags state. I also did not count every call site by hand, and I did not check the other callers of `get` beyond those listed.