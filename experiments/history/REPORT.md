# History experiment: how often does the coarse view go stale?

**Question.** An agent keeps a coarse view of a codebase in its context: one
entry per module with its interface, effects and error types. Commits keep
landing. How much of that view does each commit invalidate, compared with
holding raw files? And how far do changes spread up the tree?

**Answer, in one line.** On ten years of `casey/just` (2,005 commits, 1,135 of
which touched `src/`):

- **Half the commits that touched source changed no summary at all.**
- **The median commit invalidated 0% of the coarse view.** The mean is 4.1%.
- With raw files, the median commit invalidated 13% of the held text, and the
  mean is 26%.
- Changes stopped at the function in 69% of commits.
- They reached summaries in files the commit didn't touch in only 2.3% of
  commits.

Nothing here costs any LLM tokens. Every number comes from `lod replay`, which
re-derives the tree deterministically at each commit.

## Method

- **Commits.** `lod replay --repo repos/just` walks `git log --first-parent
  --reverse` in a detached worktree. For each commit whose diff touches a `.rs`
  file under `src/`, it:
  1. checks the commit out,
  2. parses and analyzes the crate (about 0.3–0.7 s for the current size),
  3. compares every node's facts with the previous analyzed commit.
- **Summary.** A node's summary is its interface, effects and error types. The
  body hash is not part of it, so a body-only edit cuts off at the function.
  "Module summary changed" means a module's interface, effects or errors
  changed.
  - *Interface* means the module's pub types, its pub non-trait functions and
    methods (as one-line signatures), and its child modules.
  - `pub(crate)` counts as pub. `just` uses `pub(crate)` almost everywhere, so
    the module interfaces here list nearly every function.
- **Coarse view.** All module entries, as `lod tree` would show them. At HEAD
  it is 38 KB (about 9.6k tokens), against 689 KB (about 172k tokens) of source.
- **What a commit invalidates:**
  - *Coarse view:* the entries of modules whose summary changed, which have to
    be re-read.
  - *Raw files:* the files the commit changed, re-read in full. A second
    estimate drops inline `#[cfg(test)]` code, which `just` has a lot of.
  - *Git diff:* the alternative of reading `git diff` (3 lines of context) to
    patch the files already held.
- **Tokens** are estimated as characters ÷ 4.
- **Reproduce:**
  ```
  lod replay --repo repos/just --out experiments/history/just-full.csv
  python experiments/history/analyze.py experiments/history/just-full.csv
  ```
  The run took about 15 minutes. `just-full-summary.txt` holds the tool's own
  summary.

## Results

### Per commit that touched `src/` (n = 1,135)

| Outcome | Share |
|---|---|
| No summary changed anywhere (bodies, comments, formatting only) | 50.0% |
| Some function summary changed, no module summary changed | 17.1% |
| At least one module summary changed, or a module was added or removed | 33.0% |
| The crate root's summary changed | 12.5% |
| A summary changed in a file the commit did not touch | 2.3% |

Among commits that changed a module summary, the change involved:
- the interface in 92.5%
- effects in 21.4%
- error types in 6.7%

How many levels a change travelled up:

| Levels up | Commits | Share |
|---|---|---|
| 0 (stopped at the function) | 783 | 69% |
| 1 | 233 | 21% |
| 2 | 118 | 10% |
| 3 | 1 | <0.1% |

### Context held vs. invalidated per commit (tokens)

| | median | mean |
|---|---|---|
| Held: coarse view | 4,839 | 4,904 |
| Held: raw `src/` | 102,490 | 98,466 |
| Held: raw `src/` without inline tests (est.) | 68,997 | 70,091 |
| Invalidated: coarse view | **0** | **136** |
| Invalidated: changed files, re-read | 10,469 | 14,711 |
| Invalidated: changed files without tests | 6,650 | 10,318 |
| Update by reading the git diff instead | 614 | 1,700 |
| Invalidated share: coarse view | **0.0%** | **4.1%** |
| Invalidated share: raw files | 13.3% | 26.0% |

### Cumulative cost of keeping the held context current (all 1,135 commits)

| Strategy | Tokens | vs. incremental coarse |
|---|---|---|
| Coarse view: re-read only the invalidated module entries | **154,802** | 1× |
| Raw files: read each commit's git diff | 1,929,860 | 12× |
| Coarse view: re-read the whole view every commit | 5,566,206 | 36× |
| Raw files: re-read changed files, without tests | 11,710,824 | 76× |
| Raw files: re-read changed files, whole | 16,696,505 | 108× |

### By era (quartiles of the source-touching commits)

