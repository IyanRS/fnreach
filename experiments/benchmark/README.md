# Agent benchmark: phase 0 (build)

> **Name.** The tool is `fnreach` now. It was `lod` until 2026-12-09 and `fxmap` until
> 2026-12-11. This harness, its tool names (`fxmap_show`), the task files (`fxmap.toml`, which
> fnreach still reads) and the recorded runs keep the name they were written under. Runs before
> 2026-12-09 show `lod_show` and `lod.toml`; see the amendment "The rename to fxmap" in
> [DESIGN.md](DESIGN.md).

> **Runs natively on Windows (2026-12-08).** The WSL2 sandbox (`sandbox/`) crashed the
> development PC twice under load (bug check `HYPERVISOR_ERROR`): do not run it, or any VM, on
> that machine. Instead the model's builds and tests run as a separate standard Windows account
> with no network access; see [winagent/README.md](winagent/README.md). The Linux validation
> results were lost in the crashes; `tasks/` holds the Windows validation only. First results:
> `runs/pilot-sonnet55` (Sonnet 5.5, arms A/B/C, $3.38). Effect questions (`tasks/q-*`,
> `kind: "question"`: true/false per function, graded against `answers` in `task.json`, no
> build): `runs/effects-sonnet55` (arms A/B, A 6/6 perfect, B 5/6, $1.04) and
> `runs/effects-haiku55` (A 9/10, B 10/10, $1.10). Neither shows a gain from `fxmap`.
> On a large crate it does: `tasks/q-cargo-*` ask the same kind of questions about cargo
> (105k lines; `repo`, `scip` and `fxmap.toml` in `task.json`/the task folder; index made with
> `python -m bench scip --repo cargo --commit ... --out scip-cargo`). `runs/cargo-sonnet55`
> (Sonnet 5.5, 3 samples): both arms 6/6 perfect, but A averaged 29 turns, 800k input tokens
> and $0.27 a run, B 4 turns, 51k tokens and $0.064 (4.2x cheaper). B answered from 12
> `fxmap_show` calls and rarely checked the source, so its accuracy is fxmap's: fxmap with the index
> gets all 24 items right, after a fix (trait default methods were missing from the graph)
> found while checking the answers.
> `tasks/qb-cargo-*` is a blind set: 23 items written by an agent that read only the source
> (no fxmap), every answer re-derived independently by a second agent (full agreement), fxmap run
> only after the key was final. fxmap gets 16/23 (fs.write 2/8: read-only opens counted as writes,
> writes through cargo-util and a `Drop` impl missed). `runs/blind-sonnet55` (3 samples): A 9/9
> perfect, $0.153 and 14 turns a run; B 8/9, $0.071 and 6 turns. B checked the source where fxmap
> looked doubtful and overrode fxmap in 20 of the 21 cases where fxmap was wrong; once it copied a
> false positive (`GitSource::download`) without reading the code.
> `tasks/loc-cargo-*` are 11 file-localization tasks from merged cargo PRs (`kind: "localize"`:
> the statement is the issue text, the agent names up to 5 files, resolved when every gold
> source file is named; each task has its own SCIP index of the PR's parent commit).
> `runs/loc-sonnet55` (3 samples): A 26/33, $0.035 and 4.8 turns a run; B 26/33, $0.043 and
> 5.1 turns. B never called fxmap: the issues name error messages, flags and config keys, and
> grep finds those in one or two calls. The misses are the same in both arms: 17238 and 17556
> every time (a second gold file the issue text does not point at), 17503 once each.
> Localization from issue text does not need fxmap.
> fxmap was then fixed for the causes of its blind-set errors: it reads the workspace's helper
> crates (path dependencies) with the same index, `OpenOptions` counts as a write only with a
> write mode, effects reached only through dynamic dispatch or a `Drop` impl are marked `?`
> (possible), and literal `bool` arguments prune effects the callee has only under that flag.
> On the questions above it now gets 46/47 (the blind set was seen while fixing, so this is
> not a fair test). `tasks/qb2-cargo-*` is a second blind set made the same way after the
> fixes (24 items, 24/24 agreement between writer and verifier): old fxmap 22/24, new fxmap 23/24
> (it misses a call through a closure stored in a field). `runs/blind2-sonnet55` (3 samples,
> new fxmap; the old binary is kept as `C:\lodbench\bin\lod-2a27896.exe`): A 9/9 perfect,
> $0.081 and 7.6 turns a run; B 9/9, $0.051 and 4.1 turns, 1.6x cheaper and 3.6x less source
> read. B answered the item fxmap misses correctly in all 3 runs (it recognized the boxed
> closure as the unit of work that runs rustc).
> Arms B and C now also have `fxmap_callers` (who calls a function, upward with call sites, then
> every transitive caller by module) and `fxmap_path` (a shortest call chain between two
> functions or modules). The runs above predate them; the binary they used is kept as
> `C:\lodbench\bin\lod-06a4893.exe` (same `tree` and `show` output, apart from `show`
> accepting a unique tail of a path).
>
> **Small models, 2026-12-09.** `runs/qmix-qwen35-9b-c64k` (Qwen 3.5 9B in LM Studio, 64k
> context; an uncensored community fine-tune, see below) and `runs/qmix-haiku55` (Haiku 5.5): 3 cargo question tasks (`q-cargo-process`,
> `qb-cargo-net`, `qb2-cargo-fswrite`), 2 samples, arms A, L (fxmap inside read and grep), T (L
> plus a paragraph on when to trust fxmap) and T2 (T with other words for uncertain answers).
> 9B, mean share of items right: A 0.33 (45 turns a run), L 0.60 (25), T 0.96 (4), T2 0.96 (25).
> Haiku, runs with every item right: A 5/6 ($0.71 in all, 22 turns a run), L 6/6 ($0.24, 10),
> T 6/6 ($0.05, 7), T2 6/6 ($0.06, 7). Exploratory: few tasks, and `qb-cargo-*` was seen while
> fixing fxmap.
>
> **Next: real work.** The question sets measure `fxmap` where it is strongest. The next
> comparison fixes real cargo issues, graded by cargo's own tests, on tasks picked by a fixed rule
> (`bench/cargo_prs.py`, pool in `mining/cargo-prs.json`). It was amended before any task was
> built:
> - Locally resolved runs are checked against the whole testsuite, to catch regressions.
> - An exploratory arm B+ tells the agent what the `fxmap` tools are for, because B never called
>   `fxmap` on real work so far.
> - `fxmap show` is compact by default (one line per effect, at most 8 callers and callees).
> - An exploratory arm H has no `fxmap` tools: each read of a `.rs` file ends with `fxmap`'s facts
>   about the functions in the lines read.
> - The 12 candidates whose fix spans several modules form their own stratum.
>
> **Validated (2026-12-13).** All 40 `fix-cargo-*` candidates were validated on Windows: 38 are
> valid (each with its fail-to-pass and pass-to-pass tests in `tests.json`, flaky tests left
> out) and 2 are invalid (`fix-cargo-17503`, `fix-cargo-17562`: no test fails before the fix).
> The agent runs on them have not been done yet.
>
> The plan, with what is fixed in advance and the steps to run it on another machine, is in
> [DESIGN.md, "Real work on cargo"](DESIGN.md#real-work-on-cargo-plan-fixed-2026-12-08-before-any-task-is-built).

[DESIGN.md](DESIGN.md) has the method and its reasons. This page covers how to run the
phase 0 pieces.

## Layout

| Path | What |
|---|---|
| `bench/mine.py` | Mines candidate tasks from `repos/just` and validates them (finds F2P/P2P tests) |
| `bench/tools.py` | The agent's tools for each arm (A, B, C, R) and their sandboxed implementations |
| `bench/models.py` | The Messages API backend; scripted backends (`oracle`, `noop`); prices |
| `bench/agent.py` | One run: workspace, append-only loop, budgets, transcript, grading |
| `bench/grade.py` | Discards changes under `tests/`, applies the acceptance tests, checks F2P and P2P |
| `tasks/<id>/` | `task.json`, `gold.patch`, `test.patch`, `statement.md`, and after validation `tests.json` |
| `runs/<name>/` | `results.jsonl`, plus per-run `transcripts/*.jsonl` and `patches/*.patch` |
| `work/` | Scratch space: workspaces and per-worker cargo target dirs (gitignored) |

## Setup

The subject repository is not part of this repo (`repos/` is gitignored). Clone it once from the
project root, and build `fxmap`:

```
git clone https://github.com/casey/just repos/just
cargo build --release
```

`mine` reads just's history up to the commit it finds, and every task pins its own parent commit,
so a newer clone gives the same tasks plus any new ones.

## Commands

Run these from `experiments/benchmark`:

```
python -m bench mine --since 2026-06-01        # writes tasks/ (no model, no build)
python -m bench prefetch                       # downloads the dependencies of every task (network)
python -m bench validate --limit 20            # newest unvalidated first, about 4 min per task
python -m bench tasks                          # status and stratum of every task
python -m bench run --out dry-oracle --model scripted-oracle --limit 3
python -m bench run --out dry-noop   --model scripted-noop   --limit 3
python -m bench summary --out dry-oracle
```

Real-model runs (`--model claude-opus-5-5`, `claude-sonnet-5-5` or `claude-haiku-5-5`) refuse to
start unless `BENCH_SANDBOXED=1` is set. The agent's `cargo` calls compile and run code it wrote
(build scripts, and tests that execute justfiles), so they run in the WSL2 sandbox described in
[sandbox/README.md](sandbox/README.md). There, the harness runs as `bench`, and every cargo and
`fxmap` process runs as `agent`, which has no network, no sudo and no access to the API key
(`BENCH_RUN_AS`). Credentials come from `ant auth login` or `ANTHROPIC_API_KEY`, as `bench`.
API models need Anthropic's Python SDK in the harness's Python (`python -m pip install anthropic`);
local models and the scripted dry runs don't.

### Local models

`--model local:<id>` runs a model served on an OpenAI-compatible chat API: LM Studio,
llama.cpp's `llama-server` or Ollama. `<id>` is the name the server gives the loaded model. The
server is at `BENCH_LOCAL_URL`, which defaults to LM Studio's `http://127.0.0.1:1234/v1`. Local
models use the same tools as API models, so the same sandbox rule applies. For example, with LM
Studio:

```
lms server start
lms get qwen/qwen3.5-9b@q4_k_m --gguf -y
# the language model alone, without the vision projector next to it (see "Which 9B" below)
mkdir <models>/qwen-text/Qwen3.5-9B-GGUF-text
mklink /H <models>\qwen-text\Qwen3.5-9B-GGUF-text\Qwen3.5-9B-Q4_K_M.gguf <models>\lmstudio-community\Qwen3.5-9B-GGUF\Qwen3.5-9B-Q4_K_M.gguf
lms load qwen3.5-9b-text --context-length 65536 --identifier qwen3.5-9b -y
python -m bench run --out q-local --model local:qwen3.5-9b --arms A,B --ids q-cargo-net --samples 3
```

- **Which 9B.** Until 2026-12-10 the model loaded as `qwen3.5-9b` was a community fine-tune,
  `Qwen3.5-9B-Uncensored-HauhauCS-Aggressive` (Q4_K_M): every `runs/*-qwen35-9b-*` folder up to
  `loc-qwen35-9b-c64k`. From then on it is Qwen's official weights (`Qwen/Qwen3.5-9B`,
  Apache-2.0) as LM Studio's catalog quantizes them: `lmstudio-community/Qwen3.5-9B-GGUF`,
  `Qwen3.5-9B-Q4_K_M.gguf`, SHA-256 `cd76ec205963b3b33350093e6904d9de16c4e666fd104e1f632d25c7f15f2a13`
  (checked against Hugging Face). Qwen publishes no GGUF of its own. Runs are in folders named
  `*-qwen35-9b-official-*`.
- **Text only.** The download also has the vision projector (`mmproj-Qwen3.5-9B-BF16.gguf`,
  0.9 GB), which LM Studio loads with any model file in the same folder. It is used only for
  images, so text output is the same without it, and leaving it out takes LM Studio's estimate
  at a 64k context from 10.0 to 8.8 GiB on the 8 GB GPU. A hard link to the language model in a
  folder of its own loads it alone, and the server lists it as `llm` with `tool_use` only. One
  run made with the projector loaded is kept apart in
  `runs/loc-qwen35-9b-official-c64k/with-vision/`.
- **Tokens and cost.** Tokens are counted from the server's `usage`, and the cost is 0.
  `context_tokens` in each result is the loaded context length, when the server reports it
  (LM Studio does).
- **Context limit.** History is never compacted. When a request no longer fits the model's
  context, the run ends with the outcome `context_limit` and counts as unresolved. This outcome
  is the measure of whether `fxmap` lets a small-context model finish what plain reading can't.
- **Output limits.** Below 200k tokens of context, tool results are capped in proportion to it,
  in every arm: a result at 5% of the context (4 characters a token), a read at that many
  characters / 40 lines, grep at / 100 matches, and the tool results of one turn at three
  results. At 32k tokens: 6,553 characters, 163 lines, 65 matches, 19,659 characters a turn. The
  system prompt states these limits and the context size.
- **Truncation.** LM Studio can silently drop the start of a conversation that no longer fits.
  A prompt that shrinks by more than 2% (at least 256 tokens) from the previous turn ends the
  run as `context_limit` too.
- **Reasoning.** It is logged as a thinking block but not sent back in later turns.

A run resumes where it stopped: runs already in `results.jsonl` are skipped. The plan is shuffled
with `--seed`, so the arms are interleaved.

## Notes on phase 0 on this machine

- **Platform.** The pilot's tasks are validated in the Linux sandbox, where a task keeps about
  1,894 P2P tests and the gold state has no failing test (the `signals::` and `parallel::` tests
  are `#[ignore]` upstream). On Windows a few tests fail for environment reasons (PowerShell,
  symlinks), which left about 1,867 P2P tests. Phase 0's first validations ran there.
- **Environment.** `cargo_env` builds the test environment from a whitelist with a fixed `PATH`
  (cargo, Git's `usr\bin` for `sh`, System32, Windows PowerShell). just's tests look up
  interpreters on `PATH`, so an inherited environment made validation (started detached) and
  grading (started from Git Bash) disagree on 4 tests. With the whitelist, a no-op run graded
  from Git Bash shows 0 P2P failures against tests validated in a detached process.
- **Offline dependencies.** Builds run offline, and older tasks pin dependency versions that
  were not in the cache. That made 18 tasks fail to build in 3 s and get marked invalid.
  `prefetch` now fetches the dependencies of all 15 distinct `Cargo.lock` files. Validation also
  builds the untouched parent first. If that fails, the task's status is `error` (environment)
  instead of `invalid`, and the next `validate` retries it.
- **After a system crash.** Delete `work/` before the next run. The crash on 2026-12-07 left
  damaged objects in the cargo target dirs, and `just` then failed to link (`LNK1120`) until the
  cache was rebuilt. Every run now builds the untouched parent first. If that fails, the run
  stops with an error and records nothing, instead of being scored as unresolved with every
  test failing.
- **Grading retry.** Tests that fail in the full run are run once more on their own (exact
  names, at most 200), because some of just's tests are timing-sensitive under load.
- **Cost of the suite.** About 1,900 tests. Validating one task (one filtered run before the fix,
  two full runs after it) takes about 72 s in the sandbox and about 4 min natively on Windows.
- **`grep`.** It uses Python's `re` module, not ripgrep, so no external binary is needed.

## Phase 0 checks

| Check | Result |
|---|---|
| Mining | 214 candidates since 2026-06-01 (82 in stratum 1, 71 in 2-4, 61 in 5+) |
| Validation (Windows) | 14 of the newest 30 are done: 13 valid (1 to 46 F2P tests, about 1,790–1,870 P2P), 1 invalid (no F2P test). The other 16 wait for the Linux sandbox, where every task is re-validated anyway |
| Oracle (gold patch through the tools), 3 tasks incl. one 5+ (9 files) × 4 arms | 12/12 resolved, 0 P2P failures |
| No-op, 2 tasks | 0/2 resolved, F2P fails, 0 P2P failures |
| Fake input tokens per run (median, oracle) | A 158k, B 186k, C 290k, R 1.25M |

The fake token counts only show that the preloads and caching are counted. They do not predict
what a real model will do.
