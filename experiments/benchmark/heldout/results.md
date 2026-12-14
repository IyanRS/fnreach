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

# Held-out round 2: larger crates (2026-12-14)

regex-automata (65k lines), h2 (26k), clap_builder (29k). fnreach a65d3c1, frozen.

| | H5 regex-automata | H6 h2 | H7 clap_builder | H8 h2 | total |
|---|---|---|---|---|---|
| Sonnet, grep | 65.6k (5) | 68.2k (19) | 60.9k (6) | 69.7k (7) | 264.4k (37) |
| Sonnet, fnreach | 68.9k (7) | 65.0k (8) | 60.1k (5) | 59.4k (5) | 253.4k (25) |
| Haiku, grep | 97.4k (28) | 82.0k (22) | 78.5k (29) | 84.1k (13) | 342.0k (92) |
| Haiku, fnreach | 81.4k (15) | 83.5k (12) | 71.0k (10) | 71.9k (6) | 307.8k (43) |

Grades against key.md, out of 10 (again not blind):

| | H5 | H6 | H7 | H8 | mean |
|---|---|---|---|---|---|
| Sonnet, grep | 7.5 | 9 | 9 | 9 | 8.6 |
| Sonnet, fnreach | 9 | 9 | 9 | 7 | 8.5 |
| Haiku, grep | 9 | 9 | 9 | 8 | 8.75 |
| Haiku, fnreach | 9 | 9 | 8.5 | 6 | 8.1 |

- H5: the Sonnet grep run named `nfa_size_limit` but not where or why the NFA fails; the fnreach run found
  the size limit, too many states and the word boundary error with their lines.
- H6 and H7: the same answer in all four.
- H8: both fnreach runs missed the ENHANCE_YOUR_CALM cases (header list too large, too many CONTINUATIONs,
  too many resets). `fnreach callers library_go_away` lists every caller of that function, and the agents
  took it as the whole list; but the same error is also built by `library_go_away_data` and by
  `GoAway { .. }` directly, which grep for `GoAway` or `ENHANCE_YOUR_CALM` finds.

What it says: on larger code fnreach cut the calls by a third for Sonnet and by half for Haiku (92 to 43),
and tokens by 4% and 10%, with the same answers on three questions of four. Its one loss came from a
complete-looking list that was complete only for the function asked about.

### H8 re-runs after the `callers` change (fnreach arm only)

After round 2, `callers` of a function that builds one variant of the type it returns (like
`Error::library_go_away`) lists the other functions that build the same variant and the places
that build it directly (15f617c). It then also lists where each of those other functions is
called (527e9c2). H8 was re-run twice on the fnreach arm per model, once with each build.

| run | Sonnet | Haiku |
|---|---|---|
| round 2 | 7 | 6 |
| 15f617c (pointers to `callers` of the others) | 8.5: both too-many-resets cases, not the header-size ones | 7: the internal-reset case |
| 527e9c2 (their call sites inline) | 7: no ENHANCE_YOUR_CALM case | 7: no ENHANCE_YOUR_CALM case, but the send_reset path |

None of the four runs ran `callers library_go_away`, so none of them saw the new note. Their
transcripts show they started from the sending side (`callers GoAway::go_away`,
`show DynConnection::go_away_now`) and worked back to `handle_go_away`. The score changes are
run-to-run variation and say nothing about the change. On this question the gap is earlier: an
agent coming from the send path learns that an `Error::GoAway` value is sent, not where such
values are made.
