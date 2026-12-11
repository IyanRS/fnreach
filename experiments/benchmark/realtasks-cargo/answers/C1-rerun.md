# Question

We are going to add a parameter to `Filesystem::open_rw_exclusive_create` (src/util/flock.rs). List every call site that has to change (file:line and the function it is in). Then, for the call site in src/ops/cargo_doc.rs and the one in src/context/mod.rs, say which `cargo` subcommands (the files in src/bin/cargo/commands/) can reach it, and give one chain of calls from the subcommand's `exec` function to the call site for each subcommand you name (function names in order, with the file:line of each call).

(Each answer was limited to 350 words.)

# Answer A

**Call sites to change** (`open_rw_exclusive_create`, defined src/util/flock.rs:238). Each entry gives file:line and the enclosing function:
- src/compiler/future_incompat.rs:168, `OnDiskReports::save_report`
- src/compiler/layout.rs:182 and :208, both in `Layout::new`
- src/context/mod.rs:1628, `save_credentials`
- src/ops/cargo_doc.rs:141, `merge_cross_crate_info`
- src/ops/cargo_package/mod.rs:171 `create_package`, :227 `package`, :1136 `TmpRegistry::new`, :1170 and :1243 `TmpRegistry::add_package`
- src/ops/common_for_install_and_uninstall.rs:105 and :107, `InstallTracker::load`
- src/ops/lockfile.rs:106, `write_pkg_lockfile`
- src/util/cache_lock.rs:291, `RecursiveLock::lock_exclusive_blocking`
- src/util/logger.rs:36, `FileLogger::maybe_new`

That is 16 sites. src/util/cache_lock.rs:327 calls `try_open_rw_exclusive_create`, a different function (flock.rs:260), so it is not one of them.

**src/ops/cargo_doc.rs:141** is reached by two subcommands.
- `doc`: `commands::doc::exec` calls `ops::doc` (src/bin/cargo/commands/doc.rs:76). `doc` (src/ops/cargo_doc.rs:63) calls `merge_cross_crate_info`. That call is only made when `cli_unstable().rustdoc_mergeable_info` is set and the output is not JSON. `merge_cross_crate_info` calls the target at :141, inside a `for (kind, fingerprint)` loop.
- `rustdoc`: `commands::rustdoc::exec` calls `ops::doc` (src/bin/cargo/commands/rustdoc.rs:87), then the same chain as above.
- No other subcommand reaches `ops::doc`.

**src/context/mod.rs:1628** is reached by `login` and `logout`, and probably by other subcommands that log in or out.
- `login`: `commands::login::exec` calls `ops::registry_login` (src/bin/cargo/commands/login.rs:47). That calls `auth::login` (src/ops/registry/cargo_login.rs:62). That calls `credential_action` (src/util/auth/mod.rs:516). That calls `TokenCredential::perform` (src/util/auth/mod.rs:365). `perform` calls `save_credentials` under `Action::Login` (src/util/credential/token.rs:50). `save_credentials` calls the target (src/context/mod.rs:1628).
- `logout`: `commands::logout::exec` calls `ops::registry_logout` (src/bin/cargo/commands/logout.rs:23). That calls `auth::logout` (src/ops/registry/cargo_logout.rs:18). That calls `credential_action` (src/util/auth/mod.rs:484). From there the chain is the same as `login`, except `perform` calls `save_credentials` under `Action::Logout` (src/util/credential/token.rs:66).
- The call at src/util/auth/mod.rs:365 is a dynamic call with 3 possible targets. Whether `TokenCredential` is chosen depends on the configured credential provider. The default `cargo:token` provider is the usual case.
- The call graph also shows `auth_token`, `publish`, `owner`, `search` and `yank` as possible transitive callers of `save_credentials` (232 functions in all), but I did not chase those chains. Only `login` and `logout` are traced above.

