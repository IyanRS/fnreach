# Held-out round 1: results (2026-12-14)

fnreach a65d3c1, frozen. One run per question, arm and model; the prompts are those of C2 (the fnreach
arm adds the repository's notes for agents). Tokens are the subagent's total, tool calls in brackets.

| | H1 tar | H2 ignore | H3 ignore | H4 toml_edit | total |
|---|---|---|---|---|---|
| Sonnet, grep | 61.9k (4) | 59.6k (6) | 62.3k (5) | 57.9k (6) | 241.8k (21) |
| Sonnet, fnreach | 62.3k (5) | 59.7k (5) | 60.4k (5) | 59.5k (7) | 241.8k (22) |
| Haiku, grep | 71.3k (7) | 69.5k (7) | 69.6k (17) | 69.4k (21) | 279.8k (52) |
| Haiku, fnreach | 71.9k (9) | 81.1k (9) | 72.5k (6) | 65.3k (7) | 290.8k (31) |

Grading against key.md (not blind: the 16 answers were so close that blind Opus judges, whose noise
was about ±2 points on C2, could not separate them). Every answer had the key's must-haves:
- H1: `..` skipped, the canonical parent check, the hard link source checked, the symlink target unchecked.
- H2: the error attached to an `Ok(DirEntry)`, read with `error()`.
- H3: all seven sources and their switches.
- H4: the chain and the seven other sites.
Differences were in extras (a race caveat, `create_new` not following symlinks), spread across both arms.
The two fnreach answers on H4 said they had not read the conditions at three of the sites and still
described them right.

What it says:
- On crates of 5 to 10 thousand lines, these questions are answered by grep and a few reads in 4 to 7
  calls; fnreach adds nothing to the answer and nothing to the cost for Sonnet. For Haiku it cut the
  calls by 40% (52 to 31) for 4% more tokens: the H3 and H4 grep runs took 17 and 21 calls.
- The C2 gains (cargo, about 200 thousand lines) do not carry over to small crates. That is consistent
  with fnreach paying off where grep finds too much, and says nothing yet about other large code.
