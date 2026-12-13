Scope: about 351 `gctx: &GlobalContext` parameters across 136 files. Counts below come from grep. I read only the struct definition.

Method signatures: `get` at src/context/mod.rs:1384, `get_string` :863, `get_env`/`get_env_os` :848/:856, `get_registry_index` :1053, `default_registry` :427, `cli_unstable` :995.

**Groups (lines are the definition site unless noted):**

1. Config values (about 195 call sites in 70 files). `get::<T>` is used in src/context/target.rs:88,128, src/util/auth/mod.rs:116, src/sources/config.rs, src/workspace/profiles.rs and src/compiler/mod.rs. Typed lazy configs go through `http_config` (:1230), `net_config` (:1244) and `build_config` (:1249), for example src/util/network/http.rs:43,76,295 and src/util/network/retry.rs:102. Env reads are `get_env`. The struct holds a `OnceLock<ConfigStore>` (:156) and these typed config caches (:212-220). The reads all hang off `&self`. Candidate for the read-only struct.

2. Shell output (about 348 uses along with the paths/locks group; the `shell` field is at :154). The `shell()` method is at :434 and returns a `MutexGuard<Shell>`. Callers include src/compiler/job_queue/mod.rs (21 uses), cargo_install.rs (20), cargo_new.rs (15) and cargo_publish.rs (14). This group cannot move. Shell state is mutable behind a mutex, and the verbosity and color flags set by `configure` (:875) live with it. Config code also warns through it, so the config struct would need a shell handle anyway.

3. Paths and process context. `cwd()` is :681, `target_dir()` :690, `cargo_exe()` :489, and `cargo_home` is a field (:152). Callers are src/bin/cargo/commands/locate_project.rs, tree.rs and verify_project.rs. `cwd` determines config discovery, so it belongs with the read-only struct. The path helpers can follow it.

4. Flags (`frozen`, `locked` and `offline` at :173-179, and `cli_unstable` at :995). These are read-only after `configure`, so they can move. `cli_unstable` is merged from config (:183), so it is a config-derived value.

5. Mutating and reloading config. `configure` (:875) is called from src/bin/cargo/cli.rs:450 and src/util/command_prelude.rs:1506. `reload_rooted_at` (:670) is called from src/bin/cargo/commands/install.rs:120,123 and run.rs:187. `set_search_stop_path` (:648) is called at :1820. These need `&mut`. They would have to rebuild or replace the read-only struct, so they stay on GlobalContext, and any `Arc` or borrowed snapshot taken earlier would be stale after a reload.

6. Locks. `acquire_package_cache_lock` (:1420) is called from clean.rs:223, cargo_package/mod.rs:1041, cargo_vendor.rs:43, common_for_install_and_uninstall.rs:608,712, cargo_info/mod.rs:30, cargo_publish.rs:404, registry/mod.rs:124 and workspace/gc.rs:255. `assert_package_cache_locked` is at :1399. These cannot move. The state is `CacheLocker` (:210) and is shared mutable state.

7. Caches and session state. `updated_sources` (:553) is used at git_remote.rs:206,215 and cargo_publish.rs:410. `credential_cache` (:558) is used at util/auth/mod.rs:187,275,418. `registry_config` (:570) is cached at :208. `global_cache_tracker` (:1441) and `deferred_global_last_use` (:1449) are used at ops/resolve.rs:530, sources/registry/download.rs:49,104 and workspace/gc.rs:83,85. All of these are `Mutex`-protected mutable caches, so they cannot move.

8. Network/HTTP. `http()` (:1210) is called at git_remote.rs:245, and `http_async` is a field (:213). The curl handle is lazily built from config and held in a `OnceLock<Mutex<Easy>>` (:187). It cannot move as a handle. The config values it reads (group 1) can.

9. Also on the struct: `jobserver` (:181), `invocation_instant` and `invocation_time` (:193-197). The timing fields are read-only and could move or stay.

**Judgment:** Groups 1, 3 (cwd and paths) and 4 can switch to the read-only struct. Groups 2, 5, 6, 7 and 8 cannot. In practice, most functions that take `&GlobalContext` also call `shell()`, so many signatures would take both structs or keep the full one. The config readers that benefit most are the lint rules under src/diagnostics/rules/*, src/workspace/profiles.rs, src/context/target.rs and the `get` calls in src/util/network/*.

Confidence: medium. I did not verify per-call-site line numbers for every config user, the `get` laziness semantics (ConfigStore internals), or whether `unstable_flags` is mutated after construction. I also did not check how lints depend on `shell`.