Confidence: medium. I did not check which provider `credential_action` selects at runtime. I did not trace the other possible `save_credentials` paths (`publish`, `owner`, `yank`, `search`). I did not trace `package`, `install` or `update`, which also reach the other call sites. The call-site list comes from a grep of src/ plus the call graph. It excludes test code and any other crates in the workspace.

# Answer B

**Call sites of `Filesystem::open_rw_exclusive_create` (src/util/flock.rs:238) that must change** (call line, enclosing function):
1. src/compiler/future_incompat.rs:168, `OnDiskReports::save_report`
2. src/compiler/layout.rs:182 and :208, `Layout::new`
3. src/context/mod.rs:1628, `save_credentials`
4. src/ops/cargo_package/mod.rs:171, `create_package`
5. src/ops/cargo_package/mod.rs:227, `package`
6. src/ops/cargo_package/mod.rs:1136, `TmpRegistry::new`
7. src/ops/cargo_package/mod.rs:1170 and :1243, `TmpRegistry::add_package`
8. src/ops/common_for_install_and_uninstall.rs:105 and :107, `InstallTracker::load`
9. src/util/cache_lock.rs:291, `RecursiveLock::lock_exclusive_blocking`
10. src/util/logger.rs:36, `FileLogger::maybe_new`
11. src/ops/cargo_doc.rs:141, `merge_cross_crate_info`
12. src/ops/lockfile.rs:106, `write_pkg_lockfile`

That is 15 call lines in 12 functions. The tool marked the cargo_doc.rs:141 and lockfile.rs:106 links as matched by method name only. I read cargo_doc.rs:141 and confirmed the receiver is a `Filesystem`. I did not read lockfile.rs:106.

**src/ops/cargo_doc.rs:141** is reached only from `ops::doc` (cargo_doc.rs:63). That call runs only if `rustdoc_mergeable_info` is enabled and the output format is not JSON (cargo_doc.rs:62). Two subcommands reach it:
- `doc`: `commands::doc::exec` → `ops::doc` (src/bin/cargo/commands/doc.rs:76) → `merge_cross_crate_info` (src/ops/cargo_doc.rs:63) → `open_rw_exclusive_create` (src/ops/cargo_doc.rs:141).
- `rustdoc`: `commands::rustdoc::exec` → `ops::doc` (src/bin/cargo/commands/rustdoc.rs:87) → `merge_cross_crate_info` (src/ops/cargo_doc.rs:63) → `open_rw_exclusive_create` (src/ops/cargo_doc.rs:141).

**src/context/mod.rs:1628** (`save_credentials`) is reached through `TokenCredential::perform`, which calls it only in the `Action::Login` arm (src/util/credential/token.rs:50) and the `Action::Logout` arm (token.rs:66). Two subcommands reach it:
- `login`: `commands::login::exec` → `registry_login` (src/bin/cargo/commands/login.rs:47) → `auth::login` (src/ops/registry/cargo_login.rs:62) → `credential_action` (src/util/auth/mod.rs:516) → `TokenCredential::perform` (src/util/auth/mod.rs:365) → `save_credentials` (src/util/credential/token.rs:50).
- `logout`: `commands::logout::exec` → `registry_logout` (src/bin/cargo/commands/logout.rs:23) → `auth::logout` (src/ops/registry/cargo_logout.rs:18) → `credential_action` (src/util/auth/mod.rs:484) → `TokenCredential::perform` (src/util/auth/mod.rs:365) → `save_credentials` (src/util/credential/token.rs:66).

The call at src/util/auth/mod.rs:365 is dynamic: `provider.perform` has three possible targets. It reaches `TokenCredential::perform` only when the provider is `cargo:token`, the default (src/util/auth/mod.rs:341-342).

Other commands (`publish`, `owner`, `yank`, `search`) reach `credential_action` through `auth_token`. They do not run the `Login` or `Logout` arms, so I excluded them.

Confidence: medium. I did not verify the following:
- Whether any call to this function exists in test code, other workspace crates or macros, since the tool excludes them.
- The `lockfile.rs:106` receiver type.
- Which other subcommands reach the other call sites. I only traced `doc`, `rustdoc`, `login` and `logout`.
- Whether the default provider list always includes `cargo:token` for login and logout.

