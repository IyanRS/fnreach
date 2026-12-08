# Agent benchmark: does the `lod` tree help a coding agent?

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
  - A candidate is dropped only if it has no F2P test, if it is flaky (an F2P or P2P test that
    gives different results in two gold runs), or if it does not build offline.
  - The validation log records every drop and its reason.
- **Statement.** The linked issue's title and body as the user wrote them (from
  `mining/cargo-issues/`), followed by the acceptance tests as a diff, as in the `just` tasks.
  cargo's tests compare exact output, so without them both arms would mostly fail on wording.
  - Showing the tests also helps both arms find the code, which works against `lod`. That is the
    conservative direction.
  - No other hints, and no edits by hand.
  - If an issue links several, use the first one the PR names.
- **Arms.** Only the tools differ between the two arms:
  - **A:** `list_dir`, `read_file`, `grep`, `edit`, `write_file`, `cargo`.
  - **B:** A plus `lod_tree`, `lod_show`, `lod_callers` and `lod_path`, with a SCIP index of the
    task's parent commit.
  - The tool descriptions stay as committed in `bench/tools.py` at the commit that adds this
    plan. Nothing tells the agent to prefer `lod`; whether it uses `lod` is part of the result.
  - Arm C (map preloaded) is dropped. Arm R (whole repo in context) is dropped too: cargo's `src/`,
    about 105k lines, is around the 1M-token limit, with no room left for the work.
- **Model and samples.**
  - Sonnet 5.5, effort `high`.
  - 3 samples per task and arm, with A and B interleaved.
  - Same turn and token budgets as the `just` pilot.
- **Budget gate.** Run the first 10 runs (5 tasks × A/B, 1 sample each), compute the cost per
  run, and quote the total before running the rest. Stop if the quote is over $150.
- **Primary measures, per arm.**
  - Resolve rate (all F2P pass, no P2P broken).
  - Cost per resolved task: the sum of cost over all runs, divided by the resolved runs.
- **Secondary measures.**
  - Cost per run, turns and tokens by kind.
  - Source characters read.
  - Recall of gold files among read and edited files.
  - How many B runs call `lod`, and which tools.
- **Analysis.**
  - Paired by task.
  - The resolve-rate difference B − A, with a bootstrap 95% interval over tasks.
  - The ratio of cost per resolved task, with a bootstrap over tasks.
  - Every run is reported. A run is rerun only if the harness failed: an API error, an
    infrastructure timeout, or a grading crash. Such reruns are listed.
- **Reading the result.**
  - **`lod` helps real work:** B's resolve rate is not lower than A's by more than one task in
    ten, and its cost per resolved task is lower, with the interval excluding 1.
  - **No evidence either way:** the intervals include no difference.
  - Whether B helps more on tasks where it actually called `lod` is exploratory. It is reported
    as such.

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
   - Write the numbers into the README. They set `BENCH_JOBS` and the grading timeout.
3. **Mining support for cargo.** `bench/mine.py` handles `just` only (the `tests/` layout, one
   test binary per file).
   - Add a cargo path: split patches as above, run the touched test modules through the
     `testsuite` binary, and write `task.json`, `tests.json` and `statement.md`.
   - Task ids are `fix-cargo-<PR>`.
   - Fill in missing issue texts with `python -m bench.cargo_prs issues`.
4. **Dependencies and indexes.**
   - `python -m bench prefetch` for the cargo parents, with the network as the harness user.
   - One SCIP index per distinct parent with `python -m bench scip --repo cargo --commit <parent>
     --out scip-cargo-<short>`, as the agent account, offline.
   - Then rerun `winagent/setup-dirs.ps1` (Windows).
5. **Validate** every candidate, and record the drops.
6. **Dry runs.** `scripted-oracle` must resolve every valid task, and `scripted-noop` none.
7. **Freeze.** Commit the tasks, the validation log and the harness before the first model run.
   Changes after that are bug fixes only, listed in the results.
8. **Budget gate:** 10 runs, then the quote.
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
