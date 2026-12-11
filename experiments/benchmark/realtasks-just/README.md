# Everyday tasks on just

The runs behind section 2 of [docs/benchmarks.md](../../../docs/benchmarks.md). The tool was
called `fxmap` when they were made (it is `fnreach` now); the prompts and answers are as recorded.

- Crate: [just](https://github.com/casey/just) at `c8976f36`.
- Agent: Claude Sonnet 5.5 as a subagent, read-only, two runs per task and arm.
- `measure.py`: the six tasks as given, the agent ids of each run, and the script that counts
  turns and context tokens from the transcripts and writes each task's four answers under
  letters for a judge.
- `prompt-example.txt`: the full prompt of one run of the fxmap arm. The other arm's prompt is
  the same without the paragraph on fxmap.
- `answers/T1.md` to `T6.md`: the question and the four answers as the judge saw them;
  `answers/key.json` says which letter was which arm.

The transcripts themselves are not in the repository.