# Answer C

Call sites of `Filesystem::open_rw_exclusive_create`, defined at src/util/flock.rs:238. All paths are under src/.
1. compiler/future_incompat.rs:168, in `save_report`
2. compiler/layout.rs:182, in `new`
3. compiler/layout.rs:208, in `new`
4. context/mod.rs:1628, in `save_credentials`
5. ops/cargo_doc.rs:141, in `merge_cross_crate_info`
6. ops/cargo_package/mod.rs:171, in `create_package`
7. ops/cargo_package/mod.rs:227, in `package`
8. ops/cargo_package/mod.rs:1136, in `new` (the temporary registry)
9. ops/cargo_package/mod.rs:1170, in `add_package`
10. ops/cargo_package/mod.rs:1243, in `add_package`
11. ops/common_for_install_and_uninstall.rs:105, in `InstallTracker::load`
12. ops/common_for_install_and_uninstall.rs:107, in the same `load`
13. ops/lockfile.rs:106, in `write_pkg_lockfile`
14. util/cache_lock.rs:291, in `lock_exclusive_blocking`
15. util/logger.rs:36, in `maybe_new`

`try_open_rw_exclusive_create` (util/flock.rs:260, called at util/cache_lock.rs:327) is a separate function. It only needs to change if you give it the parameter too. The doc comment at util/flock.rs:256 links to the function, but that is not a call.

**cargo_doc.rs:141** is reached by two subcommands, `doc` and `rustdoc`.
- `doc`:
  - `exec` (bin/cargo/commands/doc.rs:54) calls `ops::doc` at doc.rs:76.
  - `doc` (ops/cargo_doc.rs:58) calls `merge_cross_crate_info` at cargo_doc.rs:63.
  - That call sits inside `if cli_unstable().rustdoc_mergeable_info && !wants_json_doc` (cargo_doc.rs:61-62).
  - `merge_cross_crate_info` makes the lock call at cargo_doc.rs:141.
- `rustdoc`:
  - `exec` (bin/cargo/commands/rustdoc.rs:55) calls `ops::doc` at rustdoc.rs:87.
  - The rest is the same as for `doc`.

**context/mod.rs:1628** (`save_credentials`) has two callers, both in `perform` in util/credential/token.rs. They are the Login action at token.rs:50 and the Logout action at token.rs:66. Two subcommands reach them, `login` and `logout`.
- `login`:
  - `exec` (bin/cargo/commands/login.rs:28) calls `ops::registry_login` at login.rs:47.
  - `registry_login` (ops/registry/cargo_login.rs:21) calls `auth::login` at cargo_login.rs:62.
  - `login` (util/auth/mod.rs:509) calls `credential_action` at auth/mod.rs:516.
  - `credential_action` (auth/mod.rs:316) calls `provider.perform` at auth/mod.rs:365.
  - For the built-in `cargo:token` provider this is `TokenCredential::perform` (util/credential/token.rs:20). The provider is chosen at about auth/mod.rs:342.
  - `perform` calls `context::save_credentials` at token.rs:50.
- `logout`:
  - `exec` (bin/cargo/commands/logout.rs:16) calls `ops::registry_logout` at logout.rs:23.
  - `registry_logout` (ops/registry/cargo_logout.rs:13) calls `auth::logout` at cargo_logout.rs:18.
  - `logout` (auth/mod.rs:483) calls `credential_action` at auth/mod.rs:484.
  - `credential_action` calls `perform` at auth/mod.rs:365, then token.rs:66 calls `save_credentials`.

This path only runs when the `cargo:token` provider is the one selected. A different credential provider does not reach `save_credentials`.

Confidence: medium-high. I grepped every `.rs` file in src/ for the call sites. I did not check whether other subcommands reach `ops::doc` or `auth::login` indirectly. The only `ops::doc` callers I found were `doc` and `rustdoc`, and I did not search for other `auth::login` callers. I did not read the bodies of the intermediate functions in full. I did not check tests, benches, crates/ or other workspace members outside src/.

