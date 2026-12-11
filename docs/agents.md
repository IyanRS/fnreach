# fxmap for coding agents

Agents given fxmap without a word on when to use it mostly do not use it (see
[benchmarks.md](benchmarks.md)). Paste the note below into the file your agent reads at the
start of a session (`CLAUDE.md`, `AGENTS.md`, a system prompt). It is the text the benchmarks
used, plus the sentence on conditions that the cargo round showed was missing.

```markdown
## fxmap

fxmap answers questions about this crate's call graph and side effects from the whole crate at
once (static analysis, a few seconds a call). Run it from the crate root. Use it before grepping
when the question is one of these, because one call replaces a series of searches and reads:

    fxmap callers NODE                      every caller of a function, up to `main`, with the file:line of each call
    fxmap path FROM TO                      the chain of calls from one function to another, with file:line
    fxmap show NODE --effect NAME[,NAME..]  whether a function can do an effect through any chain of calls: the chain, and every place it happens
    fxmap show NODE [NODE..]                a function's effects, its calls in source order with the condition each is under, its callers
    fxmap in FILE                           the functions of a file, one line each

NODE is a path or a unique tail of one (`Config::load`, `main`), or FILE.rs:LINE.
Effects: fs.read fs.write fs env net process thread time random panic unsafe stdin stdout stderr.
`?` after an effect = possible, unproven. `maybe reached:` before a place = reached only
through such a call. An effect neither listed nor under `unknown` is ruled out.
A caller in the graph *can* reach the function; a call printed `under` a condition (a `match`
arm, an `if`) runs only when it holds. Before saying that a caller does reach it through such
a call, read that one function and check which value the caller passes.
Add `2>/dev/null` to drop warnings. For anything else (what the code does with values,
messages, parsing), read the source.
```

## What agents get wrong, and what to tell them

- **They check every answer by reading the code.** A listed effect comes with its chain and
  line numbers: reading the last line of the chain is enough. A "no" is a proof under the
  assumptions fxmap prints with it.
- **They call fxmap once per function in a loop.** `show A B C --effect x,y` takes several
  functions and several effects in one call.
- **They read "can reach" as "does".** fxmap's graph has every call a function contains, whatever
  the arguments. In cargo, `save_credentials` is called from two arms of a `match action`
  (login and logout); `cargo publish` goes through the same function with another action and
  never gets there, yet it is among the transitive callers. `callers` prints the condition
  each call is under for this reason.
- **They read `?` as yes.** It means fxmap found a path it cannot be sure is taken: a method
  call on a value whose type it could not tell, one of several trait implementations, or a
  `Drop`.

## Claude Code: facts added to file reads

[fxmap/hooks/claude_read.py](../fxmap/hooks/claude_read.py) is a PostToolUse hook. After Claude
reads lines of a Rust file, it adds what fxmap knows about the functions in them: what each can
do, its callers and its callees. Each function is shown once per session. Install instructions
are at the top of the file.

In the benchmark on effect questions, putting fxmap's facts into the tools the agent already
uses (read, grep) worked better than offering fxmap as a separate tool.
