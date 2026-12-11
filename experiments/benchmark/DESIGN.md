# Agent benchmark: does the `lod` tree help a coding agent?

> **Name.** The tool was called `lod` (level of detail) until 2026-12-09, when it was renamed
> `fxmap`. This document is a dated record, so text written before then keeps the old name; it
> means the same tool. See the amendment "The rename to fxmap" for what changed in the harness.
> On 2026-12-11 the tool was renamed again, to `fnreach`; the harness keeps `fxmap`.

Status: design, not built yet. It follows the history experiment
([../history/REPORT.md](../history/REPORT.md)), which showed that the coarse
view is cheap to keep current. That experiment said nothing about whether an
agent does better with the view. This benchmark measures that.

## Questions and hypotheses

Hypotheses are fixed before any run.

| ID | Hypothesis | Measured by |
|---|---|---|
| H1 | Giving the agent `lod` tools lowers cost per task without lowering the resolve rate | Arm B vs. A |
| H2 | Pre-loading the coarse view lowers cost further, because the map sits in a cached prefix | Arm C vs. B |
| H3 | The benefit is larger on tasks whose fix spans several modules | Interaction with the task stratum |
| H4 | The benefit grows with repository size; at `just`'s size, putting the whole repo in context may still win | Arm R on `just`; phase 3 on larger repos |

A null result on `just` is a real possibility and would still be informative.
At 172k tokens the whole crate fits in a 1M context, so H4 predicts that
`lod`'s case has to be made on larger codebases.

## Arms

All arms use the same model, effort setting, system prompt, task text, budgets
and harness. Only the tools and the preloaded context differ.

| Arm | Tools | Preloaded context |
|---|---|---|
| **A: plain** | `list_dir`, `read_file` (line ranges), `grep` (regex), `edit` (exact string replace), `write_file`, `cargo` (build, check, test, fmt, clippy; offline) | none |
| **B: lod tools** | A plus `lod_tree(from, depth)` and `lod_show(node)` | none |
| **C: lod map** | same as B | `lod tree` output for the crate, about 15k tokens on `just`, in the cached system prompt |
| **R: whole repo** (reference) | same as A | All of `src/` (inline tests included), about 180k tokens, in the cached system prompt. Only feasible below about 500k tokens. |

The `lod` tools re-analyze the working tree on every call (about 0.5 s), so
they reflect the agent's own edits. Tool descriptions are written to the same
length and tone across arms, and they don't tell the agent which tool to
prefer.

`lod`'s spec features (`lod.toml`, `check`, staleness) are not part of this
benchmark. `just` has no spec, and adding one would be our work, not the
agent's. Spec-first development needs its own experiment (phase 4).

## Tasks

### Source: `just`'s own recent history (SWE-bench style)

- **Why `just`.** It has clean, single-purpose commits, and almost every
  behavior change ships with an integration test in `tests/` (120 test files).
  The tests drive the real binary and check exact output.
- **Supply.**
  - 259 first-parent commits since 2026-06-01 touch `src/`.
  - 214 of them also touch `tests/`.
  - Sampled titles are well-formed tasks: "Add `len()` function", "Detect
    module cycle when path uses `..`", "Ignore broken pipe errors when
    printing to standard output".
- **Contamination.** Use only commits after the evaluated model's training
  cutoff. Recent history is plentiful, so this costs little.

### Mining pipeline (no model tokens)

1. **Pick candidates:** first-parent commits after the cutoff whose diff
   touches `src/` and `tests/`. Drop release and docs-only commits.
2. **Split the commit** into the *gold patch* (`src/` and everything else) and
   the *test patch* (`tests/`).
3. **Find fail-to-pass (F2P) tests:** run the suite on parent + test patch,
   then on parent + test patch + gold patch. A test is F2P if it fails before
   and passes after. Pass-to-pass (P2P) tests are the ones that pass in both
   states.
4. **Keep the task** only if:
   - it has at least one F2P test,
   - the gold patch passes 3 runs out of 3 (no flaky tests),
   - the empty patch fails.
5. **Write the task statement** from the PR title, PR body and linked issue
   (fetched with `gh`).
   - `just`'s tests compare exact output, so the statement must give the
     expected user-visible behavior: exact error text, flags and output
     format, taken from the test.
   - It must not give implementation hints.
   - This follows SWE-bench Verified's lesson: an underspecified task measures
     guessing, not engineering.
   - Every statement gets a human review. If an LLM drafts statements, its
     tokens are reported separately and are not charged to any arm.
6. **Assign strata.** Size is the number of `src/` files in the gold patch:
   1, 2–4, or 5 and up. Kind is bug, feature or refactor. H3 is tested on
   size.

**Target:** about 100 tasks after filtering, with at least 25 in the 5+ files
stratum. That stratum is small in history and may need an older date window.
Report that if so.

**As built in P0** (see [README.md](README.md)). These points differ from the steps above
and must be closed before P1:

- **Gold runs.** Validation runs the gold state twice, not three times. A test must pass in
  both runs to count, and tests that pass in only one are recorded as flaky. Grading retries
  failed tests once on their own.
- **Empty patch.** There is no separate empty-patch run. A task with an F2P test fails with
  the empty patch by construction, and the scripted no-op model confirms it.
- **Statements.** just's commits have titles only and `gh` is not installed. So
  `statement.md` is the PR title, plus the acceptance tests shown as a diff. That gives the
  exact expected output, but the tests also hint at the implementation. Writing statements
  that describe behaviour and getting them reviewed is still to do.
