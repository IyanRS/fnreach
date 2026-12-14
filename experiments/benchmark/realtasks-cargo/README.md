# Unseen tasks on cargo

The runs behind section 3 of [docs/benchmarks.md](../../../docs/benchmarks.md): a test of the
note for agents on tasks and a crate that neither the note nor fxmap's output had been tuned on.
The tool was called `fxmap` when they were made (it is `fnreach` now); the prompts and answers
are as recorded.

- Crate: [cargo](https://github.com/rust-lang/cargo) 0.103.0, a checkout from December 2026.
- Agent: Claude Sonnet 5.5 as a subagent, read-only, two runs per task and arm.
- Arms: the same prompt, with and without the note from [docs/agents.md](../../../docs/agents.md)
  (as it was before the sentence on conditions was added).
- The tasks were written before fxmap was run on any of them, and fxmap was not changed between
  writing them and running them.
- Judge: Claude Opus 5.5, one per task, the four answers under letters, each claim checked
  against the source.
- `measure.py`: the three tasks as given, the agent ids of each run, and the script that counts
  turns and context tokens from the transcripts and writes each task's four answers under
  letters for the judge.
- `prompt-example.txt`: the full prompt of one run of the fxmap arm. The other arm's prompt is
  the same without the paragraph on fxmap.
- `answers/C1.md` to `C3.md`: the question and the four answers as the judge saw them;
  `answers/key.json` says which letter was which arm.
- `answers/C1-rerun.md`: the first task again after fxmap was changed (see the section), next to
  the two grep-only answers of the first round.
- `answers/C1-values.md`: the first task a third time, after arguments written out at a call
  were followed into the `match` that tests them. Two runs, not judged.
- `measure4.py` and `answers4/`: the three tasks again on the build of 2026-12-14, with the
  note from that day: the agent ids, the answers under letters, `key.json`, and each judge's
  report (`judge-C1.md` to `judge-C3.md`).
- `measure5.py` and `answers5/`: C1 and C2 again after the fixes that round led to, the new
  fnreach answers next to the round's grep-only ones, judged again.
- `measure6.py` and `answers6/`: the same once fnreach follows calls through function pointers.
- `measure_haiku.py` and `answers-haiku/`: C1 and C2 by Haiku, both arms, on that build.
- `measure7.py` and `answers7/`: C2 by Sonnet and by Haiku once `show` lists where a function
  returns an error or warns, next to the grep runs above.
- `measure8.py` to `measure10.py` and `answers8/` to `answers10/`: C2 by Sonnet and by Haiku once
  fnreach reads the errors of the workspace's other crates, three rounds, each after a fix.

The transcripts themselves are not in the repository.
