# fnreach

**Static reachability analysis for Rust: what a function can do through everything it calls,
by which chain of calls, and who calls it.**

fnreach reads a crate's source (no build needed) and answers questions like these with one
command each:

- *Can `--list` on an untrusted file start a process?* A function's **effects** through every
  chain of calls: writing files, starting a process, using the network, reading the
  environment, panicking, and so on.
- *How does `main` get to the confirmation prompt?* The **chain of calls**, with the file and
  line of every call and the `if` or `match` arm it is under.
- *Who has to change if this function gets a new parameter?* Its **callers**, all the way up
  to `main`.
- *Did this pull request make something reach the network?* The **effects a change adds**, as
  a check for CI.

Every answer says how sure it is: a **yes** with the chain as evidence, a **possible** (`?`),
an **unknown** that names the call fnreach could not follow, or a **no** that is a proof under
stated assumptions.

It is for code review and audits, for CI, and for coding agents, where one call returns what
otherwise takes a series of greps and file reads. [How much that helps](#does-it-help) depends
on the question.

**Status:** 0.1, experimental. Developed and tested on Windows, and measured on two crates
([just](https://github.com/casey/just), 29k lines, and
[cargo](https://github.com/rust-lang/cargo), 105k lines) by its author only.

## Examples

On [just](https://github.com/casey/just) (29k lines). How does `main` reach the `[confirm]` prompt?

```text
$ fnreach path main Recipe::confirm
crate::bin_just::main  (src/main.rs:8)
  -> crate::run::run  (call at src/main.rs:23)
  -> crate::run::run::{closure@22}  (call at src/run.rs:22)
  -> crate::subcommand::Subcommand::execute  (call at src/run.rs:24)
  -> crate::justfile::Justfile::run  (call at src/subcommand.rs:109)
  -> crate::justfile::Justfile::run_recipe  (call at src/justfile.rs:251)
  -> crate::recipe::Recipe::confirm  (call at src/justfile.rs:540)
6 calls (a shortest chain; there may be others)
```

Can finding the justfile write to disk?

```text
$ fnreach show Search::search --effect fs.write
crate::search::Search::search: yes, fs.write. One call chain that does it (each call with its site):
   1. crate::search::Search::tempdir_justfile (under `match &config.search_config: SearchConfig::FromStandardInput { working_directory }`)   (called at src/search.rs:54: `let (justfile, tempdir) = Self::tempdir_justfile(config, &source)?;`)
   2. std::fs::write(&justfile) at src/search.rs:149
Distinct places where `fs.write` happens in what `crate::search::Search::search` calls (2; certain ones first, each with the shortest way there):
  - std::fs::write(&justfile) at src/search.rs:149 [in `Search::tempdir_justfile`, called at src/search.rs:54, src/search.rs:117]  (via search::Search::search:54 -> search::Search::tempdir_justfile:149)
  - std::fs::DirBuilder::create(&path) at tempfile-3.27.0/src/dir/imp/unix.rs:20, from `tempfile::Builder::tempdir_in` at src/search.rs:141 (under `if let Some(tempdir) = &config.tempdir`), and from `tempfile::Builder::tempdir` at src/search.rs:143  (via search::Search::search:54 -> search::Search::tempdir_justfile:141)
Every call in `crate::search::Search::search` that leads to `fs.write` (6; ...):
  ...
```

Can `just --list` start a process?

```text
$ fnreach show Subcommand::list --effect process
crate::subcommand::Subcommand::list: no `process`. fnreach followed every call from it: 81 functions of this crate are reachable, and none of them does `process`, directly or through a call into another crate that the effect rules cover, and every call on the way was followed. 86 of the calls on the way can run one of several functions (trait objects, generics); every possible target was followed. Its effects are {fs.read?, panic, stdout} [...]
A proof, assuming: std, FFI and `*-sys` functions do only what the effect rules say; macros do nothing beyond the arguments fnreach parses; calls std or a library makes back into this crate (`Display` in `format!`, a callback a library keeps) are not followed; and a method call on a value of unknown type does at most what the methods of that name do [...]
```

Who has to change if `Recipe::run` gets a new parameter?

```text
$ fnreach callers Recipe::run
crate::recipe::Recipe::run  (src/recipe.rs:236)
  <- crate::justfile::Justfile::run_recipe  (calls it at src/justfile.rs:557)
    <- crate::justfile::Justfile::run  (calls Justfile::run_recipe at src/justfile.rs:251 under `match &config.subcommand: Subcommand::Choose { .. } | Subcommand::Run { .. }` and `for invocation in invocations`)
      <- crate::subcommand::Subcommand::choose  (calls Justfile::run at src/subcommand.rs:372 under `for line in stdout.lines()`)
        <- crate::subcommand::Subcommand::execute  (calls Subcommand::choose at src/subcommand.rs:101 under `match self: Choose { chooser }`)
          <- crate::run::run::{closure@22}  (calls Subcommand::execute at src/run.rs:24)
            <- crate::run::run  (calls run::{closure@22} at src/run.rs:22)
              <- crate::bin_just::main  (calls run::run at src/main.rs:23)
      <- crate::subcommand::Subcommand::execute  (calls Justfile::run at src/subcommand.rs:109 under `match self: Command { .. } | Evaluate { .. }`)  (its callers are listed above)
      <- crate::subcommand::Subcommand::run  (calls Justfile::run at src/subcommand.rs:219)
        <- crate::subcommand::Subcommand::execute  (calls Subcommand::run at src/subcommand.rs:115 under `match self: Run { arguments }`)  (its callers are listed above)
    ...
all transitive callers (each can reach it; the conditions on the way decide whether it does): 11 functions (all through plain calls), in 4 modules: [...]
```

Can `cargo publish` write the credentials file? In cargo it calls the function that does, but
never with a value that gets there:

```text
$ fnreach path commands::publish::exec save_credentials
no call path from crate::bin_cargo::commands::publish::exec to crate::context::save_credentials for the values passed on the way
  the shortest chain in the graph stops in crate::util::credential::token::TokenCredential::perform: it is called with `action` = `Action::Get` (passed by crate::util::auth::auth_token_optional at src/util/auth/mod.rs:436), and its call of crate::context::save_credentials is at src/util/credential/token.rs:50 under `match action: Action::Login(options)`
```

## Install

fnreach is not on crates.io yet. With a Rust toolchain, from git:

```sh
cargo install --git https://github.com/IyanRS/fnreach fnreach
```

Or from a checkout: `cargo build --release`, then `target/release/fnreach`.

## Use

Run it in a crate's directory, or pass `--root DIR`.

| Command | Answers |
|---|---|
| `fnreach overview` | The crate's design on one screen: its parts and the calls between them, where I/O happens, the entry points and the `match`es that dispatch, the types in the most signatures, the functions called from the most parts |
| `fnreach type NAME` | Where values of one type come from and go: the functions that make one, take one (`&mut`, `&`, by value), the struct fields that hold one, its methods by how many functions in other parts call them |
| `fnreach show NODE..` | The function's calls in source order with the condition each is under, where it returns an error, panics or warns (with the message), each effect with the places it happens, what is not ruled out, its callers |
| `fnreach show NODE --effect net,process` | Yes, possible, unknown or no for each effect, with the whole chain and every other call that leads to it |
| `fnreach callers NODE` | Who calls it, as a tree up to the entry points |
| `fnreach path FROM TO` | A shortest chain of calls between two functions |
| `fnreach in FILE` | The functions of a file, one line each, with their effects |
| `fnreach tree` | Modules with their effects |
| `fnreach changes [REV]` | What the working tree's changes since a git revision do to effects |

`NODE` is a path (`crate::search::Search::search`), a unique tail of one (`Search::search`,
`main`), or `FILE.rs:LINE` for the function holding that line. Run `fnreach` alone for every
command and option. [docs/usage.md](docs/usage.md) has the details: exact method resolution
with a rust-analyzer index, dependencies, your own effect rules, `--assume dry_run=true`.

The first run on a crate reads its dependencies from cargo's source cache and summarizes each
one, on all cores: 30 s for cargo's 364 on 16 cores (it prints how far it is). The summaries
are cached per crate version, and later runs take seconds: 3 on just, 7 on cargo.

### Effects

`fs.read` `fs.write` `fs` `net` `process` `env` `thread` `time` `random` `stdin` `stdout`
`stderr` `panic` `unsafe`. They come from rules for std and common crates (`std::fs::write` is
`fs.write`, `std::process::Command::spawn` is `process`); add your own in `fnreach.toml`.

### Reading an answer

| You see | It means |
|---|---|
| `fs.write` with a chain | Yes: there is a chain of plain calls to a place that does it. The chain is one way; the places list has the others. |
| `fs.write?`, `maybe reached:` | Possible: every way there goes through a call fnreach cannot pin to one function (a method on a value of unknown type, one of several trait implementations, a `Drop`). |
| `unknown {net}` | Not ruled out: a reachable call could not be followed (a dependency without source, a function pointer from elsewhere). `--effect net` names those calls. |
| `no` | A proof: every reachable call was followed and none does it. The assumptions are printed with it. |

## In CI

```sh
fnreach changes origin/main --fail-on net,process
```

exits with 1 when the changes since `origin/main` make some function gain one of those effects,
and reports where the effect enters and which callers inherit it. `--sarif` writes the same for
GitHub or GitLab code scanning.

## For coding agents

An agent that is only told fnreach exists will mostly not use it. A short note on which
questions it is for changes that: [docs/agents.md](docs/agents.md) has the note, and a Claude
Code hook that adds fnreach's facts to file reads.

## Does it help?

Measured with Claude models as the agent; the full method, every run and the caveats are in
[docs/benchmarks.md](docs/benchmarks.md).

| Kind of task | Result |
|---|---|
| Effect questions on cargo, 105k lines ("can this function reach the network?") | Sonnet: 29 turns down to 4, same answers. A small local model: 33% right up to 96%. Best case: the author wrote these questions. |
| Six everyday tasks on just, fnreach available but not suggested | No saving. Agents ignored it in four of six. Answer quality equal. |
| Three of those tasks again, with the note for agents | 15% to 42% fewer tokens. Not independent: the note was written from these tasks. |
| Three new tasks on cargo, written before fnreach was run on them, with the note | A third fewer tokens (6% to 50% by task). Answers as good on two tasks and worse on one, where agents read "can reach" in the call graph as "does" (fnreach now rules that case out itself, see [Limits](#limits); two more runs then gave the right answer, unjudged). Slower on the clock. |
| Finding the files to change from an issue's text | No gain. Grep is enough. |

In short: it saves tokens when the question is about effects or call chains across many
files, and nothing when a grep answers it. What it prints is what can happen, not what does:
an agent that stops reading the code because of it gives worse answers. It has been measured
on two crates by its author and by no one else.

## How it works

fnreach parses the crate with `syn` and builds a call graph: paths are resolved through `use`
declarations, method calls by the receiver's type (exactly, when given a rust-analyzer SCIP
index). Each dependency is summarized once from cargo's source cache. Effects start at rules
for std and common crates and go up the call graph to a fixpoint, each with the chain it came
by. Calls with several possible targets, calls it cannot follow and calls made only for some
argument values are kept apart, which is what makes the four kinds of answer.
[docs/how-it-works.md](docs/how-it-works.md) has the details.

## Limits

- **Can, not does.** A function is a caller of everything its body calls. fnreach follows the
  arguments written out at a call (`open(path, false)`, `perform(Action::Get(..))`,
  `run(None)`) into the `if`, `match` or `if let` that tests them, through functions that pass
  them on, and leaves out the calls made only for other values. A value computed at run time
  it does not evaluate: it prints the condition each call is under, and that is the function
  to read before saying "yes, this command does that".
- **No type inference without an index.** A method call on a value whose type the code does not
  spell out is linked to every method of that name in the crate, and effects through it are
  marked possible. A rust-analyzer SCIP index (`--scip`) makes calls exact.
- **One platform's code.** Of two files chosen by `#[cfg(unix)]` and `#[cfg(windows)]`, fnreach
  reads one and says so.
- **Macros.** Only the arguments fnreach can parse as expressions are followed. Procedural macros
  and generated code are not seen.
- **Calls back into the crate** from std or a library (a `Display` impl run by `format!`, a
  stored callback) are followed only when the closure or function is visible where it is
  passed.
- **Effects are as good as the rules.** A crate that does I/O through FFI needs a rule, or shows
  up as unknown.
- **Rust only.**

[docs/how-it-works.md](docs/how-it-works.md) says what a "no" assumes and how each of these is
handled. [fnreach/ROADMAP.md](fnreach/ROADMAP.md) lists what is planned.

## Related work

- [cargo-capsec](https://docs.rs/crate/cargo-capsec/0.2.2/source/README.md): capability audits
  for people and CI.
- [cargo-capslock](https://alpha-omega.dev/?p=1575): capabilities per binary.
- [Codebase-Memory](https://arxiv.org/html/2603.27277v1): a name-matched code graph for agents.
- LSP servers exposed as MCP tools (Serena, rust-analyzer MCP): navigation without effects.

fnreach's part is the combination: effects through the whole call graph, the chain as evidence
with conditions, an explicit unknown, and output sized for a model's context.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT) at your option.