- **Kind.** Bug, feature or refactor is not assigned yet. Only the size stratum is.
- **Platform.** Tasks were validated on Windows. Re-validate them on the Linux sandbox
  before P1, because the P2P sets will differ.

### Isolation

- **Working copy.** Each run gets a fresh copy of the parent commit, made with
  `git archive` and then a fresh `git init` holding one commit. The agent
  cannot read future history or the gold patch.
- **Tests.** The test patch is withheld during the run and applied only at
  grading.
- **Network.** Cargo is offline: dependencies are vendored beforehand, so
  there is no network.
- **Platform.** Runs execute on Linux (WSL2 or a container) so that the test
  suite matches `just`'s CI. Some tests are `cfg(unix)`.

### Grading

A run **resolves** its task if every F2P test passes and every P2P test still
passes after the test patch is applied to the agent's final tree. Grading is
fully automatic.

## Metrics

Everything is logged per request, from the response's `usage`:

- `input_tokens`
- `cache_creation_input_tokens`
- `cache_read_input_tokens`
- `output_tokens` (includes thinking)

From these logs:

| Metric | Role |
|---|---|
| Resolve rate, pass@1 | primary (quality) |
| pass@k for k = 1…5 | primary (quality), from n = 5 samples per task and arm, with the unbiased estimator `1 - C(n-c, k)/C(n, k)` |
| **Cost per resolved task** (USD, from the published per-token prices including cache reads and writes) | primary (efficiency). Cost per run hides a cheap arm that gives up early. |
| Tokens by category (uncached input, cache write, cache read, output) | Raw tokens are reported next to dollars, so prices can change without invalidating results. |
| Turns, tool calls by tool, wall time | secondary |
| Source bytes read via `read_file` / `grep` | secondary (navigation cost) |
| Localization: did the agent read and edit the gold files; turn at which it first opened one; precision and recall of edited files vs. gold | secondary (explains *why* an arm wins) |
| Regressions: P2P failures | secondary |

**Tree-building cost** is 0 model tokens: it is deterministic. Its CPU time
is logged anyway. In arm C the preloaded map is ordinary input tokens, cached
after the first request, so it is charged to that arm automatically.

## Harness

- **Stack.** Python, with the official `anthropic` SDK and a manual tool-use
  loop on the Messages API.
  - The loop is ours so that every arm runs through identical code. That way
    differences come from tools and context alone.
  - Each request's `usage` is logged unmodified.
  - The tools run locally, next to the Rust toolchain and the `lod` binary.
- **Alternatives considered:**
  - *Managed Agents.* Anthropic would host the loop and sandbox. We'd lose
    control of the toolchain image, and session-runtime billing would mix
    into cost per task.
  - *Claude Agent SDK.* It is closer to how people actually use agents, so it
    is a good phase-5 check with `lod` exposed as an MCP server. But its
    built-in tools and context management are not ours to hold constant.
- **Model.** Default `claude-opus-5-5`, with the effort set explicitly
  (`output_config.effort`). Its default is `medium`; we plan `high` for
  agentic coding.
  - Thinking can't be disabled on this model. Thinking tokens are billed as
    output and counted.
  - Pricing at the time of writing: $4/M input, $0.20/M cache read, $20/M
    output.
  - Running a cheaper model (`claude-haiku-5-5`, `claude-sonnet-5-5`) is an
    open decision. A small model getting a bigger lift from structure would
    be interesting for the original "small specialized coder" idea.
- **Conversation.** History is append-only: assistant content, thinking blocks
  included, is passed back unchanged. There is no context editing or
  compaction within a run, so context strategy stays a property of the arm,
  not the harness.
- **Caching.** Every arm uses the same automatic prompt caching. We check that
  `cache_read_input_tokens` is above 0 after the first turn of every run.
- **Refusals.** There are no server-side model fallbacks, because a fallback
  model would contaminate the arm. A `refusal` stop reason ends the run as
  unresolved and is reported separately.
- **Budgets per run:**
  - 80 model turns
  - 3M total input tokens
  - 45 minutes
  - `run` commands time out at 10 minutes each
  - Hitting any budget counts as unresolved and is reported as its own
    outcome.
- **Logs.** A JSONL transcript per run (requests, usage, tool calls, results
  truncated to the same limit the agent saw) plus a results table. Every
  number in the report is recomputable from logs.
- **Order.** Runs are interleaved across arms and tasks in random order, so
  API-side drift (time of day, load) doesn't line up with an arm.

## Analysis

- **Pairing.** The design is paired by task. Each task contributes one
  per-arm resolve rate (mean of 5 samples) and one per-arm median cost.
- **Resolve rate.** The difference between arms is reported with a paired
  bootstrap confidence interval over tasks (10k resamples).
- **Cost and tokens.** The paired log-ratio B/A, C/B and R/A, with a
  bootstrap CI. It is reported as a geometric-mean ratio, for example
  "B costs 0.72× A".
- **H3.** The same comparisons within each size stratum, plus the interaction
  (whether the ratio differs between strata).
- **Decision rule.** H1 is supported if the upper bound of the 95% CI on
  B/A cost per resolved task is below 1. The resolve-rate difference must
  also have a CI lower bound above −5 percentage points (non-inferiority).
  Otherwise we report it as not shown.
