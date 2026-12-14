# fnreach for coding agents

Agents given fnreach without a word on when to use it mostly do not use it (see
[benchmarks.md](benchmarks.md)). Paste the note below into the file your agent reads at the
start of a session (`CLAUDE.md`, `AGENTS.md`, a system prompt). It is the text the benchmarks
used, plus the sentence on conditions that the cargo round showed was missing.

```markdown
## fnreach

fnreach answers questions about this crate's design, call graph and side effects from the whole crate at
once (static analysis, a few seconds a call). Run it from the crate root. Use it before grepping
when the question is one of these, because one call replaces a series of searches and reads:

    fnreach overview                          the crate's design on one screen: its parts and the calls between them, where I/O happens, entry points and the `match`es that dispatch, central types, shared functions. Run it first in a crate you do not know
    fnreach type NAME                         where values of one type come from and go: functions that make one, take one (`&mut`/`&`/value) by part, struct fields that hold one, its methods by callers in other parts
    fnreach callers NODE                      every caller of a function, up to `main`, with the file:line of each call; for a helper that makes an error value, the other functions and places that make the same value
    fnreach path FROM TO                      the chain of calls from one function to another, with file:line
    fnreach show NODE --effect NAME[,NAME..]  whether a function can do an effect through any chain of calls: the chain, and every place it happens
    fnreach show NODE [NODE..]                a function's calls in source order with the condition each is under, where it returns an error, panics or warns (line, condition, message), its effects, its callers; for a function of another crate of the workspace, where it is, its errors and warnings and the calls it makes there
    fnreach in FILE                           the functions of a file, one line each

NODE is a path or a unique tail of one (`Config::load`, `main`), or FILE.rs:LINE.
Effects: fs.read fs.write fs env net process thread time random panic unsafe stdin stdout stderr.
`?` after an effect = possible, unproven. `maybe reached:` before a place = reached only
through such a call. An effect neither listed nor under `unknown` is ruled out.
A caller in the graph *can* reach the function; a call printed `under` a condition (a `match`
arm, an `if`) runs only when it holds. Before saying that a caller does reach it through such
a call, read that one function and check which value the caller passes.
Add `2>/dev/null` to drop warnings. For anything else (what the code does with values,
parsing, a message built in another crate), read the source. Cite the line numbers fnreach or
`grep -n` print; do not count lines in a printed range.
```

## What agents get wrong, and what to tell them

- **They check every answer by reading the code.** A listed effect comes with its chain and
  line numbers: reading the last line of the chain is enough. A "no" is a proof under the
  assumptions fnreach prints with it.
- **They call fnreach once per function in a loop.** `show A B C --effect x,y` takes several
  functions and several effects in one call.
- **They read "can reach" as "does".** A function is a caller of everything its body calls.
  fnreach leaves out a caller that passes a value written out at the call (`Action::Get(..)`,
  `false`, `None`) for which the call is not made, and `callers` says how many it left out. For
  a value computed at run time it cannot: the call is listed with the condition it is under,
  and that function is the one to read.
- **They read `?` as yes.** It means fnreach found a path it cannot be sure is taken: a method
  call on a value whose type it could not tell, one of several trait implementations, or a
  `Drop`.

## Claude Code: facts added to file reads

[fnreach/hooks/claude_read.py](../fnreach/hooks/claude_read.py) is a PostToolUse hook. After Claude
reads lines of a Rust file, it adds what fnreach knows about the functions in them: what each can
do, its callers and its callees. Each function is shown once per session. Install instructions
are at the top of the file.

In the benchmark on effect questions, putting fnreach's facts into the tools the agent already
uses (read, grep) worked better than offering fnreach as a separate tool.
