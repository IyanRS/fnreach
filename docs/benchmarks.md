# Does fxmap help? What was measured, and how far to trust it

Short version:

- On questions about effects and call chains in a large crate, an agent with fxmap needs far
  fewer steps. These questions were written by fxmap's author, so read those numbers as the
  best case.
- On six everyday tasks in a mid-sized crate, with fxmap merely available, agents ignored it in
  four and it saved nothing in the other two. Answer quality was the same.
- With a short note telling the agent which questions fxmap is for, the three tasks it applies
  to cost 15% to 42% less. Those are the tasks the note and several fixes were derived from, so
  this is not an independent result.
- For finding the files to change from an issue's text, fxmap does not help.

Every number below is a small sample. Nothing here has been reproduced by anyone else.

## 1. Effect questions on cargo (the favourable case)

Questions like "can this function, through anything it calls, use the network?" on cargo
(105k lines), graded against an answer key written without fxmap. Method and runs:
[experiments/benchmark](../experiments/benchmark/README.md).

| Model | Without fxmap | With fxmap |
|---|---|---|
| Qwen 3.5 9B (local, 64k context)¹ | 0.33 of items right, 45 turns a run | 0.96 right, 4 turns |
| Claude Haiku 5.5 | 5 of 6 runs all right, $0.71 in total | 6 of 6, $0.05 |
| Claude Sonnet 5.5 | 6/6, 29 turns, $0.27 a run | 6/6, 4 turns, $0.064 a run |

¹ A community fine-tune (`Qwen3.5-9B-Uncensored-HauhauCS-Aggressive`, Q4_K_M), not Qwen's own
release.

One open question on cargo ("what can `output_metadata` write, and where?"), Sonnet, three runs
an arm, cost as context tokens summed over the agent's turns:

| | turns | tokens |
|---|---|---|
| grep and read | 9, 8, 8 | 517k, 446k, 457k (mean 473k) |
| fxmap | 5, 5, 4 | 292k, 291k, 233k (mean 272k) |

Why these are biased:

- The questions ask for exactly what fxmap computes.
- The prompt told the agent to use fxmap.
- fxmap's output was improved against the `output_metadata` question over several rounds. The
  272k figure is from a build tuned on that same question.
- Three tasks, two or three runs each.

## 2. Everyday tasks on just (the honest case)

[just](https://github.com/casey/just) at `c8976f36` (29k lines), a crate fxmap had never been run
on. Six tasks written before looking at fxmap's output for any of them. Sonnet 5.5, two runs per
arm. The prompt listed fxmap's commands and ended "It is optional: use it if it helps". Agents
could not edit, build or run. Cost is context tokens summed over the agent's turns.

| Task | grep and read | fxmap available | fxmap calls |
|---|---|---|---|
| T1 Audit: which of seven invocations can start a process or write files | 466k, 545k | 353k, 620k | 3, 4 |
| T2 Refactor: every call site of `Recipe::run` and every chain from `main` | 256k, 255k | 308k, 261k | 2, 2 |
| T3 Bug report: temp files left behind | 279k, 216k | 277k, 278k | 0, 0 |
| T4 Explain the `[confirm]` flow from `main`, and what declining does | 329k, 397k | 371k, 332k | 0, 0 |
| T5 Review one commit | 261k, 205k | 265k, 265k | 0, 0 |
| T6 Operator precedence in the parser | 146k, 148k | 147k, 147k | 0, 0 |

- No saving on any task. In four of six the agent never called fxmap.
- T1 with fxmap took 180 to 204 s of wall time against about 50 s, because each fxmap call
  took 8 s or more at the time (see "What this changed").
- Quality, T1 and T2 only (the tasks where fxmap was used): a second model (Opus 5.5) was
  given the question and the four answers under letters, checked each claim against the
  source, and scored 0 to 10. T1: grep 8 and 7, fxmap 8 and 8. T2: grep 8 and 8, fxmap 9 and 6.
  The 6 came from misreading a cut-off callers tree. Two answers named fxmap in their text, so
  the judge was not fully blind.

### What this changed in fxmap

- `main` was not a known function, because binaries were not read. They are now.
- `callers` stopped after two levels. It now prints the whole tree when that is short.
- A warm run took 8 to 12 s. Dependency summaries repeated the same call chains thousands of
  times (5 GB of cache on the test machine). Each is now stored once: 10 MB, and 2.6 s a run.
- Two kinds of false places (an enum variant read as an environment read; a crate's own
  extension method on `std::process::Command` read as starting a process).
- `show` repeated one condition on up to eight lines. Calls under one condition are now
  grouped, which made a typical answer 18% shorter with nothing left out.

### The same tasks again, with a note for agents

After those fixes, T1, T2 and T4 were run again with the note from
[agents.md](agents.md) in place of "it is optional". Same model, two runs each.

| Task | grep and read (mean) | fxmap with the note | change |
|---|---|---|---|
| T1 Audit | 505k | 507k, 351k (mean 429k) | -15% |
| T2 Refactor | 256k | 148k, 147k (mean 148k) | -42% |
| T4 Explain a flow | 363k | 258k, 325k (mean 291k) | -20% |

Every run called fxmap, one to three times. These answers were not judged. Read against the
judges' findings for the first round, they reach the same conclusions, and one T2 answer
attached two line numbers to the wrong step of a chain.

This is not independent evidence: the fixes and the note came from these very tasks. It shows
that the cost of the first round was mostly agents not reaching for the tool, and a slow tool.
A fair test of the note needs tasks and a crate it has not seen.

## 3. Finding where to change (no gain)

Eleven cargo issues: name the files a fix has to touch, from the issue's text. fxmap did not
help. Grep finds an error message or a flag name in one or two calls, and fxmap has nothing to
add to that.

## What has not been measured

- Tasks that end in a code change graded by the project's tests. Forty cargo fixes are being prepared
  for this in [experiments/benchmark](../experiments/benchmark/DESIGN.md) and have not been run.
- Any crate other than cargo and just, any model family other than Claude and one small Qwen.
- Whether fxmap's "no" answers are right. They are proofs under assumptions fxmap prints; the
  assumptions have been checked by hand on a few functions only.
- An arm with the call graph but without effects, to tell which of the two does the work.

## How to run a fair comparison yourself

1. Pick the crate and write the tasks before running fxmap on them.
2. Give both arms the same prompt. In the fxmap arm add the note from [agents.md](agents.md) and
   nothing else.
3. Run each task at least twice per arm and report every run.
4. Measure cost as tokens summed over turns, since each turn re-reads the context.
5. Have answers judged against the source by someone who does not know the arm.
6. If you change fxmap or the note after seeing results, say so, and count later runs on those
   tasks as seen.