- **Sample size.** Final n is set after the pilot, from the observed
  per-task variance. The target is to detect a 20% cost difference and a
  10 pp resolve-rate difference.

## Phases

| Phase | What | Model spend |
|---|---|---|
| **P0: build** | Mining pipeline and task validation (gold passes, empty patch fails, no flakes); harness with arms A, B, C, R; dry runs with a scripted fake model to test the loop and the logging | none |
| **P1: pilot** | 20 tasks (all strata) × 4 arms × 2 samples = 160 runs. Look for bugs, check variance, read transcripts for tool misuse, and fix tool descriptions *once*, before the main run. | small; estimated from the first 10 runs before continuing |
| **P2: main (`just`)** | About 100 tasks × 4 arms × 5 samples = 2,000 runs. Tests H1–H3, and H4 at this size. | the main cost; quote it from the pilot before starting |
| **P3: scale** | `lod` workspace support (multi-crate, cross-crate resolution), then 1–2 large Rust workspaces over 1M tokens, where arm R is impossible. Tasks mined the same way, or the Rust subsets of Multi-SWE-bench / SWE-bench Multilingual for outside comparability (contamination risk noted). Tests H4. | similar to P2 |
| **P4: spec-first** | A separate experiment: build features top-down from a `lod.toml` spec vs. directly. | later |
| **P5: realism check** | `lod` as an MCP server inside the Claude Agent SDK / Claude Code vs. without it, on a P2 subset | later |

**Cost estimate (to be replaced by pilot measurements).** A run of about 40
turns, with context growing to about 80k tokens mostly served from cache, is
roughly $1–3 on Opus 5.5. That puts the pilot at a few hundred dollars and P2
at roughly $2–6k. The same runs on Haiku 5.5 would cost about 1/40 as much.

## What `lod` needs before P1

1. **Agent-facing output.** `tree` and `show` work as they are. Check that
   their output is compact enough for a tool result. A flat root of 136
   modules is long, which may call for virtual grouping nodes; this should be
   decided after the pilot, not before.
2. **Speed.** Re-analysis on every call is about 0.5 s on `just`, which is
   fine.
3. **No spec required.** `just` has no `lod.toml`, and `lod tree` already
   runs on it as is.
4. **Stable tool output.** Output ordering must be deterministic so that
   identical states give byte-identical text, which keeps prompt caching
   effective. It already uses `BTreeMap`. Checked in P0: two runs of `lod tree`
   (60 kB) and two runs of `lod tree --all` (90 kB) on `just` are byte-identical.

## Real work on cargo (plan, fixed 2026-12-08, before any task is built)

**Why.** The effect-question sets ask what `lod` computes, so they measure it where it
is strongest. The blind sets took my bias out of the answers, not out of the choice of
questions. The one test made from tasks nobody chose, localization from real cargo issues, found
no gain. The next comparison is real work: fix real issues in a large crate, graded by the
project's own tests, on tasks picked by a rule before `lod` is looked at.

**Amended 2026-12-08, before any task is built.** A review of the plan found three gaps, and
the plan below closes them:

1. Grading only re-ran the tests in the files the PR touched. That cannot see a change that
   breaks something elsewhere, which is the mistake `lod_callers` exists to prevent. Runs that
   pass that grade now also run the whole testsuite (see *Task build* and *Primary measures*).
2. In every earlier run on real work (the `just` pilot, cargo localization), arm B called `lod`
   0 times. A null B − A result would not say whether `lod` doesn't help or the agent just
   doesn't reach for it. An exploratory arm **B+** tells the agent what the tools are for (see
   *Arms*).
3. Most candidates change one module, and grep finds those quickly. A stratum of the candidates
   whose fix spans several modules is now fixed in advance (see *Strata*). It is reported
   separately and is not the headline.

**Amended again 2026-12-08, before any task is built: `lod show` is compact by default.** On
`q-cargo-net` with a 9B local model at 32k tokens, a `lod_show` result was about as long as a
163-line read (median 2,100 characters, up to 9,000): every effect printed its whole call chain,
fully qualified, and every caller and callee was listed. Now each effect gets one line (the first
call on the way and where the effect happens, with the count of hops between), and at most 8
callers and 8 callees are listed. `--effect NAME` prints one chain hop by hop, and `--full` gives
the old output. On the 12 `q-cargo-net` functions this takes results from 1.1–9.1k characters to
1.1–3.1k, and the effects `lod` reports, and so its answers, are unchanged. The `lod_show` tool
takes `effect` and `full`: an exception, made here, to the rule below that tool descriptions
stay as committed with this plan. This changes what B and B+ see, not how any arm is graded.

**Arm H added 2026-12-08, before any task is built (exploratory).** B and B+ show that the
agent either doesn't call `lod` or calls it and then reads the code anyway. **H** gives `lod`'s
facts without a call: A's tools exactly, no `lod_*` tools, and every `read_file` of a `.rs` file
ends with what `lod in FILE START END` says about the functions defined in the lines read (one
line each: effects, callers and callees within the crate), from the task's SCIP index. A
function is annotated once per run. The note is at most 1,500 characters and fits inside the
same result cap as every arm's reads (the code gives way to it). H − A measures `lod`'s facts
delivered passively, which doesn't depend on the agent choosing a tool. H is tried on
`q-cargo-net` with a local model first; whether it joins the cargo runs, and at how many
samples, is decided before those runs start, and it is never the headline.

