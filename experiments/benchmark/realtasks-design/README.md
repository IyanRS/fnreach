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
