# Question

We are going to add a parameter to `Filesystem::open_rw_exclusive_create` (src/util/flock.rs). List every call site that has to change (file:line and the function it is in). Then, for the call site in src/ops/cargo_doc.rs and the one in src/context/mod.rs, say which `cargo` subcommands (the files in src/bin/cargo/commands/) can reach it, and give one chain of calls from the subcommand's `exec` function to the call site for each subcommand you name (function names in order, with the file:line of each call).

(Each answer was limited to 350 words. Both runs had the note and the build of 2026-12-11 that follows
arguments into the `match` that tests them; the tool was named fnreach by then. Not judged.)

# Answer A (3 turns, 155k context tokens, 2 fnreach calls)

Call sites of `open_rw_exclusive_create` (defined src/util/flock.rs:238) that must change (file:line, enclosing function):
- src/compiler/future_incompat.rs:168, `OnDiskReports::save_report`
- src/compiler/layout.rs:182 and :208, `Layout::new`
- src/context/mod.rs:1628, `save_credentials`
- src/ops/cargo_package/mod.rs:171, `create_package`
- src/ops/cargo_package/mod.rs:227, `package`
- src/ops/cargo_package/mod.rs:1136, `TmpRegistry::new`
- src/ops/cargo_package/mod.rs:1170 and :1243, `TmpRegistry::add_package`
- src/ops/common_for_install_and_uninstall.rs:105 and :107, `InstallTracker::load`
- src/util/cache_lock.rs:291, `RecursiveLock::lock_exclusive_blocking`
- src/util/logger.rs:36, `FileLogger::maybe_new`
- src/ops/cargo_doc.rs:141, `merge_cross_crate_info`
- src/ops/lockfile.rs:106, `write_pkg_lockfile`

The cargo_doc.rs and lockfile.rs sites are linked by method name only, so the receiver type is unconfirmed. Two helper methods may also need an edit if they wrap the call, but I did not check them.

**cargo_doc.rs:141 is reached by `cargo doc` and `cargo rustdoc`**
- `doc`: `commands::doc::exec` (src/bin/cargo/commands/doc.rs:76) -> `ops::cargo_doc::doc` -> `merge_cross_crate_info` (src/ops/cargo_doc.rs:63).
- `rustdoc`: `commands::rustdoc::exec` (src/bin/cargo/commands/rustdoc.rs:87) -> `ops::cargo_doc::doc` -> `merge_cross_crate_info` (src/ops/cargo_doc.rs:63).
- The call at :63 runs only if `cli_unstable().rustdoc_mergeable_info` is set and the output format is not JSON (cargo_doc.rs:62-63). I read that condition. I did not check whether either subcommand can set it.

**context/mod.rs:1628 is reached by `cargo login` and `cargo logout`**
- `login`: `commands::login::exec` -> `ops::registry::cargo_login::registry_login` (src/bin/cargo/commands/login.rs:47) -> `util::auth::login` (src/ops/registry/cargo_login.rs:62) -> `util::auth::credential_action` (src/util/auth/mod.rs:516) -> `TokenCredential::perform` (src/util/auth/mod.rs:365) -> `context::save_credentials` (src/util/credential/token.rs:50, under `Action::Login`) -> `open_rw_exclusive_create` (src/context/mod.rs:1628).
- `logout`: `commands::logout::exec` -> `ops::registry::cargo_logout::registry_logout` (src/bin/cargo/commands/logout.rs:23) -> `util::auth::logout` (src/ops/registry/cargo_logout.rs:18) -> `credential_action` (src/util/auth/mod.rs:484) -> `TokenCredential::perform` (src/util/auth/mod.rs:365) -> `save_credentials` (src/util/credential/token.rs:66, under `Action::Logout`) -> `open_rw_exclusive_create` (src/context/mod.rs:1628).
- The step into `perform` at src/util/auth/mod.rs:365 is a dynamic call, one of 3 possible providers. It only applies when the token provider is the one selected, and I did not read that selection logic.
- The call-graph tool found no other `cargo` subcommand reaching `save_credentials`. Read-only token lookups (`auth_token_optional`) pass `Action::Get`, so they are excluded.

Confidence: medium. The call graph is static and excludes test code. I did not read the function bodies beyond cargo_doc.rs:55-143. I did not verify the provider dispatch or the unstable-flag condition.

