# Does fnreach help? What was measured, and how far to trust it

> The tool was called `fxmap` while this was measured (renamed on 2026-12-11, the same code).
> The recorded prompts and answers under `experiments/benchmark/` keep that name.

Short version:

- On questions about effects and call chains in a large crate, an agent with fnreach needs far
  fewer steps. These questions were written by fnreach's author, so read those numbers as the
  best case.
- On six everyday tasks in a mid-sized crate, with fnreach merely available, agents ignored it in
  four and it saved nothing in the other two. Answer quality was the same.
- With a short note telling the agent which questions fnreach is for, the three tasks it applies
  to cost 15% to 42% less. Those are the tasks the note and several fixes were derived from, so
  this is not an independent result.
- On three new tasks in cargo, written before fnreach was run on them, agents with the note used
  a third fewer tokens (6% to 50% by task). Their answers were as good on two tasks and worse
  on the third, where both took "this function can reach that one" from the call graph as
  "it does" and named commands that never get there. They also took longer on the clock.
- For finding the files to change from an issue's text, fnreach does not help.
- On three design questions (plan a new command or setting, explain a pipeline), agents that
  started with `fnreach overview` spent the same tokens as plain agents and scored about a
  point higher on average, all of it on one task. Two runs per arm: a hint, not a result.

Every number below is a small sample. Nothing here has been reproduced by anyone else.

## 1. Effect questions on cargo (the favourable case)

Questions like "can this function, through anything it calls, use the network?" on cargo
(105k lines), graded against an answer key written without fnreach. Method and runs:
[experiments/benchmark](../experiments/benchmark/README.md).

| Model | Without fnreach | With fnreach |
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
| fnreach | 5, 5, 4 | 292k, 291k, 233k (mean 272k) |

Why these are biased:

- The questions ask for exactly what fnreach computes.
- The prompt told the agent to use fnreach.
- fnreach's output was improved against the `output_metadata` question over several rounds. The
  272k figure is from a build tuned on that same question.
- Three tasks, two or three runs each.

## 2. Everyday tasks on just (the honest case)

