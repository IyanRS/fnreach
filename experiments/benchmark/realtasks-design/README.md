# Design tasks with `fnreach overview` (2026-12-13)

Three design-level questions, written before either arm was run, to test the `overview`
command: the questions where an agent has to learn how a crate is built before it can answer.

| Task | Crate | Question (at most 400 words, `file:line` for each claim) |
|---|---|---|
| D1 | cargo | Plan a new built-in subcommand `cargo deps-count`: files to create and change, how a subcommand is declared, registered and dispatched, what to reuse to load and resolve the workspace and print, the closest existing command to copy. |
| D2 | cargo | The architecture of `cargo build`: the stages from the command to the rustc processes, the module and main function of each, the types carried between stages, where fresh vs rebuild is decided. |
| D3 | just | Plan a setting `set log-file := "path"` that logs every recipe run: every file to change, how a setting flows from the parser to the code that runs recipes, where to write so dependencies are covered. |

Arms: **P** has the plain tools (grep, read, shell). **F** has the same tools plus the fnreach
note from `docs/agents.md`, with an `overview` line added ("Run it first in a crate you do not
know"), and the binary built from the commit that added `overview`. Each arm ran twice per task,
as Sonnet subagents in parallel, read-only. Cost = context tokens summed over the agent's turns.

Three Opus judges, one per task, saw the four answers under shuffled letters (`answers/key.json`
maps them back) and checked citations and claims against the source.

| Task | P cost (k tokens) | F cost | P scores | F scores |
|---|---|---|---|---|
| D1 | 367, 318 | 277, 331 | 6, 6 | 8, 8 |
| D2 | 378, 308 | 376, 435 | 7, 8 | 7, 9 |
| D3 | 444, 211 | 285, 284 | 8, 6.5 | 6.5, 8.5 |
| mean | 338 | 331 | 6.9 | 7.8 |

Every F run called `overview` first. In D2 both F runs then used `callers`/`path`/`show` to
follow `build` down to the rustc spawn; the best D2 answer (9) is the only one that names the
process spawn in `cargo-util` and how fresh and dirty jobs are run differently. In D1 the two P
answers carried more wrong line numbers (the judge's main reason for the 6s); all four found the
same registration and dispatch points.

What this does and does not show: the cost is the same, with a mean quality gain of about one
point that comes almost all from D1. With two runs per arm and judge noise of one to three
points (see docs/benchmarks.md, section 3), this is a pattern on one task, not a measured gain.
All three tasks have a nearby example to copy (an existing command, an existing setting), which
lets grep find the way quickly; a crate without such a model, or a question about why parts
depend on each other, has not been tried.

## Round 2: questions with nothing to copy (2026-12-13)

Three questions whose answer is not next to an existing example:

| Task | Crate | Question |
|---|---|---|
| E1 | cargo | If `GlobalContext`'s config lookups moved to a separate read-only struct, what would that touch? Group its uses by purpose, name parts and functions, judge which groups could switch. |
| E2 | cargo | How do a rustc diagnostic, a build-script failure and a resolution error reach the user (types, functions, threads), and where to hook in to write them all, structured, to a file? |
| E3 | just | If recipe parameter defaults were evaluated lazily, which parts are involved: today's flow, what would change, what behaviour would differ? (Its premise is partly false: defaults are already evaluated per recipe at run time.) |

Same arms, same binary (with `overview`, without `type`), same method; answers in `answers2/`.

| Task | P cost (k tokens) | F cost | P scores | F scores |
|---|---|---|---|---|
| E1 | 286, 258 | 289, 228 | 8, 7 | 6, 8 |
| E2 | 628, 546 | 422, 359 | 8, 9 | 6, 7 |
| E3 | 263, 405 | 346, 313 | 7, 8 | 7, 6 |
| mean | 398 | 326 | 7.8 | 6.7 |

The two rounds point opposite ways on quality, so neither is a measured effect. What round 2
does show:

- F was cheaper where the question is a long path through threads and channels (E2: 390k mean
  against 587k), because `callers`/`path` gave the chain without reading each file; on the other
  two the cost was the same.
- F answers read less source and made more citation errors: wrong line numbers in both F answers
  to E2, a `RefCell` that is a `Mutex` in E1, a hook in E2 that misses the fresh-job and JSON
  paths. The P answers that scored 9 had read the functions they cited. fnreach gives the
  structure; it does not replace reading the lines an answer quotes.
- Nobody found what the judges found by reading bodies: E1's config reads warn through the
  shell and fill caches, E3's `--dry-run` skips backticks in defaults. These are inside one
  function's body, not in the call graph.

A next round should tell the F arm to read every function it cites before citing it, and try
the `type` command (added after these runs) on E1, which is a question about one type's uses.

## Round 3: `type` and "read what you cite" (2026-12-13)

A third arm, **G**: the F note plus a `type NAME` line and one more sentence, "fnreach gives
the structure and where each function is, not what its body does: before you cite a line or
say what a function does, read that function". Two Sonnet runs each on E1 and E2, the questions
where F had lost. One fresh Opus judge per task then scored all six answers (P, F, G, shuffled;
`answers3/key.json`). It gave the four old answers the same scores as the round-2 judges, give
or take the order within an arm.

| Task | P cost (k) | F cost | G cost | P scores | F scores | G scores |
|---|---|---|---|---|---|---|
| E1 | 286, 258 | 289, 228 | 226, 219 | 8, 7 | 8, 6 | 8, 7 |
| E2 | 628, 546 | 422, 359 | 564, 417 | 9, 8 | 6, 7 | 8, 6 |
| mean | 430 | 325 | 357 | 8.0 | 6.75 | 7.25 |

- On E1 both G runs called `type GlobalContext` and took their counts and groups from it (390
  functions taking it, 44 `&mut` all in `bin_cargo`, 38 struct fields). They were the cheapest
  runs of all three arms (about 220k) and scored like P. One of them is the judge's "most
  reliable" answer. Neither found that config reads warn through the shell. That fact lives in
  `ConfigReader`'s body, and only one P and one F answer found it.
- On E2 the sentence made G read more: it cost more than F and less than P. One G answer
  scored 8 and the other 6. The 6 still claimed rustc diagnostics end in `display_error`, so it
  had not read the function it described.
- Across the three rounds, the answers that score 9 are the ones that read the body of the
  function the answer depends on. fnreach shortens the way to that function. It does not tell
  the agent which body matters.