**`lod` answers and arm L, 2026-12-09, before any task is built (exploratory).** Transcripts of
the 9B model on `q-cargo-net` at 32k and 64k showed four costs that do not depend on the model:
every arm opens by reading 5 to 9 whole files; wrong node names cost turns (`lod_tree` on a
function was an error); "no such effect" came back as an error, and the model then checked it by
reading; and a witness chain gave no call sites, so checking one meant reading whole regions.
Changes to `lod`, which B and B+ see from here on:
- `show --effect E` answers yes with one call chain and the file and line of each call, or no
  with what was searched (how many functions are reachable, how many calls have several
  targets, all followed, and what `lod` cannot see). Neither is an error.
- An unknown node gets suggestions (`did you mean`); `tree` on a function shows the function;
  a node can be given as `FILE.rs:LINE` (the 64k B+ run asked `lod_path` for that 8 times).
- The "no" answer says that a function's effects don't include what its callers do (the same run
  answered "yes" for two functions because their callers reach the network).
- `lod in [FILE] --json` gives every function's span, signature, effects and counts.

**Arm L** builds `lod` into the tools every agent already uses: `read_file` of a `.rs` file
longer than one read returns an outline of its functions (line ranges, effects, callers) instead
of its first lines; a read ends with `lod`'s facts about the functions in the lines read (as in
H); a grep hit in a `.rs` file names the function it is in. It also has `lod_show`, `lod_callers`
and `lod_path`, but not `lod_tree` (the outline replaces it), and no hint in the system prompt.
L is what "use `lod` without being asked to" looks like; H isolates the passive notes alone.

**Arm T, 2026-12-09, before any task is built (exploratory).** L, plus a paragraph in the system
prompt (`LOD_TRUST` in `bench/tools.py`) that says what `lod` is exact about (effects, callers and
paths over every resolved call, all targets of trait and generic calls), to take those answers as
true and not re-check them, to ask `lod` first for questions about reach, to read code for what
`lod` doesn't tell, and the only cases worth checking by hand (`?` effects, function pointers,
stored closures, macro-generated code). In every local run so far, models that had `lod`'s
correct answers kept reading to confirm them until they ran out of turns or context. T measures
how much of that a calibrated instruction removes. On real work it also carries a risk A doesn't:
where `lod` is wrong, the agent is told not to look.

**`lod show` call sites and siblings, 2026-12-09, before any task is built.** A model-free check
on the 48 cargo PRs of the pool (`bench/neighborhood.py`, results in `runs/neighborhood.json`):
for the 18 PRs that change two or more existing functions of the crate, starting from one of
them, how many of the others does each neighborhood hold, at what size. The other functions of
the same type or module, as a list of signatures, held 32% of them in a median 2.1k characters;
the whole file 40% in 40k; `lod`'s callers and callees 18% in 2.9k; grep for the name 16% in
1.9k. Changes in other files than the seed's were found by nothing compact (7-11%): they share a
concept (a flag, a config key), not a call. So `lod show` on a function now lists, in place of
the callers' names, each caller with the line where it calls the function (how it is used), and
the other functions of its type or module (the 12 nearest, with their signatures); `lod in`, and
so the read notes of arm L and the Claude Code hook, add up to three call sites from outside the
lines read. Arm T runs with this `lod`, and L is rerun with it, so that T against L measures the
trust paragraph alone; earlier runs of B, B+, H and L used the `lod` before it.

**Arm T2 and the "not certain" answer, 2026-12-09 (exploratory).** T's only wrong answer in the
mixed question run was "can `GitSource::download` reach the network?": `lod` said `net?`, through
the blanket `impl Source for &mut T` that forwards `(**self).download` to one of 7 impls, and the
model took the `?` as a yes. `lod show --effect` now says an unsure effect is "not certain ... a
possible but unproven" effect, names the step of the chain the answer turns on (the call with
several targets), says that the answer is no if the type it is called on does not lead to the
effect, and, when that call is made on a generic, points at the call one step up where the type is
decided. T2 is T with the trust paragraph's sentence about `?` replaced by: "not certain" is not a
yes; read the call it names and the call site it points to. T2 runs with this `lod`.

**Receiver types in "not certain" answers, 2026-12-09 (after the T2 runs).** T2 did not fix
`GitSource::download`: both 9B samples read the two call sites the answer pointed to and still
answered yes, because deciding needs the type of `self.path_source`, which they never looked
up. A fix inside the call graph (resolving the blanket `impl Source for &mut T` per caller) would
fix only this: cargo has one such impl and `just` one, while 29 uses of `dyn` crate traits, which
no static analysis can resolve, make most uncertain calls. So `lod` now reads the declared types
of fields, parameters and locals from the SCIP index's hover text, records for each method call
the field or variable its receiver starts from, and an uncertain `--effect` answer adds, at the
decisive call (and at the call one step up when it is in a generic function), "`.m()` is called
on a value that comes from `x`, declared `x: T`"; when that type names some of the possible
targets, it says whether each has the effect, and if none does, that the answer is no for a value
of that type. A model-free check over the 56 items of the cargo question tasks: of the 10 that
`lod` answers "not certain", the hint says "no" for exactly one, `GitSource::download` (gold:
no); 7 of the other 9 (all gold: yes) get the declared type (`inner: Box<dyn Source>`), which
shows the call is truly dynamic, and none gets a wrong "no". The same check shows that 9 of the
10 uncertain effects are real, so T2's "not certain is not a yes" pushes the wrong way more often
than the right one.

