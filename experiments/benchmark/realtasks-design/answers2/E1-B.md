Scope: GlobalContext is defined at src/context/mod.rs:150 and is used in about 159 files. The layout is src/{context,compiler,ops,sources,workspace,util,diagnostics,bin/cargo}.

Groups (counts are rough greps):

1. Config values (about 150 call sites; the best candidate). The main entry points are `get` (context/mod.rs:1384), `get_string` (:863), `get_env`/`get_env_os` (:848/:856) and typed accessors such as `http_config` (:1230), `net_config` (:1244), `build_config` (:1249), `target_cfgs` (:1316), `doc_extern_map` (:1321) and `env_config` (:1260). Callers include bin/cargo/main.rs:148,157 (aliases), cli.rs:610, commands/install.rs:241, util/network/proxy.rs:23 and context/target.rs:185.
   - The split is half done. A private `ConfigReader` is already built at :809 from the config store, the env and `cli_unstable`.
   - Verdict: these can move. But `ConfigReader::new(&self.shell)` (:810) takes the shell, so reads emit warnings through it. The read-only struct would need a shell handle or a warning sink, which weakens "read-only".

2. Shell output (about 350 call sites). `shell()` is at :434. It is used all over diagnostics/rules, bin/cargo/commands, util and sources/registry, for example main.rs:66. Shell is a `Mutex<Shell>` (field :5), which is mutable and interior-mutable. Verdict: it cannot move, and it stays in GlobalContext. `extra_verbose` (:999) and `progress_config` (:1254) are display settings that could go either way.

3. Paths (about 170 call sites). `cwd` (:681), `cargo_home` (:370), `git_*_path` (:390-402), `registry_*_path` (:407-422), `target_dir` (:690), `build_dir` (:723) and `shared_storage_dir` (:816). Callers include bin/cargo/commands/build.rs:59. These are pure derivations from config and env. Verdict: these can move, if the read-only struct also holds `cwd` and `cargo_home`. `reload_cwd` (:657; called at cli.rs:52) and `set_search_stop_path` (:648) mutate state and cannot move.

4. Locks (about 48 call sites). `acquire_package_cache_lock` (:1420) is used at commands/clean.rs:223, compiler/build_runner/mod.rs:155,182 and compiler/future_incompat.rs:309. `assert_package_cache_locked` (:1399) is also in this group. The `CacheLocker` (field :61) is mutable shared state. Verdict: it cannot move.

5. Network/HTTP (about 56 call sites). `http()` (:1210; git_remote.rs:245), `http_async()` (:1223; ops/registry/mod.rs:149, sources/git/utils.rs:989), `network_allowed` (:1003), `offline_flag` (:1007) and `crates_io_source_id` (:1348). The HTTP clients are lazily created `OnceLock`s (fields :38, :64). Verdict: the clients cannot move, but the flag queries and `http_config` can.

6. Caches and mutable session state. `updated_sources` (:553; git_remote.rs:206,215 and ops/registry/cargo_publish.rs:410), `credential_cache` (:558), `registry_config` and `registry_credentials` (:570/:584; util/auth/mod.rs:41-42, util/credential/token.rs:32), `global_cache_tracker` (:1441; workspace/gc.rs:85) and `ws_roots` (:1461). All of these are Mutex or OnceLock fields. Verdict: they cannot move. Note that `registry_config` and `registry_credentials` do config reads but also cache their results, so they are mixed.

7. Lifecycle mutators. `configure` (:875; cli.rs:450, util/command_prelude.rs:1506), `set_env`, `set_locked`, `config_mut` (:641; commands/vendor.rs:64) and `load_config` (:1036). These cannot move. The read-only struct would be built from them after `configure`.

What it would touch:
- Every function that takes `&GlobalContext` only to read config would need a signature change if it were narrowed. That is the large mechanical part, mostly in ops/ and util/.
- Almost every consumer in the cache, lock, network and shell groups still needs the full GlobalContext.
- The simplest design is for `GlobalContext` to expose the read-only struct (`gctx.config_view()`). Do not remove the existing methods in the first pass.

Confidence: medium. I counted call sites with grep, not exactly. I did not check which individual callers use only config, and I did not read `ConfigReader` or the ConfigLoader beyond their signatures.