| Era | Median fns / modules | No summary change | Module summary changed | Root changed | Coarse invalidated (median / mean) | Changed files, non-test (median / mean) |
|---|---|---|---|---|---|---|
| 2016-09 – 2020-01 | 76 / 2 | 55.1% | 25.1% | 17.0% | 0.0% / 8.9% | 43.7% / 63.6% |
| 2020-01 – 2024-05 | 373 / 85 | 51.2% | 30.0% | 7.1% | 0.0% / 1.9% | 10.2% / 14.4% |
| 2024-05 – 2026-04 | 515 / 102 | 42.8% | 41.3% | 13.1% | 0.0% / 3.2% | 8.9% / 12.1% |
| 2026-04 – 2026-12 | 718 / 136 | 50.7% | 35.3% | 12.9% | 0.0% / 2.2% | 7.5% / 10.7% |

In its first era `just` was a few large files, so almost any commit rewrote a
big share of the source. Once it split into about 100 small modules, both
measures settled. The coarse view's invalidated share stayed far below the raw
files' at every size.

### By commit size

| Files changed in `src/` | Commits | No summary change | Module summary changed | Root changed | Coarse invalidated (median) |
|---|---|---|---|---|---|
| 1 | 452 | 80.3% | 3.5% | 0.9% | 0.0% |
| 2–5 | 442 | 39.8% | 37.6% | 8.1% | 0.0% |
| 6–20 | 218 | 10.6% | 80.3% | 40.8% | 8.0% |
| >20 | 23 | 21.7% | 73.9% | 56.5% | 17.9% |

Single-file commits almost never move the coarse view. Wide commits usually do,
but even a 20+ file commit invalidates under a fifth of it at the median.

### Are effect summaries informative? (HEAD)

| Effects | Modules (149) | Functions (783) |
|---|---|---|
| none (pure) | 90 (60%) | 529 (68%) |
| 1 | 30 | 140 |
| 8 or more | 16 | 63 |

`panic` is the most common effect, on 54 modules. After it come `fs.read`,
`process` and `stderr`, on 24 modules each.

The effect sets have not saturated. A handful of orchestration modules (run,
config, executor, …) carry nearly everything, and most of the tree is
distinguishable. So the effects part of a summary still carries information.

## What this does and does not show

**It shows** that a deterministic coarse view is a stable thing to keep in
context:
- It is about 18× smaller than the source.
- Half of real commits leave it untouched.
- Changes rarely spread beyond the files that were edited.
- Over the whole history, keeping it current cost about 12× fewer tokens than
  even the cheapest raw-file strategy, which is reading diffs.
- Computing it cost no model tokens, and replaying the whole history took about
  15 minutes on a laptop.

**It does not show** that an agent works better with it. The caveats:

1. **The views hold different information.** Raw files contain the bodies, and
   the coarse view does not. An agent that needs a body still has to read it.
   The comparison measures what it costs to *keep a map current*, not what it
   costs to do a task. That second question needs the agent benchmark.
2. **The git diff is a strong baseline.** If the agent already holds the files,
   patching them from diffs costs a median of 614 tokens per commit. That is
   cheap. The coarse view's advantage over diffs, 12× in aggregate, comes
   mostly from big commits.
3. **Interface here means all crate-visible items.** `pub(crate)` counts as
   pub, and `just` uses it almost everywhere, so module entries list nearly
   every function's signature. A stricter "truly public API" view would change
   less often but say less. The 92.5% interface share reflects this choice.
4. **The analysis is approximate:**
   - Methods resolve by name. Calls to common std method names are ignored, and
     other names link to every crate method with that name.
   - Effects come from a path-prefix table, plus macros and `unwrap`/`expect`
     for panic.
   - Both over- and under-approximation are possible. Effect changes (21% of
     module-summary commits) partly reflect this.
5. **The token figures are estimates:** characters ÷ 4, not a real tokenizer.
   The non-test file sizes are an estimate from counting `cfg(test)` lines.
6. **This is one repository.** `just` is a mid-size single crate with a flat
   module layout: 149 modules, mostly one level below the root. Deeper trees
   and workspaces would test the cutoff more, and the propagation heights here
   (at most 3) are bounded by the shallow layout.

## Takeaways for the design

- Caching context entries by node and summary hash is justified. In the median
  commit nothing in the coarse view needs to be re-sent, so a prompt prefix
  built from it would stay cache-valid most of the time.
- Order and group tasks by the modules they touch. Wide commits are the ones
  that churn the coarse view: 6+ files → 80% change a module summary.
- `just`'s flat layout of about 100 sibling modules under the root makes the
  root entry a big, flat list. This is the case for virtual grouping nodes
  (clustering modules by call graph) so that the root stays small and changes
  less. The root changed in 12.5% of commits, mostly because modules were
  added.
- The next real test is the agent benchmark: the same tasks with plain file
  tools vs. `lod` tools, measuring tokens and pass@k.

## Files

- `just-full.csv`: one row per commit (28 columns; see the header).
- `just-full-summary.txt`: the replay's own summary.
- `just-last40.csv`: a 40-commit smoke test.
- `analyze.py`: produces the tables above (stdlib only).