**Wrap-up for answers in text, 2026-12-09, before the localization runs.** The first 11
localization runs (A, L, T on `loc-cargo-*`, Qwen 3.5 9B, kept in
`runs/loc-qwen35-9b-c64k/invalid-no-wrapup/`) all ended at a turn, time or context limit without
an answer, so all scored 0, though most had read the gold file (one read it 18 times). That
measures whether a small model knows to stop, not what it found. So for question and localization
tasks, in every arm: one note is added to a turn's tool results when the context is 70% full, 8
turns remain, or 75% of the time is used ("give your answer now if you can"); and a run that hits
the turn, time or token limit gets one last turn with no tools, asked for its best answer.
Results record `wrap_note_turn` and `forced_answer`. Localization tasks get half the budget (40
turns, 25 minutes) and no `edit`/`write_file` tools (the first runs spent turns editing). A tool
that raises an OS error (a path the file system rejects) now returns the error to the model
instead of stopping the batch. Earlier question runs had neither; they ended within 2-13 turns, so
the note would rarely have fired.

**Arm N, a call graph without effects, 2026-12-09, before any N run.** Agents elsewhere get
navigation tools built on rust-analyzer's LSP (definitions, references, call hierarchy). The
question a reader asks first is whether lod's gains come from its effect summaries or just from
having an exact call graph. Arm N answers it: it is arm L, with the same tools, outline, read notes,
grep context, callers and paths from the same SCIP index, but lod runs with `LOD_NO_EFFECTS=1`, so
no output (tool results, outline, read notes) mentions effects, `lod_show` has no `effect`
parameter, and the tool descriptions say nothing about what functions can do. N against L is the
value of the effect summaries; N against A is the value of the call graph alone. N has no system
prompt hint, like L. A real LSP server was not used: it would differ from L in more than the
effects (another index, other tool names and output), so the comparison would not isolate them.

**Computed dependency effects, 2026-12-09.** Until now, what cargo's dependencies can do came from
hand-written rules in each task's `lod.toml` (e.g. `git2::Remote::fetch = net`). lod now summarizes
the registry crates that `Cargo.lock` resolves from their sources in cargo's cache (bottom-up, so a
crate's summary uses its dependencies' summaries; binding crates `*-sys` and proc macros are
skipped, and built-in rules mark the C functions of `curl-sys` and `libgit2-sys` that move data),
and caches each summary by crate version, lod version and rules. Runs from here on record the lod
build; runs with computed summaries are not pooled with earlier ones. Whether a task keeps its
hand-written rules is decided per comparison and stated with its results.

**The rename to fxmap, 2026-12-09.** The tool is now `fxmap` and the benchmark's tools are
`fxmap_show`, `fxmap_callers`, `fxmap_path` and `fxmap_tree` (were `lod_*`); every prompt text
(tool descriptions, `FXMAP_HINT`, `FXMAP_TRUST`, `FXMAP_TRUST2`, the read notes) is word for word
what it was, with `fxmap` for `lod`. The switches are `FXMAP_NO_EFFECTS` (arm N),
`FXMAP_NO_REGISTRY` and `FXMAP_CACHE_DIR`; a task's rules file is `fxmap.toml` (`lod.toml` is
still read). Results record `fxmap_build`, the hash of the binary. Runs before the rename used the
old names, so a model saw `lod_show` where it now sees `fxmap_show`; the first runs with the new
name are also the first with computed dependency effects, so they are not pooled with earlier
ones either way. The sandbox keeps its names (`C:\lodbench`, the `lodagent` account).

**Before/after and arm N on the question tasks, 2026-12-09, before any of these runs.** The same
3 tasks and 2 samples as `runs/qmix-*` (`q-cargo-process`, `qb-cargo-net`, `qb2-cargo-fswrite`),
with the same models and limits (Qwen 3.5 9B with the 32k limits on a 64k context; Haiku 5.5 at
the defaults), arms L, T and N, into `runs/qmix2-*`. What changed from `runs/qmix-*`: the fxmap
build (computed dependency effects, receiver types in uncertain answers, the new name) and
`BENCH_TASK_RULES=0`, so no hand-written rules: fxmap knows what dependencies do only from its own
summaries. Arm A doesn't use fxmap and is not run again; its `runs/qmix-*` rows are the baseline.
Read as: L and T against their `qmix` rows (did the new fxmap, with no hand-written rules, keep or
improve the result), and N against L and A (what the effects add over the call graph, and what the
call graph alone adds). With 6 runs an arm per model, only large differences mean anything.

