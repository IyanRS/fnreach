GlobalContext (src/context/mod.rs) is the crate's most widespread type. It appears in 397 signatures across 9 parts and has 84 methods. The read-only split would touch many call sites, but most of them are accessors or typed config getters.

**1. Config values (candidates for the read-only struct).**
- Raw getters: `get` (mod.rs:1384, 38 callers in 8 parts), `get_string` (:863), `get_cv_with_env` (:829), `config`, `config_reader` and `config_mut` (:631, :641, :809).
- Typed wrappers: `build_config` (:1249, 19 callers), `http_config`, `net_config`, `env_config`, `target_cfgs`, `target_applies_to_host` (:1330, 11 callers), `doc_extern_map`, `get_registry_index`, `registry_config`, `default_registry`, `get_tool`.
- Callers: aliases in src/bin/cargo/main.rs:148 and cli.rs:288, target info in compiler/build_context/target_info.rs:861, profiles in workspace/profiles.rs:1447, src/context/target.rs:88, and src/util/network/proxy.rs:23.
- Two exceptions are mutators: `config_mut` (vendor.rs:64) and `reload_rooted_at`/`reload_cwd` (install.rs:120, run.rs:187, cli.rs:52).
- `configure` (:875) both reads config and sets flags and the shell, so it stays on the full type.

**2. CLI flags and unstable gates (candidates).**
- `cli_unstable` (:995, about 100 callers), `extra_verbose`, `offline_flag`, `locked_flag`, `network_allowed` (git/source.rs:199), `lock_update_allowed`, `version_req_match_mode`, `warning_handling`.
- These are plain reads of state that `configure` sets once, so they could move to a read-only struct.

**3. Paths and environment (mostly candidates).**
- cwd (:681, 57 callers, e.g. install.rs:201 and compilation.rs:525), `cargo_home` (:370), `git_*_path` and `registry_*_path` (:390-:422, used in sources/git/source.rs and sources/registry/mod.rs:485), `shared_storage_dir`, `target_dir` (:690), `build_dir` (:723).
- Environment lookups: `get_env` and `get_env_os` (:848, :856, 23 and 18 callers).
- `cargo_exe`, `rustdoc` and `load_global_rustc` (:460) can spawn processes or write files, and `load_global_rustc` writes cache files. They are lazy and cached, so they need the full type.

**4. Shell output (cannot switch).**
- `shell()` (:434) has 201 callers. It returns a mutable `RefCell` borrow and writes to stderr/stdout, for example at cli.rs:293 and :323.
- The read-only struct would need its own `shell` handle, or each output site would keep the full type. This is the biggest blocker.

**5. Locks and caches (cannot switch).**
- `acquire_package_cache_lock` (:1420, 18 callers) and `try_acquire_package_cache_lock` write files, and `assert_package_cache_locked` has 12 callers. The lock code is in util/flock.rs:500.
- Mutable shared caches: `updated_sources` (git_remote.rs:206-215, cargo_publish.rs:410), `credential_cache` (util/auth/mod.rs:187), `global_cache_tracker`, `deferred_global_last_use` (9 callers), `ws_roots`.
- These use interior mutability, so they stay on the full type.

**6. Network and HTTP (cannot switch).**
- `http` and `http_async` (:1210, :1223) lazily create handles. They do net, thread and time effects, and they are used through util/network.
- Their settings (`http_config`, `net_config`) can move to the read-only struct.

**7. Credentials (cannot switch).**
- `registry_credentials` and `save_credentials` (:1596) write files. `registry_config` in src/util/auth/mod.rs:41 is read-only.

**Judgment.** Groups 1-3 are mostly read-only and could move. Groups 4-7 mutate state or have effects, so they need the full type. The practical cost is that every function taking `&GlobalContext` that mixes both kinds of use would need both structs. The heaviest users are `ops`, `workspace` and `compiler`, with `util` and `bin_cargo` also affected.

Confidence: medium. I did not read the method bodies. I did not count the 201 `shell()` callers or the per-part call sites for each group. I did not check whether the read-only methods only read state or can populate a lazy cache the first time they run.