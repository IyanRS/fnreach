# Question

We are going to add a parameter to `Filesystem::open_rw_exclusive_create` (src/util/flock.rs). List every call site that has to change (file:line and the function it is in). Then, for the call site in src/ops/cargo_doc.rs and the one in src/context/mod.rs, say which `cargo` subcommands (the files in src/bin/cargo/commands/) can reach it, and give one chain of calls from the subcommand's `exec` function to the call site for each subcommand you name (function names in order, with the file:line of each call).

(Each answer was limited to 350 words.)

# Answer A

**Call sites of `Filesystem::open_rw_exclusive_create` (defined src/util/flock.rs:238)**

15 direct calls. Each would need the new parameter:
- src/compiler/future_incompat.rs:168, in `OnDiskReports::save_report`
- src/compiler/layout.rs:182 and :208, in `Layout::new`
- src/context/mod.rs:1628, in `save_credentials` (fn at :1596)
- src/ops/cargo_doc.rs:141, in `merge_cross_crate_info` (fn at :121)
- src/ops/cargo_package/mod.rs:171, :227, :1136, :1170, :1243 (in `create_package`, `package`, `TmpRegistry::new`, `TmpRegistry::add_package`, and the index-path caller)
- src/ops/common_for_install_and_uninstall.rs:105 and :107, in `InstallTracker::load`
- src/ops/lockfile.rs:106, in `write_pkg_lockfile`
- src/util/cache_lock.rs:291, in `RecursiveLock::lock_exclusive_blocking`
- src/util/logger.rs:36, in `FileLogger::maybe_new`

Related: src/util/flock.rs:260 defines `try_open_rw_exclusive_create`, which is called at src/util/cache_lock.rs:327. Decide whether it gets the parameter too.

**Subcommands reaching the two named sites**

src/ops/cargo_doc.rs:141 (`doc`, `rustdoc`):
- `doc`: `doc::exec` (src/bin/cargo/commands/doc.rs:54) calls `cargo_doc::doc` at doc.rs:76, which calls `merge_cross_crate_info` at src/ops/cargo_doc.rs:63, which calls the site at :141. The call at :63 runs only under `cli_unstable().rustdoc_mergeable_info` (an unstable `-Z` flag).
- `rustdoc`: `rustdoc::exec` (src/bin/cargo/commands/rustdoc.rs:55) calls `cargo_doc::doc` at rustdoc.rs:87, then the same chain through :63 and :141.

src/context/mod.rs:1628 (`login`, `logout`):
- `login`: `login::exec` (src/bin/cargo/commands/login.rs:28) calls `registry_login` at login.rs:47, which calls `util::auth::login` at src/ops/registry/cargo_login.rs:62, which calls `credential_action` at src/util/auth/mod.rs:516. That calls `TokenCredential::perform` at src/util/auth/mod.rs:365 (a dynamic call), which calls `save_credentials` at src/util/credential/token.rs:50 (under `Action::Login`). `save_credentials` makes the call at context/mod.rs:1628.
- `logout`: `logout::exec` (src/bin/cargo/commands/logout.rs:16) calls `registry_logout` at logout.rs:23, then `util::auth::logout` at src/ops/registry/cargo_logout.rs:18, then `credential_action` at src/util/auth/mod.rs:484, then `perform` at mod.rs:365, then `save_credentials` at src/util/credential/token.rs:66 (under `Action::Logout`), then the site at context/mod.rs:1628.

Other subcommands that use auth (publish, owner, search, yank) go through `auth_token`, which passes `Action::Get`, so they do not reach the save. No other subcommand reaches either site.

Confidence: medium-high.

Not verified: I did not read the source. The conditions above come from the call graph's annotations. The `perform` dispatch has three possible targets, and I assumed the token one. The `merge_cross_crate_info` caller at cargo_doc.rs:141 and the lockfile.rs:106 caller were linked by method name only, so their receiver types are unconfirmed. The doc.rs:76 condition was not read. The `try_` variant's signature was not checked.

# Answer B

Call sites of Filesystem::open_rw_exclusive_create (definition at src/util/flock.rs:238; paths relative to /c/lodbench/work/scip-cargo). 15 sites, all direct calls:

1. src/compiler/future_incompat.rs:168, OnDiskReports::save_report
2. src/compiler/layout.rs:182, Layout::new
3. src/compiler/layout.rs:208, Layout::new
4. src/context/mod.rs:1628, save_credentials
5. src/ops/cargo_doc.rs:141, merge_cross_crate_info
6. src/ops/cargo_package/mod.rs:171, create_package
7. src/ops/cargo_package/mod.rs:227, package
8. src/ops/cargo_package/mod.rs:1136, TmpRegistry::new
9. src/ops/cargo_package/mod.rs:1170, TmpRegistry::add_package
10. src/ops/cargo_package/mod.rs:1243, TmpRegistry::add_package
11. src/ops/common_for_install_and_uninstall.rs:105, InstallTracker::load
12. src/ops/common_for_install_and_uninstall.rs:107, InstallTracker::load
13. src/ops/lockfile.rs:106, write_pkg_lockfile
14. src/util/cache_lock.rs:291, RecursiveLock::lock_exclusive_blocking
15. src/util/logger.rs:36, FileLogger::maybe_new