**`GitSource::download` resolved, and what `?` says, 2026-12-09, during the 9B `qmix2` run (the
running build is not changed).** In `qmix2`, every 9B run of L and T on `qb-cargo-net` (5 of 5)
answered "yes" for `GitSource::download` on fxmap's `net?`; gold is no. The uncertain call was
`unexpected_cfgs.config()` in `lints_to_rustflags`, and then `config.config()` in `verify_lints`:
the receiver is a `TomlLint`, a type of the `cargo-util-schemas` path dependency, reached through
the alias `TomlLints = BTreeMap<String, TomlToolLints>`, two `.get()`s and `if let Some(..)`, or
through `let Some(lints) = lints else` and `for (tool, lints) in lints`. fxmap expanded no type
alias, did not type `if let`/`let .. else`/`match` bindings or `(key, value)` loop patterns, and
did not count a dependency without effects as outside the crate, so `.config()` went to all 7 of
cargo's `config` methods. With these fixed (dependency summaries now carry their aliases and
crate names; summary version 6), the model-free check over the 71 cargo question items: 25 not
answered right becomes 21, 21 uncertain becomes 17. The 4 that changed are all gold "no"
(`GitSource::download`, `cargo_new::new` and `registry_logout` for `net`,
`checkout_with_libgit2`), and no item got worse. Of the 17 still uncertain, 14 are gold "yes", so
the legend for `?` no longer says "possible" (read as a yes) or leans either way: "unproven,
either way ... not a yes and not a no", and it names `--effect` as the way to find the call that
decides. The benchmark's own copies of the legend (`bench/tools.py`) are unchanged until the 9B
batch ends; they change with the freeze before the real-work runs.

**Read-only opens, 2026-12-09, same run.** The 3 items fxmap answered "yes" with certainty but
wrongly (`fs.write` for `open_ro_shared`, `OnDiskReports::load`, `resolve_to_string`) had two
causes. `OpenOptions::new()` matched the rule `std::fs::OpenOptions = fs.write` whatever mode was
set; with receiver types, std builders now keep their type through a chain, and an `OpenOptions`
is `fs.write` only where a write mode is set on it. Behind that, `self.shell.try_lock()` on a
`Mutex<Shell>` field was linked to cargo's `CacheLocker::try_lock` by name, because only outside
types without type arguments were taken as outside; std's generic types now are (a dependency's
are not: one may deref to a crate type). The check: 21 not answered right becomes 18, the 3 above,
nothing else changed. Against the index on cargo, std method calls wrongly linked to crate methods
go from 1518 to 1484, and missed crate-method calls from 93 to 92.

**Flaky tests during validation, 2026-12-10, after 3 of the 40 candidates were validated.** This
changes a rule fixed in advance, after seeing results; it is listed here and in the results. Of
the first 3 candidates, 1 was valid and 2 were dropped as flaky: 16927 (F2P 10) for one test,
`install::install_target_foreign`, and 16807 (F2P 220) for 6. The validator already left those
tests out of F2P and P2P, so the tasks were gradable; dropping them only cost tasks.
- **New rule.** A test that differs between the two gold runs is flaky: it is left out of F2P
  and P2P and recorded in `tests.json` and the task's `reason`. A candidate is dropped only if no
  F2P test is left, or if it does not build offline. 16807 and 16927 are re-marked valid from
  their saved test results; nothing was rerun.
- **Order.** The touched-modules gold run now comes before the full one, so a candidate with no
  F2P test stops before the 40-minute full run. The results are the same either way.
- **Scheduling.** Candidates run in order of how many test modules they touch, fewest first, so
  the large stabilization PRs (17298: 93 modules, 17354: 51) do not hold up the rest. No
  candidate is removed for its size.
- At about 1.3 hours a candidate, validating all 40 takes about two days.

**Stale builds during validation, 2026-12-10, after 8 of the 40 candidates were run.** A fix to
the harness, not to a rule. `make_workspace` extracts each commit with `git archive`, which
dates every file at the commit's time, and a worker's cargo target dir is shared across
candidates. Cargo rebuilds a local crate only when a source is newer than its last build, so a
candidate's sources could be skipped in favour of what an earlier candidate built there. It
showed in 17204 and 17220, "parent does not build": cargo's build script that ran was one
compiled for a later commit, reading `etc/man` where the parent has `src/etc/man`. A "before"
run could likewise have tested another commit's library; gold runs rebuild the crates the patch
touches, but not the workspace's other crates.
- **Fix.** Every extracted file is dated at extraction time, so it is newer than any earlier
  build. Agent runs use the same function and get the fix too.
- **Rerun.** Validation restarted with 17204 and 17220, then the candidates not yet run, then the
  6 already marked valid (16632, 16807, 16927, 17071, 17135, 17208), whose results are
  replaced by the rerun's.

**Tests broken by the harness, 2026-12-10, after 5 candidates of that rerun.** Two more harness
fixes. About 380 of cargo's tests failed in every state, so they were in neither F2P nor P2P:
- **Symlinks.** The `in` folders of cargo's snapshot tests (`cargo_add`, `cargo_init`,
  `cargo_remove`, `cargo_info`, `cargo_new` and others; 123 links) are symlinks. Extracted on
  Windows they kept git's `/`, which Windows cannot resolve. Checkouts now rewrite them with `\`.
- **Colors.** The harness set `CARGO_TERM_COLOR=never`. cargo's test support removes every
  `CARGO_*` variable it inherits, which also removed the `always` the snapshot tests set. It is
  no longer set for cargo; agents get the same environment as grading.
- With both, those modules go from about 380 failures to 8. The 8 compare an OS error message,
  which this Windows gives in Spanish; they stay out of F2P and P2P.
- **Scratch folders.** cargo's tests build their projects under `<target>/tmp`, which the shared
  target dir kept between candidates. It is now emptied before each candidate. This is a
  precaution: 17469 passed 1 of its 17 touched tests in the gold state in validation, but 17
  of 17 when rerun in another target dir, and the cause was not found. A candidate dropped for
  no F2P test now keeps its test output in `validate.log`.
- **Rerun.** Validation restarted again from the start, same order: all 40 candidates.

### Fixed in advance