[just](https://github.com/casey/just) at `c8976f36` (29k lines), a crate fnreach had never been run
on. Six tasks written before looking at fnreach's output for any of them. Sonnet 5.5, two runs per
arm. The prompt listed fnreach's commands and ended "It is optional: use it if it helps". Agents
could not edit, build or run. Cost is context tokens summed over the agent's turns.

| Task | grep and read | fnreach available | fnreach calls |
|---|---|---|---|
| T1 Audit: which of seven invocations can start a process or write files | 466k, 545k | 353k, 620k | 3, 4 |
| T2 Refactor: every call site of `Recipe::run` and every chain from `main` | 256k, 255k | 308k, 261k | 2, 2 |
| T3 Bug report: temp files left behind | 279k, 216k | 277k, 278k | 0, 0 |
| T4 Explain the `[confirm]` flow from `main`, and what declining does | 329k, 397k | 371k, 332k | 0, 0 |
| T5 Review one commit | 261k, 205k | 265k, 265k | 0, 0 |
| T6 Operator precedence in the parser | 146k, 148k | 147k, 147k | 0, 0 |

- No saving on any task. In four of six the agent never called fnreach.
- T1 with fnreach took 180 to 204 s of wall time against about 50 s, because each fnreach call
  took 8 s or more at the time (see "What this changed").
- Quality, T1 and T2 only (the tasks where fnreach was used): a second model (Opus 5.5) was
  given the question and the four answers under letters, checked each claim against the
  source, and scored 0 to 10. T1: grep 8 and 7, fnreach 8 and 8. T2: grep 8 and 8, fnreach 9 and 6.
  The 6 came from misreading a cut-off callers tree. Two answers named fnreach in their text, so
  the judge was not fully blind.

### What this changed in fnreach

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

| Task | grep and read (mean) | fnreach with the note | change |
|---|---|---|---|
| T1 Audit | 505k | 507k, 351k (mean 429k) | -15% |
| T2 Refactor | 256k | 148k, 147k (mean 148k) | -42% |
| T4 Explain a flow | 363k | 258k, 325k (mean 291k) | -20% |

Every run called fnreach, one to three times. These answers were not judged. Read against the
judges' findings for the first round, they reach the same conclusions, and one T2 answer
attached two line numbers to the wrong step of a chain.

This is not independent evidence: the fixes and the note came from these very tasks. It shows
that the cost of the first round was mostly agents not reaching for the tool, and a slow tool.
The fair test of the note, on tasks it had not seen, is the next section.

## 3. Unseen tasks on cargo, with the note (the fair test of the note)

Three tasks on cargo 0.103 (105k lines), written before fnreach was run on any of them and with
no change to fnreach or to the note in between. Sonnet, read-only, two runs per arm; the fnreach arm
got the note from [agents.md](agents.md), the other arm the same prompt without it. One Opus
judge per task saw the four answers under letters and checked each claim against the source.
Runs, prompts and answers: [realtasks-cargo](../experiments/benchmark/realtasks-cargo/README.md).

| Task | grep and read | fnreach with the note | tokens | judge, grep | judge, fnreach |
|---|---|---|---|---|---|
| C1 Every call site of a function, and which subcommands reach two of them | 313k, 370k | 208k, 209k | -39% | 9, 10 | 7, 5 |
| C2 What `cargo new foo` does, from `main` to the write of `Cargo.toml` | 443k, 435k | 396k, 427k | -6% | 8, 8 | 8, 9 |
| C3 Can `cargo clean --dry-run` delete or write anything? | 610k, 694k | 276k, 372k | -50% | 9, 10 | 9, 8 |

Tokens are the context sent to the model, summed over turns. Every run of the fnreach arm called
it two or three times.

What this shows:

- **The saving is real on tasks that are about call chains and effects, and absent otherwise.**
  C3 took half the tokens: one `show --effect fs.write` call replaced the reading of five files.
  C2 was mostly about what the code does with a name and a path, and fnreach saved little.
- **The answers were worse on C1.** `save_credentials` is called from the login and the logout
  arm of a `match action` in `TokenCredential::perform`. `cargo publish`, `owner`, `yank` and
  `search` go through `perform` with another action and never reach it, but they are callers in
  the graph, and fnreach listed them. One answer gave a `publish` chain as fact, the other
  mentioned the four commands as unverified. Neither read a single file: both arms' answers on
  call sites were otherwise complete and correct. The grep-only agents read `perform` and got it
  right.
- **It was slower on the clock.** A call took 15 seconds or more on cargo, with six agents
  running at once: the fnreach runs took 2 to 4 minutes each, the others 65 to 85 seconds.

fnreach's graph is an over-approximation by design: a function "can reach" another when some
chain of calls exists, whatever the values passed. That is the right side to err on for a proof
that something cannot happen, and the wrong thing to hand an agent as a list of who does.

### What this changed in fnreach

- `callers` now prints the condition each call is under (`calls it at token.rs:50 under
  `match action: Action::Login(options)`; at 66 under `match action: Action::Logout``), and
  its summary says that a transitive caller can reach the function, not that it does.
- The note for agents says the same, and asks for one read of the function a conditional call
  is in before naming who reaches something through it.

C1 was then run twice more with that build and that note, and judged again next to the two
grep-only answers of the first round: 212k and 213k tokens (38% under grep), scores 10 and 7
against 9 and 6. One answer left the four commands out and said why ("they do not run the
`Login` or `Logout` arms"); the other named `login` and `logout` and listed the four as
possible and not traced. Neither gave a false chain. This task is now a seen one, so this is a
check of the fix and not a new measurement.

The cause was then removed in the tool: arguments written out at a call are followed into the
`match` that tests them ([how-it-works.md](how-it-works.md#arguments-written-out-at-the-call)).
`callers save_credentials` lists the 13 functions of the login and logout chains instead of
232, and `path publish::exec save_credentials` answers that there is none and where it stops.
C1 was run twice more on that build: 155k and 212k tokens (3 and 4 turns, two and three
fnreach calls), against 313k and 370k for grep in the first round. Both answers name `login`
and `logout` only, with the chain for each, and say that the token lookups pass `Action::Get`
and are left out. They were not judged blind, only read against the point the first round got
wrong, and neither agent read the functions on the chain: the right answer came from the tool
alone, which is the case the note still warns about for values it cannot follow.

It also shows how much a judge's score moves: the same grep-only answer got 9 from the first
judge and 6 from the second. Differences of a point or two between arms in the table above
mean nothing; the C1 gap in the first round (7 and 5 against 9 and 10) rests on a false claim
both judges would count, and is the one to take seriously.

### The three tasks again, on a later build (2026-12-14)

All three tasks again on the build of 2026-12-14: effects followed across crates, readers and
writers handed in, rules for libgit2, the first run on all cores. The note was the one in
[agents.md](agents.md) that day, and the protocol the same (Sonnet, two runs per arm, one blind
Opus judge per task). C1 is a seen task now; C2 and C3 had not been looked at since the first
round. Answers and judges' reports: `answers4/` in
[realtasks-cargo](../experiments/benchmark/realtasks-cargo/README.md).

| Task | grep and read | fnreach with the note | tokens | judge, grep | judge, fnreach |
|---|---|---|---|---|---|
| C1 call sites, and who reaches two of them | 369k, 364k | 153k, 153k | -58% | 9, 10 | 6, 8 |
| C2 `cargo new foo`, from `main` to `Cargo.toml` | 375k, 358k | 308k, 550k | +17% | 7, 6 | 4, 7 |
| C3 can `cargo clean --dry-run` write or delete? | 474k, 427k | 334k, 404k | -18% | 7, 6 | 7, 6 |

In all, 1.90M tokens against 2.37M (20% less), and a mean score of 6.3 against 7.5.

- **The grep arm got cheaper and faster.** 2.37M tokens against 2.87M in the first round, and
  23 to 44 seconds a run. The fnreach arm took 50 to 79 seconds, against 2 to 4 minutes in the
  first round: its calls are no longer the slow part.
- **C1: the false chain is gone, and a new misreading took its place.** Both fnreach answers named
  `login` and `logout` only, with the chain for each, from two calls and no file read. One of
  them also listed `cargo_clean.rs:201` and `:207` as call sites: they are calls of `Layout::new`,
  one level up in the `callers` tree, where every line said "calls it at". Lines below the first
  level now name what is called (`calls Layout::new at src/ops/cargo_clean.rs:201`). Both also
  repeated "one of 3 possible targets" for the `dyn Credential` call; the other implementations
  are in other crates, and the output now says "in this crate".
- **C2 again saved nothing.** The question is about what the code does with a path and a name,
  and both fnreach runs read about as much as the grep runs. One of them spent four calls on
  names that are not functions (`write_cargo_toml`) and took 550k tokens. The 4 is for an answer
  that skipped two steps of the dispatch and got the error text wrong. Those steps are in code
  the agent read itself, not in fnreach's output.
- **C3: every answer missed the same write.** `Profiles::new` loads the rustc info, whose cache
  writes `target/.rustc_info.json` when it is dropped, so even a plain `cargo clean --dry-run`
  can write it. fnreach's `show clean --effect fs.write` does not list it either: the cache
  belongs to the `GlobalContext` and is dropped when `main` ends, not inside `clean`. Drops of
  values that outlive the function asked about are a limit of the tool, not something the note
  can fix.
- **The judges were harsher this time.** The C3 judge found a write none of the eight answers
  had; scores here are not comparable with the first round's, only between arms of a round.

So the saving holds where the task is about call chains (C1, and C3 less than before since the
grep arm got cheaper) and is absent where it is not (C2). The answers were not better: a point
or so lower on average, within what one judge moves. The two low scores are a misread `callers`
tree (fixed in the output) and an answer whose errors came from its own reading.

### C1 and C2 after the fixes (2026-12-14)

The low scores of that round went back to fnreach's output twice: a misread `callers` tree, and
calls that failed with nothing on stdout (`main` named two functions, and the note's
`2>/dev/null` hid the error). Fixes: lines below the first level of `callers` name what is called;
errors go to stdout; `main` means the binary's `main`; a function taken as a value
(`"new" => new::exec`) is printed as that in `path` and `callers`, not as a call; dynamic calls
count their targets "in this crate". C1 and C2 were run twice more on that build, and a new
blind judge per task saw them next to the round's two grep-only answers.

| Task | grep and read | fnreach with the note | tokens | judge, grep | judge, fnreach |
|---|---|---|---|---|---|
| C1 | 369k, 364k | 211k, 211k | -42% | 8, 10 | 10, 9 |
| C2 | 375k, 358k | 366k, 401k | +5% | 7.5, 6 | 7, 8.5 |

- C1: no false call site and no false chain in either answer; both from three fnreach calls
  and no file read.
- C2: the best answer of the four was a fnreach one, and the other gave no false claim. One still
  took `expand_aliases`, which looks the name up only to check for a clash with an alias, for
  the dispatch: the real one calls a function pointer in `Exec::exec`, which fnreach does not
  follow, so `path` shows the other chain. Tokens are even with grep: the task is mostly
  reading.
- The grep answers, judged again, moved by up to a point and a half (7 and 6 before, 7.5 and 6
  now; 9 and 10 before, 8 and 10 now): one judge's score of one answer is worth little, the
  claims behind it are what to read.

### C1 and C2 once function pointers are followed (2026-12-14)

fnreach then followed calls through function pointers: `path main cargo_new::mk` goes through
`Exec::exec` and the call of the function value at cli.rs:494, and taking a function as a value
is no longer a call. Two more fnreach runs per task, judged blind next to the same grep answers:

| Task | grep and read | fnreach with the note | tokens | judge, grep | judge, fnreach |
|---|---|---|---|---|---|
| C1 | 369k, 364k | 213k, 211k | -42% | 9, 9 | 10, 8 |
| C2 | 375k, 358k | 327k, 384k | -3% | 6, 7 | 5, 6.5 |

- C2: both fnreach answers now give the real dispatch (`Exec::exec` calling the builtin at
  cli.rs:494), and neither takes `expand_aliases` for it; one of the grep answers leaves that call
  out. Tokens went from +5% to -3% against grep.
- The C2 scores did not follow: what the judge took points for was the name validation (what
  `PackageName::new` rejects, which checks are errors and which warnings) and line numbers off by
  one to three, in all four answers. That part of the task is reading code, which fnreach does not
  do. The grep answers moved again under a new judge (7.5 and 6 last time, 6 and 7 now).
- C1 is unchanged: three fnreach calls, no file read, no false call site or chain.

### Haiku (2026-12-14)

The same two tasks by Haiku, both arms, same prompts, on the same build:

| Task | grep and read | fnreach with the note | tokens | judge, grep | judge, fnreach |
|---|---|---|---|---|---|
| C1 | 559k, 641k | 220k, 224k | -63% | 10, 10 | 9, 10 |
| C2 | 583k, 847k | 537k, 387k | -35% | 9, 8.5 | 5.5, 6.5 |

- Haiku without fnreach takes more turns and reads more than Sonnet (23 to 28 other calls on
  C1, against 2 to 4 with fnreach), so the saving is larger than on Sonnet: -63% on C1, where
  the answers are as good.
- On C2 the fnreach answers lost on the same points as Sonnet's: what `PackageName::new`
  rejects, which name checks are errors and which warnings, the error text. Both said they had
  not read the validation.

### C2 once `show` lists errors and warnings (2026-12-14)

What the C2 judges took points for was in the source, not in fnreach's output: which checks of
`check_name` stop with an error and which only warn, and the messages. And `show` printed
the effects first, up to 80 lines, before the calls in source order, so `show .. | head -80`
cut those off. `show` now prints the calls first, then every `bail!`, `Err(..)`, `ensure!`,
`panic!`, `.warn(..)` and `.context(..)` of the function and its closures, with the line, the
conditions it is under and the message; the note says so, and to cite printed line numbers.
Two new fnreach runs per model, judged blind next to the same grep answers:

| Model | grep and read | fnreach with the note | tokens | judge, grep | judge, fnreach |
|---|---|---|---|---|---|
| Sonnet | 375k, 358k | 335k, 222k | -24% | 5.5, 6.5 | 9, 6 |
| Haiku | 583k, 847k | 370k, 448k | -43% | 8, 8 | 6, 5 |

- Sonnet: the 9 is the answer that took the list as given: every bail and warning by line,
  Windows only on Windows, the build-dir check only for a binary. The 6 is the one that read the
  source instead and misread it. Tokens fell from -3% to -24% against grep: fewer reads.
- Haiku: cheaper still, no better. Both answers again leave out what `PackageName::new` rejects:
  it is in another crate of the workspace (cargo-util-schemas), which fnreach reads only as a
  summary of effects, so `show` cannot name its errors; one grouped a line of the list with the
  wrong kind.
- What would help next: the same list for the functions of the workspace's other crates.

### C2 once the workspace's other crates are read for errors (2026-12-14)

Three more rounds of C2, each on a build changed after the one before, judged blind next to the
same grep answers (a new judge each round, so the grep answers were scored three times more):

| Round, build | What changed | Sonnet tokens | Sonnet, grep / fnreach | Haiku tokens | Haiku, grep / fnreach |
|---|---|---|---|---|---|
| 8, df5e101 | `show` on a function of another crate of the workspace: where it is, its errors and warnings, its calls there; calls into those crates listed | -16% | 6.5 / 7 | -45% | 8.25 / 6 |
| 9, 9ae2ecc | each such call lists the errors under it, down its calls in its crate | -13% | 5.75 / 6.5 | -26% | 8.25 / 6 |
| 10, 5fc57fb | `show` of several functions: one line per effect (three fnreach runs per model) | -19% | 6 / 7 | -15% | 8 / 7 |

- Round 8: no run asked `show` about `PackageName::new`, because `show check_name` said it had
  "errors and warnings: 0", true of its own body; the rules are two calls down, in
  `validate_name`. Round 9 lists them under the call, with file:line and message.
- Round 9: still no run cited them. One had asked for `show new mk check_name | head -150`: the
  places of `new`'s effects took 55 lines and `unknown` 20, and `check_name` fell past the cut.
- Round 10: two of three Sonnet runs give the rules with restricted_names.rs:49/56/65/77, the
  first fnreach answers to; Haiku's best one names two of them. The answers judged best on either
  side still miss something (a bail, a help text), and most points now go to wrong line numbers.
- The judge's noise is about two points: the same grep answer scored 5, 6.5 and 7 in three rounds.
  On this question, three rounds put Sonnet with fnreach slightly ahead of grep at fewer tokens,
  and Haiku with fnreach a point or two behind at fewer tokens; neither gap is larger than the noise.

## 4. Finding where to change (no gain)

Eleven cargo issues: name the files a fix has to touch, from the issue's text. fnreach did not
help. Grep finds an error message or a flag name in one or two calls, and fnreach has nothing to
add to that.

## 5. Design questions with `overview` (cheaper on long paths, no clear quality effect)

Three questions that need the crate's structure before the answer: plan `cargo deps-count`,
explain the architecture of `cargo build`, plan a `log-file` setting in just. Two Sonnet runs
per arm, one blind Opus judge per task. Details, answers and the letter key are in
[experiments/benchmark/realtasks-design](../experiments/benchmark/realtasks-design/README.md).

| | Plain tools | With the note and `overview` |
|---|---|---|
| Mean cost (context tokens) | 338k | 331k |
| Mean judge score (0-10) | 6.9 | 7.8 |

All F runs began with `overview`. The gain is two points on the cargo subcommand plan (fewer
wrong line numbers) and nothing clear on the other two.
Each task had an existing example to copy, which is what grep finds fastest.

A second round asked three questions with no example to copy (splitting `GlobalContext`, the paths
errors take to the user, lazy parameter defaults in just). There the fnreach arm was cheaper,
326k against 398k tokens (all of it on the error-path question, 390k against 587k), but scored
lower, 6.7 against 7.8: its answers read less source and cited more wrong lines. The two rounds
disagree on quality; what they agree on is that fnreach finds the structure faster and that an
answer is only as good as the code its writer actually read.
A third arm added the `type` command and a "read every function you cite" sentence. On the two
cargo questions it scored 7.25, against 8.0 for plain tools and 6.75 for the round-2 fnreach arm, at
357k tokens against 430k and 325k. On the `GlobalContext` question it was the cheapest arm, about
220k, and scored like the plain one.

## What has not been measured

- Tasks that end in a code change graded by the project's tests. Forty cargo fixes are being prepared
  for this in [experiments/benchmark](../experiments/benchmark/DESIGN.md) and have not been run.
- Any crate other than cargo and just, any model family other than Claude and one small Qwen.
- More than three unseen tasks. Section 3 is six runs per arm: enough to see a pattern, not to
  put a number on it.
- Whether fnreach's "no" answers are right. They are proofs under assumptions fnreach prints; the
  assumptions have been checked by hand on a few functions only.
- An arm with the call graph but without effects, to tell which of the two does the work.

## How to run a fair comparison yourself

1. Pick the crate and write the tasks before running fnreach on them.
2. Give both arms the same prompt. In the fnreach arm add the note from [agents.md](agents.md) and
   nothing else.
3. Run each task at least twice per arm and report every run.
4. Measure cost as tokens summed over turns, since each turn re-reads the context.
5. Have answers judged against the source by someone who does not know the arm.
6. If you change fnreach or the note after seeing results, say so, and count later runs on those
   tasks as seen.