# Answer D

Call sites that must change (14 callers of `open_rw_exclusive_create`; definition at src/util/flock.rs:238). Each line gives the call line, then the enclosing function:
- src/compiler/future_incompat.rs:168, `save_report`
- src/compiler/layout.rs:182 and :208, `Layout::new` (the function-finding script reported `new` at line 140 for both)
- src/context/mod.rs:1628, `save_credentials`
- src/ops/cargo_doc.rs:141, `merge_cross_crate_info`
- src/ops/cargo_package/mod.rs:171, `create_package`
- src/ops/cargo_package/mod.rs:227, `package`
- src/ops/cargo_package/mod.rs:1136, `new` (the `new(gctx, root, upstream)` at :1134)
- src/ops/cargo_package/mod.rs:1170 and :1243, `add_package` (fn at :1157)
- src/ops/common_for_install_and_uninstall.rs:105 and :107, `InstallTracker::load`
- src/ops/lockfile.rs:106, `write_pkg_lockfile`
- src/util/cache_lock.rs:291, `lock_exclusive_blocking`
- src/util/logger.rs:36, `FileLogger::maybe_new`

`try_open_rw_exclusive_create` (flock.rs:260, called at cache_lock.rs:327) is a separate function. It only needs a change if you want it to take the parameter too.

**src/ops/cargo_doc.rs:141** (`merge_cross_crate_info`)
It is called only at cargo_doc.rs:63, inside `ops::doc`. That call is guarded by `rustdoc_mergeable_info && !wants_json_doc` (cargo_doc.rs:62). Two subcommands reach `ops::doc`:
- `doc`: commands/doc.rs `exec` (:54) -> `ops::doc` (doc.rs:76) -> `merge_cross_crate_info` (src/ops/cargo_doc.rs:63) -> `open_rw_exclusive_create` (cargo_doc.rs:141)
- `rustdoc`: commands/rustdoc.rs `exec` (:55) -> `ops::doc` (rustdoc.rs:87) -> `merge_cross_crate_info` (cargo_doc.rs:63) -> call site (cargo_doc.rs:141)

**src/context/mod.rs:1628** (`save_credentials`)
It is called only from src/util/credential/token.rs:50 (Login) and :66 (Logout), both inside `TokenCredential::perform`. It is reached through the credential-provider dispatch, which is the `cargo:token` provider (auth/mod.rs:342). The dispatch calls `provider.perform` at src/util/auth/mod.rs:365. Two subcommands reach it:
- `login`: commands/login.rs `exec` (:28) -> `ops::registry_login` (login.rs:47) -> `auth::login` (src/ops/registry/cargo_login.rs:62) -> `credential_action` (src/util/auth/mod.rs:516) -> `TokenCredential::perform` (auth/mod.rs:365) -> `context::save_credentials` (src/util/credential/token.rs:50) -> `open_rw_exclusive_create` (context/mod.rs:1628)
- `logout`: commands/logout.rs `exec` -> `ops::registry_logout` (logout.rs:23) -> `auth::logout` (src/ops/registry/cargo_logout.rs:18) -> `credential_action` (auth/mod.rs:484) -> `perform` (auth/mod.rs:365) -> `save_credentials` (token.rs:66) -> call site (context/mod.rs:1628)

Other subcommands may reach these sites. For example, `publish` or `owner` might use `auth::login`-style paths, and other commands call `ops::doc`. I only searched callers of `ops::doc`, `save_credentials` and the login/logout entry points.

Confidence: medium. I did not verify the `exec` line numbers for logout.rs, the `exec` lines in doc.rs, rustdoc.rs or login.rs beyond the grep hits, or whether `credential_action` is reached at those exact lines for the `cargo:token` provider only. Function names for the call sites came from a "nearest preceding `fn`" scan, so `Layout::new` and the `cargo_package` `new` may sit inside nested items or impl blocks I did not read.