- **Task pool.** `python -m bench.cargo_prs list --since 2026-06-01 --until 2026-12-07` on cargo
  as cloned on 2026-12-07 (`repos/cargo` at `3839da725`). The output is committed as
  `mining/cargo-prs.json`: 48 merged PRs that fix a linked issue and change 1 to 6 files under
  `src/`. 40 of them also change a test `.rs` file. Those 40 are the candidates; no other PR is
  added, and none is removed except by the validation rules below.
  - Check that 2026-06-01 is after the evaluated model's training cutoff. If it isn't, move
    `--since` to the cutoff before building anything, and say so in the results.
  - The 11 localization tasks are in the pool. That is fine: their runs measured file-finding,
    not fixes.
- **Task build.** Test patch: everything under `tests/` in the PR. Gold patch: the rest.
  - F2P: the tests that fail on parent + test patch and pass with the gold patch too, run twice.
  - P2P: the tests in the test files the PR touched that pass in both states. The whole
    testsuite is too slow for every grade.
  - Full P2P: the whole `testsuite` binary is run twice in the gold state. Every test that passes
    in both runs is in the full set. A test that passes in only one run is recorded as flaky and
    left out, but the task is not dropped for it.
  - A candidate is dropped only if it has no F2P test, if it is flaky (an F2P or P2P test that
    gives different results in two gold runs), or if it does not build offline. *Amended
    2026-12-10 (above): flaky tests are left out, and the candidate is dropped only if no F2P
    test is left.*
  - The validation log records every drop and its reason.
- **Strata.** The *module span* of a candidate counts the top-level modules its non-test code
  changes. Paths are normalized first: `src/cargo/X/...` (cargo's older layout) counts as
  `src/X/...`, a module is `src/<dir>` (or the file itself directly under `src/`), a helper
  crate is `crates/<name>`, and `crates/cargo-test-support` and `crates/xtask-*` are ignored as
  test or dev tooling. Computed from `mining/cargo-prs.json` before validation:
  - **Multi-module (span ≥ 2), 12 candidates:** PRs 16632, 16927, 17126, 17135, 17208, 17238,
    17298, 17333, 17335, 17388, 17806, 17826.
  - **Single-module, 28 candidates:** the other 28.
  - Validation drops are taken out of their stratum. Nothing is moved between strata.
- **Statement.** The linked issue's title and body as the user wrote them (from
  `mining/cargo-issues/`), followed by the acceptance tests as a diff, as in the `just` tasks.
  cargo's tests compare exact output, so without them both arms would mostly fail on wording.
  - Showing the tests also helps both arms find the code, which works against `lod`. That is the
    conservative direction.
  - No other hints, and no edits by hand.
  - If an issue links several, use the first one the PR names.
- **Arms.** Only the tools differ between A and B. B+ differs from B only in its system prompt:
  - **A:** `list_dir`, `read_file`, `grep`, `edit`, `write_file`, `cargo`.
  - **B:** A plus `lod_tree`, `lod_show`, `lod_callers` and `lod_path`, with a SCIP index of the
    task's parent commit.
  - **B+ (exploratory):** B's tools and index. Its system prompt is B's plus this paragraph,
    word for word:

    > The `lod_*` tools answer questions about the code's structure from a call graph that
    > rust-analyzer resolved: `lod_callers` lists the functions that can reach the one you are
    > changing, `lod_path` shows how one function ends up calling another, `lod_show` gives a
    > function's callers, callees and effects, and `lod_tree` gives a module's public items.
    > They can save reading when you need to know where something is used or how a code path
    > is reached, for example to check what else a change affects. They are optional.

  - The tool descriptions stay as committed in `bench/tools.py` at the commit that adds this
    plan. In A and B, nothing tells the agent to prefer `lod`, and whether it uses `lod` is part
    of the result. B+ exists to tell "`lod` doesn't help when used" apart from "the agent doesn't
    use it".
  - The `just` system prompt in `bench/agent.py` names `just`. The cargo prompt is the same text
    with "Cargo, the Rust package manager" in its place, as `SYSTEM_QUESTION` already does.
  - Arm C (map preloaded) is dropped. Arm R (whole repo in context) is dropped too: cargo's `src/`,
    about 105k lines, is around the 1M-token limit, with no room left for the work.
- **Model and samples.**
  - Sonnet 5.5, effort `high`.
  - 3 samples per task for A and B, and 1 for B+. All three arms are interleaved.
  - Same turn and token budgets as the `just` pilot.
- **Budget gate.** Run the first 15 runs (5 tasks × A/B/B+, 1 sample each), compute the cost
  per run, and quote the total before running the rest. If the quote is over $150, drop B+
  first. Stop if A and B alone are still over $150.
- **Full-suite check.** It runs after the agent is done and costs machine time, not tokens.
  - A run that passes the local grade (every F2P test, every local P2P test) then runs the whole
    `testsuite` binary. A failing test from the full P2P set is retried once on its own, as in
    the `just` grading. If it still fails, it is a regression.
  - Runs that fail the local grade are unresolved already and skip the full suite.
  - If step 2 shows that full checks for all locally resolved runs would take more than 48 hours
    of machine time, the full check is limited to every run of a subset of tasks. The subset is
    drawn with a fixed seed before the first model run and is half of each stratum, rounded up.
    The results say so, and the primary measure uses the full check only where it ran.