Not counted: src/util/cache_lock.rs:327 calls try_open_rw_exclusive_create, a different function.

src/ops/cargo_doc.rs:141 (cargo_doc.rs:63 is the gate `rustdoc_mergeable_info`, an unstable flag):
- Reached by `doc` and `rustdoc` only.
- doc: bin_cargo::commands::doc::exec (src/bin/cargo/commands/doc.rs:76) -> ops::cargo_doc::doc (src/ops/cargo_doc.rs:63) -> merge_cross_crate_info (src/ops/cargo_doc.rs:141 call site).
- rustdoc: bin_cargo::commands::rustdoc::exec (src/bin/cargo/commands/rustdoc.rs:87) -> ops::cargo_doc::doc (src/ops/cargo_doc.rs:63) -> merge_cross_crate_info (src/ops/cargo_doc.rs:141).

src/context/mod.rs:1628 (inside save_credentials):
- Reached by `login` and `logout` only.
- login: bin_cargo::commands::login::exec (src/bin/cargo/commands/login.rs:47) -> cargo_login::registry_login (src/ops/registry/cargo_login.rs:62) -> util::auth::login (src/util/auth/mod.rs:516) -> util::auth::credential_action (src/util/auth/mod.rs:365, dynamic call to provider.perform) -> TokenCredential::perform (src/util/credential/token.rs:50, Action::Login arm) -> save_credentials (src/context/mod.rs:1628).
- logout: bin_cargo::commands::logout::exec (src/bin/cargo/commands/logout.rs:23) -> cargo_logout::registry_logout (src/ops/registry/cargo_logout.rs:18) -> util::auth::logout (src/util/auth/mod.rs:484) -> credential_action (src/util/auth/mod.rs:365) -> TokenCredential::perform (src/util/credential/token.rs:66, Action::Logout arm) -> save_credentials (src/context/mod.rs:1628).

Confidence: high for the call-site list and the subcommand sets; medium for the chains, because I read the call lines but not the bodies of the exec functions or the dispatch at src/util/auth/mod.rs:365.

Not verified: whether the dynamic call at src/util/auth/mod.rs:365 always selects the token provider on these paths; whether the unstable flag gate is ever satisfied in a real run; the bodies of the exec functions and the registry_login/logout wrappers; whether any subcommand reaches these sites through an alias or external-subcommand path.

# Answer C

Repo root: /c/lodbench/work/scip-cargo. Paths below are relative to it.

Call sites of Filesystem::open_rw_exclusive_create (definition at src/util/flock.rs:238; the try_ variant at flock.rs:260 is separate and excluded). 15 sites:
1. src/compiler/future_incompat.rs:168, OnDiskReports::save_report (fn at :143)
2. src/compiler/layout.rs:182, Layout::new (:140)
3. src/compiler/layout.rs:208, Layout::new (:140)
4. src/context/mod.rs:1628, save_credentials (:1596)
5. src/ops/cargo_doc.rs:141, merge_cross_crate_info (:121)
6. src/ops/cargo_package/mod.rs:171, create_package (:144)
7. src/ops/cargo_package/mod.rs:227, package (:203)
8. src/ops/cargo_package/mod.rs:1136, TmpRegistry::new (:1134)
9. src/ops/cargo_package/mod.rs:1170, TmpRegistry::add_package (:1157)
10. src/ops/cargo_package/mod.rs:1243, TmpRegistry::add_package (:1157)
11. src/ops/common_for_install_and_uninstall.rs:105, InstallTracker::load (:103)
12. src/ops/common_for_install_and_uninstall.rs:107, InstallTracker::load (:103)
13. src/ops/lockfile.rs:106, write_pkg_lockfile (:46)
14. src/util/cache_lock.rs:291, RecursiveLock::lock_exclusive_blocking (:282)
15. src/util/logger.rs:36, FileLogger::maybe_new (:28)

Subcommands reaching src/ops/cargo_doc.rs:141: `doc` and `rustdoc`.
- doc: src/bin/cargo/commands/doc.rs:54 exec -> ops::doc at doc.rs:76 -> src/ops/cargo_doc.rs:58 doc -> cargo_doc.rs:63 merge_cross_crate_info (only if `cli_unstable().rustdoc_mergeable_info` is set and output is not JSON, cargo_doc.rs:62) -> cargo_doc.rs:141.
- rustdoc: src/bin/cargo/commands/rustdoc.rs:55 exec -> ops::doc at rustdoc.rs:87 -> then the same chain as above.