# Answer B (4 turns, 212k context tokens, 3 fnreach calls and one other)

The call sites below come from the call graph. I didn't read the source of any of these functions, and `.rs` paths are relative to the repo root.

**Call sites that need the new argument**
- `src/compiler/future_incompat.rs:168`, in `OnDiskReports::save_report`
- `src/compiler/layout.rs:182` and `:208`, in `Layout::new`
- `src/context/mod.rs:1628`, in `save_credentials`
- `src/ops/cargo_package/mod.rs:171`, in `create_package`
- `src/ops/cargo_package/mod.rs:227`, in `package`
- `src/ops/cargo_package/mod.rs:1136`, in `TmpRegistry::new`
- `src/ops/cargo_package/mod.rs:1170` and `:1243`, in `TmpRegistry::add_package`
- `src/ops/common_for_install_and_uninstall.rs:105` and `:107`, in `InstallTracker::load`
- `src/util/cache_lock.rs:291`, in `RecursiveLock::lock_exclusive_blocking`
- `src/util/logger.rs:36`, in `FileLogger::maybe_new`
- `src/ops/cargo_doc.rs:141`, in `merge_cross_crate_info`
- `src/ops/lockfile.rs:106`, in `write_pkg_lockfile`

The graph links the `cargo_doc.rs:141`, `lockfile.rs:106` and `add_package` (`:1170`, `:1243`) sites by method name only, so the receiver type is unconfirmed. The definition is at `src/util/flock.rs:238`. Test code is not covered.

**`src/ops/cargo_doc.rs:141`**

Two subcommands reach it, `doc` and `rustdoc`. Both go through `ops::doc`, which calls `merge_cross_crate_info` at `src/ops/cargo_doc.rs:63`. That call only runs when `cli_unstable().rustdoc_mergeable_info` is set and the output format is not JSON (`src/ops/cargo_doc.rs:62`). I did not check which value each subcommand passes, so they reach the site only under those conditions.
- `doc`: `commands::doc::exec` calls `ops::cargo_doc::doc` (`src/bin/cargo/commands/doc.rs:76`). That calls `merge_cross_crate_info` (`src/ops/cargo_doc.rs:63`), which calls `open_rw_exclusive_create` (`src/ops/cargo_doc.rs:141`, inside a loop over fingerprints).
- `rustdoc`: `commands::rustdoc::exec` calls `ops::cargo_doc::doc` (`src/bin/cargo/commands/rustdoc.rs:87`). The rest of the chain is the same as for `doc`.

**`src/context/mod.rs:1628`**

Two subcommands reach it, `login` and `logout`. Both go through `TokenCredential::perform`, which is reached by a dynamic call, one of 3 possible targets. Whether the token provider is the one chosen depends on the registry's credential-provider config, which I did not check.
- `login`: `commands::login::exec` calls `registry_login` (`src/bin/cargo/commands/login.rs:47`). That calls `auth::login` (`src/ops/registry/cargo_login.rs:62`), which calls `credential_action` (`src/util/auth/mod.rs:516`). That calls `TokenCredential::perform` (`src/util/auth/mod.rs:365`), which calls `save_credentials` (`src/util/credential/token.rs:50`, in the `Action::Login` arm). That calls `open_rw_exclusive_create` (`src/context/mod.rs:1628`).
- `logout`: `commands::logout::exec` calls `registry_logout` (`src/bin/cargo/commands/logout.rs:23`). That calls `auth::logout` (`src/ops/registry/cargo_logout.rs:18`), which calls `credential_action` (`src/util/auth/mod.rs:484`). That calls `TokenCredential::perform` (`src/util/auth/mod.rs:365`), which calls `save_credentials` (`src/util/credential/token.rs:66`, in the `Action::Logout` arm), then `src/context/mod.rs:1628`.

No other subcommand reaches `save_credentials`. The graph excludes callers that only pass `Action::Get` (`src/util/auth/mod.rs:436`).

Confidence: medium. I did not verify the receiver type at the method-name-linked sites, the provider dispatch in `credential_action`, or the `rustdoc_mergeable_info` flag for `doc` and `rustdoc`. I also did not check for test code or other crates in the workspace that call the function, or for macro-generated callers.