- **Primary measures, per arm (A and B).**
  - Resolve rate: all F2P pass, no local P2P broken, and no regression in the full-suite check.
  - Cost per resolved task: the sum of cost over all runs, divided by the resolved runs.
- **Secondary measures.**
  - Resolve rate by the local grade alone, so the full check's effect is visible.
  - Regressions per arm: runs the full check failed, and the tests they broke.
  - Cost per run, turns and tokens by kind.
  - Source characters read.
  - Recall of gold files among read and edited files.
  - How many B and B+ runs call `lod`, which tools, and how often.
  - Everything above for B+, against A, as exploratory results.
- **Analysis.**
  - Paired by task.
  - The resolve-rate difference B − A, with a bootstrap 95% interval over tasks.
  - The ratio of cost per resolved task, with a bootstrap over tasks.
  - The same two measures within each stratum, single-module and multi-module. These are
    exploratory: about 12 tasks cannot show a small effect.
  - B+ − A and B+ − B, from B+'s single sample per task, without a decision rule.
  - Every run is reported. A run is rerun only if the harness failed: an API error, an
    infrastructure timeout, or a grading crash. Such reruns are listed.
- **Expected precision.** The pool has about 35 valid tasks and 3 samples per arm. Suppose
  resolve rates are near 50%. Then the 95% interval on B − A is about ±14 points wide, and only
  a difference of about 20 points or more is likely to exclude zero. The result is reported as
  an interval. "No evidence either way" is the most likely outcome unless the effect is large.
- **Reading the result.**
  - **`lod` helps real work:** B's resolve rate is not lower than A's by more than one task in
    ten, and its cost per resolved task is lower, with the interval excluding 1.
  - **No evidence either way:** the intervals include no difference.
  - **If B rarely calls `lod`:** the B − A result is about whether agents use `lod` unprompted.
    B+ against A then gives the first hint of whether `lod` helps when it is used, at 1 sample
    per task.
  - Whether B helps more on tasks where it actually called `lod`, and on multi-module tasks, is
    exploratory. It is reported as such.

### Steps, in order

1. **Machine.**
   - Clone this repo, then cargo into `repos/cargo`, and `cargo build --release` at the root.
   - Install `rust-src` and `rust-analyzer` with rustup.
   - Set up isolation. On Windows, follow [winagent/README.md](winagent/README.md) (account
     `lodagent`, no network, `C:\lodbench`). On Linux, use the sandbox in
     [sandbox/README.md](sandbox/README.md).
   - The no-VM rule is about the original PC, whose hypervisor crashed. It doesn't apply
     elsewhere.
   - The API key stays in the harness user's environment, never the agent's.
2. **Feasibility.** As the agent account, offline, at one candidate's parent commit:
   - Time a cold `cargo test --test testsuite --no-run` and a rebuild after a one-line change in
     `src/`, and note peak memory.
   - Time one filtered test run (`cargo test --test testsuite <module>::`).
   - Time one full `cargo test --test testsuite` run, and project the full-suite check: two runs
     per task at validation, plus one per locally resolved run (assume half of all runs). This
     decides whether the 48-hour subset rule applies.
   - Write the numbers into the README. They set `BENCH_JOBS` and the grading timeout.
3. **Mining support for cargo.** `bench/mine.py` handles `just` only (the `tests/` layout, one
   test binary per file).
   - Add a cargo path: split patches as above, run the touched test modules through the
     `testsuite` binary, run the full suite twice in the gold state for the full P2P set, and
     write `task.json` (with its `stratum`), `tests.json` and `statement.md`.
   - Task ids are `fix-cargo-<PR>`.
   - Fill in missing issue texts with `python -m bench.cargo_prs issues`.
   - Harness: a cargo system prompt, arm B+ (B's tools, plus the paragraph above), and the
     full-suite check in `bench/grade.py`. Results record the local grade and the full check
     separately.
4. **Dependencies and indexes.**
   - `python -m bench prefetch` for the cargo parents, with the network as the harness user.
   - One SCIP index per distinct parent with `python -m bench scip --repo cargo --commit <parent>
     --out scip-cargo-<short>`, as the agent account, offline.
   - Then rerun `winagent/setup-dirs.ps1` (Windows).
5. **Validate** every candidate, and record the drops.
6. **Dry runs.** `scripted-oracle` must resolve every valid task, including the full-suite
   check, and `scripted-noop` none.
7. **Freeze.** Commit the tasks, the validation log, the harness and, if the subset rule
   applies, the drawn subset before the first model run. Changes after that are bug fixes only,
   listed in the results.
8. **Budget gate:** 15 runs, then the quote.
9. **Main run, then write-up.** Results go in the README, with the runs in `runs/fix-cargo-sonnet55/`.

## Threats to validity

- **Underspecified tasks** reward guessing over engineering. This is
  mitigated by human-reviewed statements that give exact expected behavior.
- **Tool-description quality.** A badly described tool can lose regardless of
  the idea behind it. Descriptions are fixed after the pilot, and the pilot's
  transcripts are published.
- **One repo in P2.** Results on `just` don't generalize by themselves; that
  is what P3 is for.
- **Model-specific behavior.** A different model may use the tools
  differently. Optionally run a cheap second model on a subset.
- **Contamination.** Only tasks from after the model's cutoff are used.
  External benchmark subsets are flagged.
- **Rate limits and nondeterminism.** API-side variation is handled by
  interleaving runs and taking 5 samples per task and arm.