Subcommands reaching src/context/mod.rs:1628:
- login: src/bin/cargo/commands/login.rs:28 exec -> login.rs:47 ops::registry_login -> src/ops/registry/cargo_login.rs:62 auth::login -> src/util/auth/mod.rs:516 login -> mod.rs:316 credential_action -> mod.rs:365 provider.perform -> src/util/credential/token.rs:50 Action::Login in TokenCredential::perform (:20) -> context/mod.rs:1628 (via save_credentials, :1596).
- logout: src/bin/cargo/commands/logout.rs:16 exec -> logout.rs:23 ops::registry_logout -> src/ops/registry/cargo_logout.rs:18 auth::logout -> src/util/auth/mod.rs:484 credential_action -> mod.rs:365 -> token.rs:66 Action::Logout -> context/mod.rs:1628.
No other subcommand in src/bin/cargo/commands/ calls registry_login, registry_logout, ops::doc, or save_credentials.

Confidence: high for the 15-site list (grep over src/ for the exact name, enclosing functions inferred from the nearest preceding fn declaration) and for both chains. Medium on the credential path: save_credentials is reached only when the credential provider is the built-in cargo:token (mod.rs:342 selects it), and I did not confirm that cargo:token is the default provider or read the provider-selection logic. Not verified: directories outside src/ (tests, benches, crates), closures or nested fns that could hide a call site, and whether ops::doc has other callers through macros or re-exports.

# Answer D

Call sites of Filesystem::open_rw_exclusive_create (defined at src/util/flock.rs:238). The sibling try_open_rw_exclusive_create (flock.rs:260, used at src/util/cache_lock.rs:327) is excluded.

Call sites (file:line, enclosing fn):
1. src/compiler/future_incompat.rs:168, OnDiskReports::save_report (fn at :143)
2. src/compiler/layout.rs:182, new (:140)
3. src/compiler/layout.rs:208, new (:140)
4. src/context/mod.rs:1628, save_credentials (:1596)
5. src/ops/cargo_doc.rs:141, merge_cross_crate_info (:121)
6. src/ops/cargo_package/mod.rs:171, create_package (:144)
7. src/ops/cargo_package/mod.rs:227, package (:203)
8. src/ops/cargo_package/mod.rs:1136, new (:1134)
9. src/ops/cargo_package/mod.rs:1170, add_package (:1157)
10. src/ops/cargo_package/mod.rs:1243, add_package (:1157)
11. src/ops/common_for_install_and_uninstall.rs:105, InstallTracker::load (:103)
12. src/ops/common_for_install_and_uninstall.rs:107, InstallTracker::load (:103)
13. src/ops/lockfile.rs:106, write_pkg_lockfile (:46)
14. src/util/cache_lock.rs:291, lock_exclusive_blocking (:282)
15. src/util/logger.rs:36, FileLogger::maybe_new (:28)

Subcommands that reach the two sites (only doc, rustdoc, login, logout; no other command file reaches either):

cargo_doc.rs:141 (merge_cross_crate_info):
- cargo doc: src/bin/cargo/commands/doc.rs:54 exec -> :76 ops::doc -> src/ops/cargo_doc.rs:58 doc -> :63 merge_cross_crate_info -> :141. Gated by `rustdoc_mergeable_info` (cargo_doc.rs:62, a nightly -Z flag) and non-JSON output.
- cargo rustdoc: src/bin/cargo/commands/rustdoc.rs:55 exec -> :87 ops::doc -> same chain from cargo_doc.rs:58.

context/mod.rs:1628 (save_credentials), reached only through Login/Logout actions:
- cargo login: src/bin/cargo/commands/login.rs:28 exec -> :47 ops::registry_login -> src/ops/registry/cargo_login.rs:21 registry_login -> :62 auth::login -> src/util/auth/mod.rs:509 login -> :516 credential_action(Action::Login) -> (credential_action, provider.perform at mod.rs:365) -> src/util/credential/token.rs:20 perform -> :50 context::save_credentials -> src/context/mod.rs:1596 -> :1628.
- cargo logout: src/bin/cargo/commands/logout.rs:16 exec -> :23 ops::registry_logout -> src/ops/registry/cargo_logout.rs:13 registry_logout -> :18 auth::logout (mod.rs:483) -> :484 credential_action(Action::Logout) -> (mod.rs:365) -> token.rs:20 perform -> :66 save_credentials -> context/mod.rs:1596 -> :1628.
- The Get action (mod.rs:436) does not reach save_credentials.

Confidence: medium. Call-site list is high (repo-wide search for the method name). Chains are medium.
Not verified: the body of credential_action (mod.rs:316-365) beyond the perform call; the in-process token provider is only used when it is the configured provider (external credential providers run in another process, so save_credentials is not reached); ops::doc re-export; exec bodies beyond the cited lines; whether `new` at layout.rs:140 and cargo_package/mod.rs:1134 are plain fns or methods (the line ranges are from a fn-signature grep, not full reads); gating inside merge_cross_crate_info beyond the early return at cargo_doc.rs:122.
