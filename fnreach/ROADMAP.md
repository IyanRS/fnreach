# fnreach roadmap: ideas from related tools

(fnreach was called lod until 2026-12-09 and fxmap until 2026-12-11.)

From a survey of similar tools and papers on 2026-12-09. Nothing found combines what `fnreach`
does: a type-exact call graph for Rust (rust-analyzer's SCIP index), each function's
transitive effects with a witness chain and an "uncertain" mark, and answers made for an LLM's
context and built into the tools it already uses. The neighbours each have part of it, and some
have ideas worth taking.

## Ideas to borrow, in rough order of value

1. **Effects of dependency crates, computed instead of written by hand** (from cargo-capsec,
   which builds an "export map" per dependency and propagates findings across crates). Today a
   call into a dependency only has an effect if a rule says so (`RULES` in `analyze.rs`, or a
   project's `fnreach.toml`); the cargo question tasks need a hand-written `fnreach.toml` to say that
   `gix`'s `connect` uses the network. Analyse the dependencies' sources from the cargo registry
   cache with the same rules for std, and use their summaries. *Done 2026-12-09* (`deps.rs`,
   `load_registry`): summaries per crate version, cached; `*-sys` crates are skipped and the C
   functions that move data in `curl-sys` and `libgit2-sys` are built-in rules. On the 71 cargo
   question items (`tasks/q*-cargo-*`, model-free): the tasks' hand-written rules alone miss 11,
   the computed summaries alone 10, both together the same 10. The summaries find two writes
   inside dependencies the rules missed and add one false `net` (`checkout_with_libgit2` clones
   from a local path through `git_clone`). Left to do:
   - ~~sites inside a dependency print as `src/build.rs:288`~~ *done*: `git2-0.20.1/src/build.rs:288`;
   - ~~the cache keeps every old summary~~ *done*: summaries unused for 30 days are deleted (a
     read refreshes a file's time; another project's lockfile cannot be known);
   - method calls between crates resolve by name (no index for dependencies); check precision.
   - *Done 2026-12-10*: dependencies are read with the features cargo builds them with (`cargo
     metadata --all-features`, cached by the lockfile); code behind disabled features is left out.
     *Partly done 2026-12-09*: method calls without an index are resolved by the receiver's
     written type (README, "Method calls without an index"), in the crate and in the dependency
     summaries. On cargo's main crate, calls linked exactly as the index does go from 4019 to
     6098 of 7229 and extra targets from 10284 to 4206; on the 71 question items without an
     index, wrong or uncertain answers fall from 43 to 25 (10 with the index).
2. **An LSP-only baseline arm in the benchmark** (Serena, rust-analyzer MCP servers, Rarefaction
   give callers, references and definitions, but no effects). It would show whether `fnreach`'s gains
   come from the effect summaries or from having a call graph at all: the first question a
   skeptical reader asks. *Built 2026-12-09* as arm N: arm L with `FNREACH_NO_EFFECTS=1` (same
   index, outline, callers and paths, no effects anywhere). Not run yet.
3. **Effects changed by a diff** (from Codebase-Memory's `detect_changes`): "this patch makes
   `foo` able to write files", so an agent can check its own edit cheaply, and a reviewer can see
   what a change adds. *Done 2026-12-09* as `fnreach changes REV` (`changes.rs`): the old side is
   exported from git (with its path dependencies) and analysed with the same registry summaries;
   gained and lost effects are reported where they enter, with the functions that inherit them,
   and `--json` and `--fail-on` serve CI. Run over the 40 real cargo fixes (`fix-cargo-*`, about
   25 s each): most fixes change no effect; without an index, what is reported is mostly noise
   from name-matched method calls (`.patch()`, `.targets()`); with an index for the fix's
   parent, that noise goes (17515: none left; 17552: 14 gained and 13 lost become 14 and 5).
   Files outside the analysed crate (a binary target's own `src/bin/*.rs`) are listed as not
   compared. Lost effects of removed functions that nothing still there inherits are not
   reported (the removed list has them).
4. **SARIF output and CI baselines** (from cargo-capsec: `--fail-on`, `diff`, baselines), if
   `fnreach check` is meant for people as well as agents. *Done 2026-12-09* (`sarif.rs`):
   `check --sarif` and `changes --sarif`, each result at the call that brings an effect in,
   paths relative to the repository. `changes REV --fail-on` is the baseline (the base
   revision); a stored baseline file is not needed for that.
5. **A syscall-derived map of std functions to capabilities** (from the Rust Foundation's
   cargo-capslock, which instruments the compiler and std test suites): a way to check `fnreach`'s
   effect rules for std against what the functions really do.

6. **Closures stored and called later**: `Job::run` in cargo runs `(self.inner)(state)`, a
   boxed closure that `Work::new(move |state| ..)` stored, and fnreach said it had no effects.
   *Done 2026-12-10*: closures are functions of their own (`f::{closure@line}`); a call of a
   closure kept in a struct's field reaches every closure handed to that struct (README,
   "Closures"). On cargo, the 7 functions of the job queue's run path gain possible effects
   (`process?`, `fs.write?`, ..) and no function loses one, with or without an index. A
   function's `bool` parameter still rules out what a closure in it does under `if create`.
   Found on the way: a `.unwrap()` after a call that made `panic` only possible left it only
   possible; it is certain now (10 functions on cargo, 15 with the index). Left to do: closures
   forwarded through a parameter before they are stored (`fn spawn(f: F) -> Job {
   Job::new(Work::new(f)) }`). *Function pointers, 2026-12-14*: a call of a function value
   links to the crate's functions taken as values of its type (the declared `fn(..)` type of
   the field or variant, else one signature for that arity), and taking a function as a value
   is no longer a call (how-it-works, "Function pointers"). cargo's `Exec::exec` reaches the 39
   subcommands, and just's evaluator its built-in functions.

7. **Fine-tune a small model to use fnreach** (idea, 2026-12-10; not planned soon). Models are
   trained on grep and read, and on fnreach only through a prompt; telling the 9B when to trust
   fnreach (arm T) already doubled its fully right answers. A fine-tune would show whether fnreach's
   gap to grep is unfamiliarity or the information itself. To be fair it needs:
   - **A control fine-tune**: the same tasks, amount of data and training, with grep and read
     only. Compare base, fine-tuned without fnreach, and fine-tuned with it; otherwise it measures
     "fine-tuning on Rust navigation helps".
   - **Other code bases** for training (tokio, ripgrep, serde, ..), never cargo or the
     benchmark's tasks.
   - **Examples where fnreach is wrong or incomplete** (macros, function pointers, name-matched
     calls) and the right move is to read the code, so the model does not learn blind trust.
   - Data: successful runs of a stronger model with fnreach (a few thousand, for a LoRA of a 9B),
     and effect questions generated from fnreach's analysis checked against a SCIP index.
     Trimmed transcripts keep training memory down.
   - **Cheaper steps first**: two or three worked examples in the prompt, and fnreach as a tool
     the model calls with a question rather than notes on every read and grep. If they close
     most of the gap, a fine-tune adds little.
   - **When**: after the fix-task results. Worth it if fnreach helps a strong model on real bugs
     but small models can't use it; not if it doesn't help even the strong model.

8. **What a first-hand test asked for** (2026-12-10). Claude studied two parts of cargo
   (`cargo metadata`'s output, and fingerprint freshness) twice, with grep and read and then with
   fnreach. Answers matched; fnreach found a 17-step network chain through a worker thread and gave a
   trustworthy "no net" over 820 functions, but cost more time. *Done the same day*:
   - Conditions in chains: each call shows the innermost `if`/`else`/`match` arm/loop it runs
     under (by line, so a line with calls under different conditions names none).
   - Every entry point: `--effect` lists every call in the function that leads to the effect,
     certain and unconditional ones first; `show` counts them.
   - Labels: `set_times`, `set_len`, `set_permissions`, links count as `fs.write`; `FileTimes`,
     `Metadata`, `Permissions` and `FileType` as nothing. A struct pattern (`let NamedTempFile {
     path, .. } = self`) gives its names the fields' types, so tempfile's `path.close()` is
     `TempPath::close`, not `TempDir::close`. Method calls linked by name only say so, and their
     effects are possible ones.
   - Closures stored or handed to another function are labelled as running later.
   - Speed: path dependencies' summaries are cached (on cargo, 7 s to 0.2 s warm). The index is
     not the cost (0.6 s); parsing (2-3 s) and the analysis (3-5 s) are what is left.
   Left to do: conditions by column rather than line; `&&`/`?` early exits as conditions.

9. **Yes, no and unknown** (2026-12-10). A second first-hand test found answers of "no" that
   were wrong: `list_files` reaches a `LazyLock` in gix-path that runs `git`, and `write_all` on
   a `FileLock` was not linked to cargo's `impl Write`. *Done the same day*: a "no" is now
   proven under stated assumptions. A reachable call fnreach cannot follow makes the answer
   `unknown`, and the answer lists those calls (README, "Yes, no and unknown"). Statics are
   functions of their own, trait methods from other crates link to the crate's impls, and
   function pointers in struct literals are followed. On cargo, 191 functions that answered
   "no `process`" now answer `unknown`.
   A rerun of the three subagent tests found one wrong "no" (`list_files_walk` reads files
   through `Path::is_dir` and walkdir's iterator in a `for` loop) and much `unknown` noise.
   *Done the same day*: `Path` methods that read the file system are rules; `for` loops call
   `into_iter`/`next`; writers are traced to what they hold (cargo's `Shell` writes to stdout
   or stderr, or to what a caller of `from_write` gives it); a call by name does what the
   methods of that name are shown to do, not what their own holes might. On cargo, `unknown`
   fell by more than half (net 594 to 321, fs.write 515 to 199). The chain shown is the best
   one, not the first found, and the answer lists each distinct place the effect happens.
   `show` and `path` take a dependency's functions, and chains never loop.
   A third rerun found `std::process::id` counted as `process`, a parameter named `config`
   taken for `fn gix::config`, one chain per effect inside dependencies hiding gix's `git`
   calls, and `.map(..).collect()` on `ws.members()` linked to every `Iterator` impl. *Done the
   same day*: `process` is starting, ending or waiting on one; local names are not functions;
   summaries keep up to 8 distinct places per effect; a value returned by the crate's function
   is one of the types that function names. `LazyCell::try_borrow_with` runs its closure now,
   so `prepare_target`'s chain is the `rustc --crate-type` call.
   A new task (`cargo vendor`: how it works, where a symlink check would go, whether it can
   use the network or start a process with everything cached), with a prompt that asks for a
   short feedback list rather than an audit, plain tools against fnreach, one run each:

   | Model | plain tokens, calls | fnreach tokens, calls |
   |---|---|---|
   | Opus | 134.9k, 50 | 125.5k, 31 |
   | Sonnet | 148.3k, 39 | 122.6k, 22 |
   | Haiku | 128.9k, 29 | 122.6k, 20 |

   Every fnreach run named gix-path's `git config` spawn under `list_files`; of the plain runs
   only Opus found it, and Haiku's said listing files starts no process. The runs asked for
   the conditions on the way (fixed: nested `if`s), noted a local `git_clone` counted as `net`,
   and found `callers` showing one call line per caller (fixed).

   A second task (`cargo clean --dry-run`: what it can write, start or fetch; where a
   "refuse outside the build directory" check goes):

   | Model | plain tokens, calls | fnreach tokens, calls |
   |---|---|---|
   | Opus | 125.6k, 41 | 128.3k, 33 |
   | Sonnet | 108.5k, 29 | 139.0k, 36 |
   | Sonnet, after the fixes below | | 111.3k, 23 |
   | Opus, after the fixes below | | 128.9k, 30 |

   No saving in tokens here, but both fnreach runs found that `Profiles::new` writes
   `.rustc_info.json` (a `Drop`) even without `-p`, where both plain runs said nothing is
   written. Part 3 (which values reach a delete: an unchecked `--target` joined into a path)
   is data flow, out of fnreach's reach. The runs found `for e in WalkDir::new(..)` linked to
   every `next` of walkdir (fixed: a dependency's builder methods keep the type, and a type's
   `IntoIterator` gives its `next`). Asked for: functions of the workspace's other crates
   (`cargo_util::paths::remove_dir_all`) as nodes (done for `callers`), and answers under a
   flag's value (done: `--assume dry_run=true`, which both reruns called the biggest saving;
   with `--assume doc=true` too, Opus showed the `--doc` dry run writes nothing). Asked for
   next: deletes apart from other writes, and callers through the workspace's other crates
   (`link_or_copy` deletes its destination). Left to do:
   - Dependencies have no index, so their method calls on values of unknown type are holes.
     Index the dependencies a question reaches, or type more receivers from syntax.
   - Calls that std makes into the crate's trait impls (`Display` in `format!`, `Ord` in a sort,
     `From` in `?`) and a library's generic code calling its caller's impls are assumed to do
     nothing.
   - Which condition is the usual case cannot be told from the code: `package`'s chain still
     goes through `-Zbuild-std` (one condition, as the common `rustc -vV` call under a cache
     miss); the list of distinct places shows both.
   - `path` to a dependency's function sees only calls into it that have an effect.
   - Platform checks (`cfg!(windows)`) and options off by default (gix's `git_binary`) are not
     shown as such; nor that a call goes through a cache (`check_collisions` fills `outputs`
     before fingerprints are computed).
   - The crate's own `macro_rules!` bodies are not read: cargo's `drop_print!(gctx, ..)` writes
     to stdout through `shell.out()`, and `show vendor --effect stdout` says unknown.
   - A chain into the network does not say what keeps it from running in the usual case (a
     cache hit, `is_fresh`); conditions only cover the `if`s on the way.
   - Asked for by agents: effects of one branch (`output_metadata` with `no_deps`), who builds
     or reads a struct's fields, and the `match`es an enum's new variant touches.
   - Constant arguments that rule a branch out (`TrackRenames::Disabled`), and `cfg` branches
     for other targets, could prune holes and effects.

   tar 0.4.46 with no index (`Archive::unpack`: can an archive write outside the destination?),
   Sonnet: plain 89.4k tokens, 10 calls; fnreach 88.7k, 12. fnreach's `--effect fs.write` was the
   checklist of write sites, but it missed `File::set_permissions` and `set_len` in `fn`s nested
   in a body (parameters untyped), `libc::fchown`/`lchown` and `xattr::set` (a dependency not
   downloaded on Windows). Fixed: nested `fn`s are typed, `libc` calls have rules, and a call
   into a crate that is not on the machine is an unknown. Left: `io::copy(&mut r, &mut file)`
   writes the file; which checks come before each write (`validate_inside_dst`) (both done
   since, with the `?` calls each call runs after). Rerun, Sonnet fnreach 87.8k, 13 calls (all 19
   write sites); Haiku plain 107.2k, 10 calls, Haiku fnreach 99.4k, 14 (it found that a hard link
   to a symlink passes the check and leaves a link out of the destination). Asked for next:
   `path` to a std function (done), an error for an effect name fnreach has not (`fs.remove`,
   done), `--full` for every place (done), and what a path argument resolves to (out of scope).
- cc 1.8.0, "what outside the build script can change `Build::compile`" (env, programs, files,
   caching), Sonnet: plain 138.0k tokens, 24 calls; fnreach 119.6k, 18 calls, same findings.
   fnreach missed `output()` at lib.rs:1950 (a `let` bound to a block) and gave no names: `env`
   answers now list the variable names passed to functions that read the environment, and
   `process` answers the programs given to `Command::new` (through helpers like `cmd(prog)`).
   Not covered: caches (`OnceLock`), asked for in the same task.
   Rerun with the names: fnreach 110.7k, 14 calls; "one `--effect env` call gave the whole
   inventory". Asked for next: which names are read on which platform (`--full` now gives the
   function and condition of each), names built inside a helper (`format!("{env}_{target}")`),
   and what dependencies read (find-msvc-tools; summaries keep no arguments).
- reqwest 0.13.4, proxy selection for `blocking::Client::new()` (which variables, when read,
   NO_PROXY matching, system settings, does building do I/O or start threads), Sonnet: plain
   74.5k tokens, 16 calls; fnreach 72.8k, 9 calls, same answers. Before, fnreach saw almost none of
   reqwest (modules declared inside `if_hyper! { .. }`) and named no variables (read in
   hyper-util through `for name in names`); both fixed. "One `--effect env` call found the
   chain to all four name pairs and REQUEST_METHOD." Missed: the Windows registry and macOS
   SystemConfiguration reads (`windows_registry::CURRENT_USER.open`, `SCDynamicStore`), which
   have no effect class (a `sysconfig` effect, or count them as `env`?); a `net?` from the
   connector that only runs per request (fnreach cannot tell build from later use); and
   `reqwest::blocking::Client::new`, a re-exported path, was not found (now resolved).
- clap_builder 4.6.7, "can `get_matches_from` exit or print in a service, what instead, what
   does parsing read", Haiku: plain 109.0k tokens, 17 calls; fnreach 100.5k, 18 calls, same
   answers. Found: `Error::print --effect env` was a proof of "no env" although anstream reads
   NO_COLOR, CLICOLOR, TERM, CI: the methods of a dependency's re-exported type
   (`pub use auto::AutoStream`) were missing from its summary, so the call counted as doing
   nothing (fixed; the same gap hid most of cargo's process spawning without an index). Also
   fixed: `process?` for `unwrap_or_else(|e| e.exit())` (now certain), a locked clap_lex
   version not downloaded (a compatible one is read), and two `#[cfg]` definitions of one
   function are named as such. Asked for: exit codes (`exit(self.exit_code())`), and which
   places are behind a non-default feature (`wrap_help`) or `debug_assertions`; fnreach keeps
   all of the crate's own features on, so they are listed but not marked.

## What one answer must hold (rounds of 2026-12-10 and 11)

Measured on Sonnet subagents asked a question about a crate they had not seen, with and
without fnreach ("turns" are model calls; "context" is the sum of the context of every turn,
which is what a run costs, since each turn re-reads everything before it).

The cost model that came out of it: an agent starts at about 60k tokens of context, so one
more turn costs about as much as 16 KB of new tool output. A short answer that makes the
agent ask again is dearer than a long one that does not. What the plain-tools agent does is
one `grep` for API names and two or three `sed` reads; fnreach has to replace those in one call.

| question | plain | fnreach, before | fnreach, after |
|---|---|---|---|
| `ignore`: what a default walk reads and can do | 5 turns, 285k | 6 turns, 357k | 5 turns, 288k |
| `tar`: every kind of write `unpack` can do | 6 turns, 346k | 5 turns, 275k | 5 turns, 274k |
| cargo: writes, network and processes of `output_metadata` | 9 turns, 517k | | 5 turns, 293k |

On the small crates fnreach is level with reading. On cargo, three runs per arm (2026-12-11):

| cargo question, Sonnet | run 1 | run 2 | run 3 | mean |
|---|---|---|---|---|
| plain tools | 9 turns, 517k | 8 turns, 446k | 8 turns, 457k | 473k |
| fnreach, three earlier builds (one run each) | 5 turns, 293k | 9 turns, 571k | 6 turns, 391k | 418k |
| fnreach, build `e4a59ac` | 5 turns, 292k | 5 turns, 291k | 4 turns, 233k | 272k |

The last row is 42% under plain, and each of its runs made a single fnreach call. What got it
there, each from an agent's note on the run before: one `--effect` for several effects
(`fs.write,net,process`: all three chains in one answer); the function's own calls listed
with the condition each is under and the effects it brings, which answers "what does this
branch do" without a second run; the first line of an effect being the crate's own certain
place, not a temporary file removed deep in a dependency (the 9-turn run read the source
for that); and places reached only through a call that can run one of several functions
marked "maybe" and listed last.

Still asked for in those three runs: the write of `Cargo.lock` itself, which fnreach showed
only as a `create(true)` inside the shared file-opening helper. A place in such a helper
now names the calls of it (`called at src/ops/lockfile.rs:106`); that is not yet measured.
Also: "maybe" reads as "maybe a write" when it means "maybe reached"; places in git and TLS
libraries crowd the crate's own; and one `.get()` on a map of unknown type leaves 13 effects
"not ruled out" in the `--no-deps` branch, because it is matched by name to dependency
methods that take other arguments (an HTTP client's `get(url, service, headers)`).

What changed between "before" and "after" in the first table, each
from an agent's note on what made it read the source anyway:

- `show` said "19 places in all" and showed one. It now lists the places of each outward
  effect (the call, its argument, the condition it is under), this crate's before a
  dependency's, and the rest by file (`src/a.rs: write 188,779; rename 750`).
- A place in a dependency (`File::set_times` in filetime) did not say what it was for. It now
  names the call of this crate that goes there.
- `unknown: {net, process, ..}` named no call, so nothing could be ruled out. It now names the
  kinds of call it hinges on, with their sites; one call (`xattr::set`) is often all of it.
- Dependencies were "unknown" for every effect because of one call fnreach could not follow in
  a crate under them (a function value, a private trait a macro implements), and that spread
  to every crate above. Such a call is now bounded by the effects that exist in that crate
  and the crates under it: code written there cannot do what nothing there does.
- A call of a closure the user hands to a builder (`WalkBuilder::filter_entry`) was "unknown
  everything". It is now a note that names the builder method: like a closure parameter, the
  closure's effects are counted where it is written.
- `conn.execute(sql, params)` on a value of unknown type was linked to the crate's own
  one-argument `execute`, which put 50 false places in a list. A link by name now needs the
  same number of arguments.

Still asked for: the default of an option a place is under (`preserve_mtime` is on unless
set), the file a write names when it comes from a constant (`LOCKFILE_NAME`), and the effects
of one branch (`no_deps`).

## What the literature agrees with

- Agents ignore tools they have: in CodeCompass (arXiv 2602.20048) the graph tool was used in
  42% of runs although the prompt said to call it first; the runs that used it scored 99.5%, the
  others 80%, the same as without the tool. Our arm L (fnreach inside read and grep) and arm T (when
  to trust fnreach) answer the same problem.
- Re-reading is the main waste: 64-92% of SWE-bench tasks re-read code already retrieved
  (arXiv 2609.30725). A code-graph tool cut that by over 75% but raised total cost in 4 of 8
  settings, so judge `fnreach` on total cost and solve rate, not on reads saved.
- Name-matched call graphs (Codebase-Memory, arXiv 2603.27277, tree-sitter) reach ~90% of an
  explorer agent's answer quality at a tenth of the tokens, and are weakest on macros and dynamic
  dispatch, where `fnreach` is exact through SCIP.

## Related tools

- cargo-capsec: https://docs.rs/crate/cargo-capsec/0.2.2/source/README.md
- cargo-capslock: https://alpha-omega.dev/?p=1575
- Codebase-Memory: https://arxiv.org/html/2603.27277v1
- CodeCompass / The Navigation Paradox: https://arxiv.org/html/2602.20048v1
- Cost-inefficient behaviors of coding agents: https://arxiv.org/abs/2609.30725
- Serena, Rarefaction, lsp-mcp-server, rust-analyzer-mcp: LSP navigation as MCP tools.

## A fresh crate and everyday tasks (2026-12-11)

fnreach was run on `just` for the first time, and six tasks written beforehand were given to
Sonnet with and without it ([docs/benchmarks.md](../docs/benchmarks.md)). With fnreach only
available, agents ignored it in four tasks and it saved nothing in the other two.

Fixed from that run:
- Binaries are read (`crate::bin_<name>`), so `main` is a function and `path main X` works.
- `callers` prints the whole tree when it is short, and each line says `calls it at`.
- Dependency summaries hold each witness once (jiff: 49 MB to 2 MB), and summaries of an older
  format are removed. A warm run on just went from 8 s to 2.6 s.
- `std::env::VarError` is no effect; `Command::resolve(..)` goes to the crate's own trait
  implementation for `Command`, not to `std::process`.
- `show` groups calls under a shared condition and does not repeat a first call's condition on
  each effect line (18% shorter on `Justfile::run`).
- `maybe:` is now `maybe reached:`.

Still open:
- A warm run spends 1.5 s analysing the crate itself; the analysed crate could be cached, keyed
  by its sources.
- An audit of several functions for several effects prints every chain. A one-line-per-answer
  form (`--brief`) would have answered the audit task in about 1 KB instead of 28 KB.
- A method linked by name ignores the number of arguments (`.get()` matched to a three-argument
  `get`).
- Deeply nested conditions keep the last three; an outer `match` arm can be dropped.

## Unseen tasks on cargo (2026-12-11)

Three tasks written before fnreach was run on them, with the note for agents, against grep and
read (docs/benchmarks.md, section 3): a third fewer tokens, the answers as good on two tasks and
worse on the third.

What went wrong on the third: `callers save_credentials` lists `publish`, `owner`, `yank` and
`search`, which never reach it. They call `credential_action` with `Action::Get`; `perform`
calls `save_credentials` only in its `Login` and `Logout` arms. Both agents reported the graph's
answer without opening a file.

Done since:
- `callers` prints the condition each call is under, and says that a transitive caller can
  reach the function, not that it does. On the same task the two answers then named `login`
  and `logout` only.
- The note for agents says to read the function a conditional call is in.
- A first run prints how far it is every five seconds while it summarizes dependencies.
- An enum argument is followed the way a `bool` one was: the arms of a `match` on a parameter,
  `if let`, `let .. else` and `is_some()` say which values a call is made for; a variant
  written out at a call, and a parameter passed on as it is, say which value arrives. Effects
  (three calls deep), `callers` (any depth) and `path` use it. `callers save_credentials` on
  cargo lists 13 functions instead of 232 and says what it left out.

Still open, in order of value:
- Values are followed only when written out at the call. A value built just before
  (`let action = Action::Get(op); f(action)`), a field of a struct passed down, and early
  returns (`if opt.is_none() { return }`) are the next steps, in that order.
- Receivers are not followed (`match self { .. }` with `Kind::A.run()`).
- **Keep the analysed crate between calls.** A call takes 10 to 15 s on cargo, all of it
  analysis of the crate itself. With six agents at once the fnreach runs took two to four minutes
  against 65 to 85 s for grep. A cache keyed by the sources (or a process that stays up) would
  make the second call instant.
- `callers` lines are 10% to 25% longer with the conditions. One condition instead of the last
  three may be enough there.

## Design questions and `overview` (2026-12-13)

`fnreach overview` prints a crate's parts (the first module level) with the calls between them,
where I/O happens, the dispatching `match`es, the types in the most signatures and the functions
called from the most parts: about 90 lines on cargo. On three design questions (two cargo, one
just; experiments/benchmark/realtasks-design) every agent given it ran it first, spent the same
tokens as plain agents and scored about a point higher, all on one task. Next, if design tasks
matter:

- ~~Data flow by type~~: done as `fnreach type NAME` (made by, lent by, taken by `&mut`/`&`/value
  per part, held in, methods by callers from other parts). It reads signatures only, so a value
  built inside a function and passed on is seen where it is passed, not where it is built.
- `overview --from MOD`: the same summary one level down, for a part as big as cargo's `ops`.
- ~~Questions without a model to copy~~: round 2 (E1-E3). The fnreach arm was cheaper on the
  long error-path question (390k against 587k) and scored lower overall (6.7 against 7.8): it
  read less source and cited more wrong lines. Next: tell agents to read every function they
  cite, and try `type` on the `GlobalContext` question.

## Callbacks across crates (2026-12-13)

The design benchmark's judges found a fact no agent could get from fnreach: cargo's config reads
warn through the shell. Following it showed three gaps:

- ~~A call through a type parameter (`T::deserialize(de)`) was dropped without a hole~~. It now
  goes to the crate's impls of the bound trait.
- ~~Library code calling back the crate's impls of its traits~~. A value of one of the crate's
  types, built in a function that calls into a dependency, may have its non-std foreign trait
  methods run. These are possible edges. With them `ConfigReader::get` reaches the `Deserializer`
  methods, which call `ConfigReader::warn`.
- ~~Path dependency summaries survived a change to fnreach's own analysis~~. Their cache key
  now hashes the analysis sources.

- ~~`Shell::warn` writes through `self.stderr()`, which returns `&mut dyn Write`~~. Without an
  index, fnreach now records what each function returns: the variables and fields, including
  those bound by enum variant patterns. A std `Read`/`Write` call on what a function returns
  behind `dyn` uses those types. Before, `Shell::warn` had no `stderr`, a wrong "no".

## Closing unknowns (2026-12-13)

`FNREACH_HOLE_STATS=1` prints the unknowns by kind and by where they start, and
`FNREACH_HOLE_STATS=fx:NAME` lists the functions with that unknown effect. On cargo with its
index, 786 of 3194 functions had an unknown effect. The unknowns that wait on a call that
never happens (`Shell::from_write`, only in tests) are not counted; `show` hides them already.
Fixed:
- `use std::io::prelude::*` did not resolve `Write`, `Read` and `BufRead`.
- A rule-matched std call made only possible (a writer of one of several types) counted as
  certain.
- `File::flush` is `fs.write`.
- Raw pointers had no type, so `x.read()` on a `*const u8` was a reader of unknown type.
- Impls written by a `macro_rules!` were not read. aho-corasick's `SearcherT` impls are, and
  every regex search had `thread` and file I/O unknown.

Now 723 of 3202 functions (the 8 new ones come from macros) have an unknown effect, and the
(function, effect) pairs went from 1795 to 1567. On just, typing `Self::Group { contents }`
removed a `panic?` that came from a link by name only.

Largest remaining sources: git2's `Repository` (97 unknowns start there), `ProcessBuilder`,
gix and jiff.

### Readers and writers handed in (done)

A function's `Read`/`Write` parameters that it reads or writes, directly, with `write!`, or by
handing them on, are recorded in `Func::io_params` and in dependency summaries as `io PATH`.
A call that passes a reader or writer of a known std type gets the effect.

Measured on cargo and all 364 of its dependencies:
- 217 functions read or write a parameter.
- 5 effects are new, each confirmed by hand: proptest's `ForkOutput::append`, `ping` and
  `terminate`, gix-config's `FileTransaction::commit` (it writes a `File` through
  `write_to`), and tokio's blocking read of a `File`.
- The other matches already had the effect from another call.
- With the index, functions with an unknown effect went from 723 to 710, and unknown pairs from
  1567 to 1537.
- No change on just.

Then writers kept in structs (done): a struct's methods that read or write a field typed by
one of its type parameters make the function that stores a parameter there read or write it.
Found on cargo's dependencies, among others:
- serde_json's `Serializer` (so `to_writer`, `to_writer_pretty` and `Serializer::new`);
- flate2's encoders and decoders, csv's `Writer`;
- gix's `HashWrite` and `PassThrough`, tokio's `SyncIoBridge`.

Two fixes were needed on the way:
- `W: ?Sized + Write` was read as bounded by `Sized`.
- serde_json's `io` facade (`mod imp;` without std, `use std::io as imp;` with it) resolved to
  the no-std module. A module and an import of a std module of the same name now resolve to
  the import. A module and a function of the same name (`mod run; pub use run::run;`) are
  left alone: an earlier version of the rule lost just's `main` its effects.

No new effect in cargo or just: every call that hands these a value of a known std type
already had the effect another way. Functions with an unknown effect: 710 to 709 with the
index. The gain is in summaries: a crate calling `serde_json::to_writer(file, ..)`, or
handing a `File` to a flate2 encoder, without opening the file in the same function.

Not done:
- `write!` on a `dyn Write` returned by another crate (`write!(shell.err(), ..)`, 61 calls in
  cargo). `show` already lists these as "maybe reached" through `Shell::err`.

### C libraries: libgit2 (done)

git2 is a thin layer over `libgit2_sys` (`try_call!(raw::git_x(..))`), and only five of its
functions (clone, fetch, push, connect, download) had a rule, so `Repository::open` was a wrong
"no". There are now 189 rules for libgit2 functions, checked against the 683 that
libgit2-sys binds:
- `fs.read`: opening and discovering a repository, lookups, status, diffs against the work
  tree, config reads, revparse and revwalk, merge bases;
- `fs.write`: init, index writes, checkout, reset, commits, refs, branches, tags, config
  writes, stash, rebase;
- `net` and `fs.write`: clone, fetch, download, push (a rule's effect may now be several,
  joined by `+`); `net`: connect, ls;
- `time`: `git_signature_now`.

A rule ending in `*` matches the rest of the last segment only (`git_repository_open*` is
`open`, `open_bare`, `open_ext`); the few pure functions such a prefix would catch
(`git_reference_iterator_free`) have an empty rule.

Two fixes in git2 itself removed most of `Repository`'s unknowns:
- `use std::str;` written in a function body now names the receiver of
  `str::from_utf8(b).unwrap()`. Before, `.unwrap()` linked by name to `Cred::unwrap`, whose drop
  calls a C function pointer, and `Repository::path` had every effect unknown.
- A call into a std module that returns something fnreach has no table for is a std value,
  not "any type".

On cargo: 23 functions gain an effect, all through libgit2 (`GitRepo::discover` reads,
`GitRepo::init` and `libgit2::reset` write, `resolve_ref` reads); 3 `fs.read?` become certain.
Functions with an unknown effect: 709 to 700; (function, effect) pairs 1536 to 1493. No change
on just.

### First run (done)

A first run on cargo took 190 s, 160 of them summarizing its 364 registry crates. Now 30 s,
16 of them for the crates. Apart from the wrong entries the first change removed, the
summaries are the same, and so are cargo's and just's effects.
- Each crate's analysis saw every summary made before it: 120 000 entries by the end, read in
  full by several passes per crate, so a crate of a dozen functions took 0.35 s. It now sees
  the summaries of the crates below it only, which is also all its cache key covers. Analysis:
  117 s to 32 s. This fixed wrong summaries too: with two versions of a crate (rand_core 0.6
  and 0.10), the one made last stood for both, and rand 0.10 got `?env` and the rest through
  `BlockRng64`, which only rand_core 0.6 has. 111 summary entries in 9 crates lost a wrong
  effect.
- Where a dependency's effects happen (`places`) took 17 s, 9 of them on syn: a fixpoint that
  took every callee's places again each round. A caller now takes a callee's again only when
  they changed: 1.9 s.
- Crates are summarized on all cores, each once the crates below it are done. A crate that
  panics fnreach is a warning, not the end of the run.

What is left on cargo: 6 s for the path dependencies (one after the other) and 5 s for cargo
itself, which a warm run pays too.
