"""The agent's tools, per arm, and their sandboxed implementations.

Every path is relative to the workspace root and may not leave it. Outputs are capped the same
way in every arm. The fxmap tools re-analyze the working tree on every call, so they see the
agent's own edits.
"""
from __future__ import annotations

import fnmatch
import json
import os
import functools
import re
import subprocess
from dataclasses import asdict, dataclass
from pathlib import Path

from .common import TARGETS, CARGO, FXMAP, GIT_CMD, RUN_AS, WIN_AGENT, WORK, cargo_env, run_code

MAX_OUT = 30_000          # characters of any tool result
MAX_READ_LINES = 800
MAX_GREP = 200
CARGO_TIMEOUT = 600
CARGO_SUBCOMMANDS = {"build", "check", "test", "fmt", "clippy"}


@dataclass(frozen=True)
class Limits:
    """How much one tool call (and one turn) may return. Every arm of a run gets the same limits."""
    out: int = MAX_OUT                 # characters of any tool result
    read_lines: int = MAX_READ_LINES   # lines per read_file call
    grep: int = MAX_GREP               # matching lines per grep call
    cargo_out: int = 20_000            # characters of cargo output
    turn_out: int | None = None        # characters of all tool results of one turn (None: no limit)

    def as_dict(self) -> dict:
        return asdict(self)


DEFAULT_LIMITS = Limits()
SMALL_CONTEXT = 200_000   # below this many tokens of context, the limits scale with it


def limits_for(context_tokens: int | None) -> Limits:
    """The defaults were set for models with a 1M-token context. With a small context (a local
    model), one whole-file read at those limits takes about a quarter of 32k tokens, and a few
    reads at once fill it. Below SMALL_CONTEXT tokens: one tool result may take about 5% of the
    context (~4 characters a token), and the results of one turn together about 15%."""
    if not context_tokens or context_tokens >= SMALL_CONTEXT:
        return DEFAULT_LIMITS
    out = int(context_tokens * 4 * 0.05)
    return Limits(out=out, read_lines=max(40, out // 40), grep=max(20, out // 100), cargo_out=out,
                  turn_out=3 * out)


def _s(desc, **props):
    return {"type": "object", "properties": props, "required": [k for k, v in props.items() if not v.pop("_opt", False)],
            "additionalProperties": False}


def _p(t, d, opt=False):
    x = {"type": t, "description": d}
    if opt:
        x["_opt"] = True
    return x


BASE_TOOLS = [
    {"name": "list_dir", "description": "List a directory of the repository (directories end with /).",
     "input_schema": _s("", path=_p("string", "Directory relative to the repository root, e.g. `src` or `.`."))},
    {"name": "read_file", "description": f"Read a text file with line numbers, at most {MAX_READ_LINES} lines per call.",
     "input_schema": _s("", path=_p("string", "File relative to the repository root."),
                        start_line=_p("integer", "First line (1-based). Default 1.", True),
                        end_line=_p("integer", "Last line, inclusive. Default: start_line + 799.", True))},
    {"name": "grep", "description": f"Search file contents with a regular expression (Python `re` syntax). Returns up to {MAX_GREP} matching lines as path:line:text.",
     "input_schema": _s("", pattern=_p("string", "Regular expression."),
                        path=_p("string", "File or directory to search, relative to the root. Default `.`.", True),
                        glob=_p("string", "Only search files matching this glob, e.g. `*.rs`.", True))},
    {"name": "edit", "description": "Replace one exact occurrence of old_text in a file with new_text. old_text must occur exactly once.",
     "input_schema": _s("", path=_p("string", "File relative to the repository root."),
                        old_text=_p("string", "Exact text to replace, including whitespace."),
                        new_text=_p("string", "Replacement text."))},
    {"name": "write_file", "description": "Create or overwrite a file with the given content.",
     "input_schema": _s("", path=_p("string", "File relative to the repository root."),
                        content=_p("string", "Full file content."))},
    {"name": "cargo", "description": "Run cargo in the repository root (offline). Allowed subcommands: build, check, test, fmt, clippy. Returns the exit code and the last part of the output.",
     "input_schema": _s("", args={"type": "array", "items": {"type": "string"},
                                   "description": "Arguments after `cargo`, e.g. [\"test\", \"--test\", \"integration\", \"functions::\"]."})},
]

FXMAP_TOOLS = [
    {"name": "fxmap_tree", "description": (
        "Show the crate as a tree of modules with derived summaries: each module's public items "
        "(one-line signatures), its effects (fs, stdout, process, env, panic, ...: what it or "
        "anything it calls can do) and the error types it returns. Computed from the current code. "
        "Use `from` to zoom into a module and `depth` to limit how far down it goes."),
     "input_schema": _s("", **{"from": _p("string", "Module path to start from, e.g. `crate` or `crate::parser`. Default `crate`.", True)},
                        depth=_p("integer", "How many levels below `from` to show. Default: all.", True),
                        all=_p("boolean", "Also show private functions. Default false.", True))},
    {"name": "fxmap_show", "description": (
        "Show one module or function in detail: signature, file and line, effects (for each, the "
        "first call on the way and where it happens), error types, callees, the callers with the "
        "line where each calls it (how the function is used), and the other functions of its type "
        "or module (what a change to it most often has to touch too). "
        "The effects cover every call path, so it answers \"can this function, through anything it "
        "calls, use the network / write files / run a process ...?\" without reading the code. "
        "With `effect`: yes and one call chain with the line of each call (read only those to "
        "check), or no and what was searched. `full` gives every chain and every caller and callee."),
     "input_schema": _s("", node=_p("string", "Path like `crate::parser` or `crate::parser::Parser::parse_recipe`, or `src/parser.rs:120` for the function holding that line."),
                        effect=_p("string", "Only this effect's whole call chain, e.g. `net` or `fs.write`.", True),
                        full=_p("boolean", "Every chain whole and every caller and callee. Default false.", True))},
    {"name": "fxmap_callers", "description": (
        "Who calls a function, as a tree upward with the file and line of each call, then every "
        "function that reaches it through any chain of calls, counted by module, and the public "
        "functions among them: what a change to it can affect. For a module: the calls into it "
        "from outside it."),
     "input_schema": _s("", node=_p("string", "Function or module path; a unique tail such as `Parser::parse_recipe` is enough."),
                        depth=_p("integer", "Levels of the upward tree. Default 3.", True))},
    {"name": "fxmap_path", "description": (
        "A shortest chain of calls from one function to another, with the file and line of each "
        "call: how `from` ends up running `to`. Either end may be a module (any function in it)."),
     "input_schema": _s("", **{"from": _p("string", "Function or module the chain starts at.")},
                        to=_p("string", "Function or module the chain ends at."))},
]

# Word for word as fixed in DESIGN.md.
FXMAP_HINT = (
    "The `fxmap_*` tools answer questions about the code's structure from a call graph that "
    "rust-analyzer resolved: `fxmap_callers` lists the functions that can reach the one you are "
    "changing, `fxmap_path` shows how one function ends up calling another, `fxmap_show` gives a "
    "function's callers, callees and effects, and `fxmap_tree` gives a module's public items. "
    "They can save reading when you need to know where something is used or how a code path "
    "is reached, for example to check what else a change affects. They are optional.")

# Arm T (exploratory, 2026-12-09): calibrated trust. Models re-checked correct fxmap answers by
# reading, for dozens of turns; this says what fxmap is exact about, when to ask it first, and the
# only cases worth checking by hand.
FXMAP_TRUST = (
    "How to use fxmap here. fxmap knows, from rust-analyzer's resolution of every call in this crate, "
    "what each function can do through any chain of calls (its effects), who calls it, and how one "
    "function reaches another. Calls through traits and generics are followed to every possible "
    "target. Take these answers as true and do not re-check them by reading code: when fxmap says a "
    "function has no path to an effect or to another function, there is none. One fxmap call "
    "answers what would take dozens of reads, so ask fxmap first whenever the question is about "
    "reach: can X end up doing Y, what calls X, what does a change to X affect, how does X get to "
    "Y. Read code for what fxmap does not tell: what a function does with its data, and the exact "
    "lines to change. A `?` effect is one that only some possible targets have; read the call fxmap "
    "names to decide. fxmap cannot see calls through function pointers or closures stored and called "
    "later, or code that macros generate: check by reading only when the path in question goes "
    "through one of those.")

FXMAP_TRUST2 = FXMAP_TRUST.replace(
    "A `?` effect is one that only some possible targets have; read the call fxmap names to decide.",
    "When fxmap says \"not certain\" (an effect marked `?`), that is not a yes: it names the one call "
    "the answer turns on; read that call, and the call site it points to, before you answer.")
assert FXMAP_TRUST2 != FXMAP_TRUST

# Arm N: fxmap_show as a navigation tool (no effects), like the LSP servers agents get elsewhere.
FXMAP_SHOW_NAV = (
    "Show one module or function in detail: signature, file and line, error types, callees, the "
    "callers with the line where each calls it (how the function is used), and the other "
    "functions of its type or module (what a change to it most often has to touch too). `full` "
    "gives every caller and callee.")
EXACT_NOTE_NAV = (" Calls are resolved by rust-analyzer with type information (not by name), so callers, "
                  "callees and call chains are exact for this platform.")

EXACT_NOTE = (" Calls are resolved by rust-analyzer with type information (not by name), so callers, "
              "callees and the call chains behind effects are exact for this platform.")


def arm_tools(arm: str, exact: bool, limits: Limits = DEFAULT_LIMITS, test_bin: str = "integration") -> list[dict]:
    """The arm's tools; with an index, the fxmap tools say their call graph is exact. With scaled
    limits, read_file and grep state them. At the default limits the tools are as committed."""
    import copy

    def adjust(t: dict) -> dict:
        t = copy.deepcopy(t)
        if t["name"] == "cargo" and test_bin != "integration":   # the example names the task's suite
            a = t["input_schema"]["properties"]["args"]
            a["description"] = a["description"].replace('"integration", "functions::"', f'"{test_bin}", "timings::"')
        if ARMS[arm].get("no_effects") and t["name"] == "fxmap_show":
            t["description"] = FXMAP_SHOW_NAV
            del t["input_schema"]["properties"]["effect"]
        if exact and t["name"].startswith("fxmap_"):
            t["description"] += EXACT_NOTE_NAV if ARMS[arm].get("no_effects") else EXACT_NOTE
        if t["name"] == "read_file" and limits.read_lines != MAX_READ_LINES:
            t["description"] = t["description"].replace(f"at most {MAX_READ_LINES} lines",
                                                        f"at most {limits.read_lines} lines")
            e = t["input_schema"]["properties"]["end_line"]
            e["description"] = e["description"].replace(f"start_line + {MAX_READ_LINES - 1}",
                                                        f"start_line + {limits.read_lines - 1}")
        if ARMS[arm].get("outline") and t["name"] == "read_file" and ARMS[arm].get("no_effects"):
            t["description"] += (
                " A .rs file longer than that, read without start_line/end_line, gives its outline "
                "instead: every function with its line range and its number of callers. Then read "
                "the lines you need. A read of a .rs file ends with the same facts for the functions "
                "in it and where they are called from.")
        elif ARMS[arm].get("outline") and t["name"] == "read_file":
            t["description"] += (
                " A .rs file longer than that, read without start_line/end_line, gives its outline "
                "instead: every function with its line range, what it can do through any chain of "
                "calls (net, fs.write, process, ...) and its number of callers. Then read the lines "
                "you need. A read of a .rs file ends with the same facts for the functions in it.")
        if ARMS[arm].get("grep_context") and t["name"] == "grep":
            t["description"] += " A match in a .rs file is followed by the function it is in."
        if t["name"] == "grep" and limits.grep != MAX_GREP:
            t["description"] = t["description"].replace(f"up to {MAX_GREP} matching",
                                                        f"up to {limits.grep} matching")
        return t
    return [adjust(t) for t in ARMS[arm]["tools"]]


ARMS = {
    "A": {"tools": BASE_TOOLS, "preload": None},
    "B": {"tools": BASE_TOOLS + FXMAP_TOOLS, "preload": None},
    # B+: B's tools, and the system prompt says what the fxmap tools are for (DESIGN.md, "Real work
    # on cargo", amended 2026-12-08). Exploratory: it separates "fxmap doesn't help when used" from
    # "the agent doesn't use it".
    "B+": {"tools": BASE_TOOLS + FXMAP_TOOLS, "preload": None, "hint": FXMAP_HINT},
    # H: A's tools, no fxmap tools; each read of a .rs file ends with `fxmap in` for the lines read
    # (the functions defined there, their effects, caller and callee counts). Exploratory: fxmap's
    # facts delivered with what the agent already reads, without it having to ask.
    "H": {"tools": BASE_TOOLS, "preload": None, "annotate": True},
    # L: fxmap built into the tools every agent already uses, plus the fxmap tools that answer
    # questions about paths (no fxmap_tree: the outline replaces it). A .rs file too long for one
    # read opens as an outline of its functions (line ranges, effects, callers); reads end with
    # fxmap's facts about the functions in the lines read; grep hits in .rs files name the function
    # they are in. No hint in the system prompt: the tools describe themselves.
    "L": {"tools": BASE_TOOLS + [t for t in FXMAP_TOOLS if t["name"] != "fxmap_tree"], "preload": None,
          "outline": True, "spans": True, "grep_context": True},
    # T: L, plus FXMAP_TRUST in the system prompt.
    "T": {"tools": BASE_TOOLS + [t for t in FXMAP_TOOLS if t["name"] != "fxmap_tree"], "preload": None,
          "outline": True, "spans": True, "grep_context": True, "hint": FXMAP_TRUST},
    # T2: T, with FXMAP_TRUST2 (what to do with an uncertain answer); used with the fxmap whose
    # uncertain `--effect` answers say "not certain" and name the step they turn on.
    "T2": {"tools": BASE_TOOLS + [t for t in FXMAP_TOOLS if t["name"] != "fxmap_tree"], "preload": None,
           "outline": True, "spans": True, "grep_context": True, "hint": FXMAP_TRUST2},
    # N: L without effects (fxmap run with FXMAP_NO_EFFECTS=1): the same exact call graph, outline,
    # read notes, grep context, callers and paths, but nothing about what functions can do. The
    # baseline of a navigation tool (LSP-style: references, call hierarchy); N against L measures
    # what the effect summaries add on top of the call graph.
    "N": {"tools": BASE_TOOLS + [t for t in FXMAP_TOOLS if t["name"] != "fxmap_tree"], "preload": None,
          "outline": True, "spans": True, "grep_context": True, "no_effects": True},
    "C": {"tools": BASE_TOOLS + FXMAP_TOOLS, "preload": "fxmap_tree"},
    "R": {"tools": BASE_TOOLS, "preload": "source"},
}


ANNOTATION_MAX = 1500   # arm H: characters of fxmap facts added to one read


def cap(s: str, n: int = MAX_OUT) -> str:
    if len(s) <= n:
        return s
    return s[: n // 3] + f"\n... [{len(s) - n} characters omitted] ...\n" + s[-(2 * n) // 3:]


class ToolError(Exception):
    pass


class Toolbox:
    def __init__(self, ws: Path, arm: str, target_dir: Path, scip: Path | None = None,
                 limits: Limits = DEFAULT_LIMITS):
        self.ws = ws.resolve()
        self.limits = limits
        self.arm = arm
        self.no_effects = bool(ARMS[arm].get("no_effects"))
        self.target_dir = target_dir
        self.scip = scip
        self.names = {t["name"] for t in ARMS[arm]["tools"]}
        self.schemas = {t["name"]: t["input_schema"] for t in ARMS[arm]["tools"]}
        self.bytes_read = 0        # source text returned by read_file / grep (navigation cost)
        self.annotated: set[str] = set()   # arms H, L: functions already annotated in this run
        self._spans: dict[str, list[dict]] | None = None   # arm L: fxmap's functions by file
        self.annotation_chars = 0

    # -- helpers --
    def _path(self, rel: str) -> Path:
        p = (self.ws / rel).resolve()
        if p != self.ws and self.ws not in p.parents:
            raise ToolError(f"path `{rel}` is outside the repository")
        if ".git" in p.relative_to(self.ws).parts:
            raise ToolError("the .git directory is not accessible")
        return p

    def validate(self, name: str, inp) -> None:
        if name not in self.names:
            raise ToolError(f"unknown tool `{name}`")
        if not isinstance(inp, dict):
            raise ToolError("tool input must be a JSON object")
        sch = self.schemas[name]
        for k in sch["required"]:
            if k not in inp:
                raise ToolError(f"missing required field `{k}`")
        types = {"string": str, "integer": int, "boolean": bool, "array": list}
        for k, v in inp.items():
            if k not in sch["properties"]:
                raise ToolError(f"unknown field `{k}`")
            t = types[sch["properties"][k]["type"]]
            if not isinstance(v, t) or (t is int and isinstance(v, bool)):
                raise ToolError(f"field `{k}` must be {sch['properties'][k]['type']}")

    def call(self, name: str, inp: dict) -> tuple[str, bool]:
        """Returns (result text, is_error)."""
        try:
            self.validate(name, inp)
            return cap(getattr(self, "t_" + name)(**inp), self.limits.out), False
        except ToolError as e:
            return f"error: {e}", True
        except subprocess.TimeoutExpired:
            return "error: command timed out", True
        except (OSError, ValueError) as e:
            # e.g. a path the file system rejects; the model gets the error, the run goes on
            return f"error: {type(e).__name__}: {e}", True

    # -- base tools --
    def t_list_dir(self, path: str) -> str:
        p = self._path(path)
        if not p.is_dir():
            raise ToolError(f"`{path}` is not a directory")
        out = []
        for c in sorted(p.iterdir(), key=lambda c: (not c.is_dir(), c.name)):
            if c.name in (".git", "target"):
                continue
            out.append(c.name + ("/" if c.is_dir() else ""))
        return "\n".join(out) or "(empty)"

    def t_read_file(self, path: str, start_line: int = 1, end_line: int | None = None) -> str:
        p = self._path(path)
        if not p.is_file():
            raise ToolError(f"`{path}` is not a file")
        lines = p.read_text(encoding="utf-8", errors="replace").splitlines()
        if (ARMS[self.arm].get("outline") and p.suffix == ".rs" and start_line <= 1 and end_line is None
                and len(lines) > self.limits.read_lines):
            o = self._outline(p, len(lines))
            if o:
                return o
        start = max(1, start_line)
        end = min(len(lines), end_line if end_line is not None else start + self.limits.read_lines - 1, start + self.limits.read_lines - 1)
        body = "\n".join(f"{i:>5}  {lines[i - 1]}" for i in range(start, end + 1))
        self.bytes_read += len(body)
        more = f"\n[lines {start}-{end} of {len(lines)}]" if end < len(lines) or start > 1 else ""
        note = ""
        if p.suffix == ".rs" and ARMS[self.arm].get("annotate"):
            note = self._annotate(p, start, end)
        elif p.suffix == ".rs" and ARMS[self.arm].get("spans"):
            note = self._span_note(p, start, end)
        # The note fits inside the same result cap as every arm's reads: the code gives way to it.
        return cap((body or "(empty file)") + more, self.limits.out - len(note) - 60) + note   # 60: cap's marker

    # -- arm L: fxmap's facts inside read_file and grep --
    def spans(self, p: Path) -> list[dict]:
        """fxmap's functions in file `p` (from one `fxmap in --json` per run, redone after an edit)."""
        if self._spans is None:
            self._spans = {}
            try:
                for row in json.loads(self._fxmap("in", "--json")):
                    self._spans.setdefault(row["file"], []).append(row)
            except Exception:
                pass
            for rows in self._spans.values():
                rows.sort(key=lambda r: (r["line"], r["id"]))
        return self._spans.get(p.relative_to(self.ws).as_posix(), [])

    @staticmethod
    def _short(row: dict) -> str:
        """`Downloads::fetch` for `crate::workspace::package::Downloads::fetch`."""
        parts = row["id"].split("::")
        return "::".join(parts[-2:]) if len(parts) > 2 and parts[-2][:1].isupper() else parts[-1]

    @staticmethod
    def _fx(row: dict) -> str:
        """`  effects={..}`, or nothing when fxmap ran without effects (arm N)."""
        return "  effects={" + ", ".join(row["effects"]) + "}" if "effects" in row else ""

    def _outline(self, p: Path, n: int) -> str:
        rows = self.spans(p)
        if not rows:
            return ""
        what = ("" if self.no_effects else
                " (effects: what each can do through any chain of calls)")
        head = (f"{p.relative_to(self.ws).as_posix()} has {n} lines, more than one read shows. Its "
                f"functions, from fxmap's call graph{what}. Read the lines you need with "
                f"start_line/end_line.\n")
        body = []
        for r in rows:
            self.annotated.add(r["id"])
            body.append(f"  {r['line']}-{r['end_line']}  {self._short(r)}{self._fx(r)}  "
                        f"callers={r['callers']}")
        if any("?" in e for r in rows for e in r.get("effects", [])):
            body.append("  (? = possible, not certain)")
        out = head + "\n".join(body)
        self.annotation_chars += len(out)
        return out

    def _span_note(self, p: Path, start: int, end: int) -> str:
        rows = [r for r in self.spans(p) if r["line"] <= end and r["end_line"] >= start
                and r["id"] not in self.annotated]
        if not rows:
            return ""
        lines = []
        for r in rows:
            self.annotated.add(r["id"])
            lines.append(f"  {r['line']}  {r['id']}{self._fx(r)}  callers={r['callers']} "
                         f"callees={r['callees']}")
            rel = p.relative_to(self.ws).as_posix()
            outside = [c for c in r.get("sites", [])
                       if not (c["file"] == rel and start <= c["line"] <= end)][:3]
            for c in outside:
                lines.append(f"        called at {c['file']}:{c['line']}  `{c['code']}`")
        if any("?" in e for r in rows for e in r.get("effects", [])):
            lines.append("  (? = possible, not certain)")
        if self.no_effects:
            head = ("\n\n[fxmap: the functions in these lines. `called at` = where callers elsewhere use "
                    "it; `fxmap_show NODE` gives its callers and callees]\n")
        else:
            head = ("\n\n[fxmap: the functions in these lines. effects = what each can do through any "
                    "chain of calls; `called at` = where callers elsewhere use it; `fxmap_show NODE` with "
                    "`effect` gives one call chain with its call sites]\n")
        note = head + "\n".join(lines)
        note = cap(note, ANNOTATION_MAX)
        self.annotation_chars += len(note)
        return note

    def _enclosing(self, rel: str, line: int) -> str | None:
        if self._spans is None:
            self.spans(self.ws / "src" / "lib.rs")
        best = None
        for r in (self._spans or {}).get(rel, []):
            if r["line"] <= line <= r["end_line"] and (best is None or r["line"] >= best["line"]):
                best = r
        return self._short(best) if best else None

    def _annotate(self, p: Path, start: int, end: int) -> str:
        """Arm H: what `fxmap in` says about the functions defined in the lines just read, minus
        those already shown in this run. Empty when there are none (or fxmap fails)."""
        try:
            out = self._fxmap("in", p.relative_to(self.ws).as_posix(), str(start), str(end))
        except Exception:
            return ""
        rows = []
        for l in out.splitlines():
            parts = l.split()
            if len(parts) >= 2 and parts[0].startswith("l.") and parts[1] not in self.annotated:
                self.annotated.add(parts[1])
                rows.append(l)
        if not rows:
            return ""
        if any("?" in r.split("effects=", 1)[-1].split("}")[0] for r in rows):
            rows.append("  (? = possible, not certain)")
        note = ("\n\n[fxmap, from the call graph: the functions defined in these lines. effects = what each "
                "can do through any chain of calls; callers/callees within this crate]\n" + "\n".join(rows))
        note = cap(note, ANNOTATION_MAX)
        self.annotation_chars += len(note)
        return note

    def t_grep(self, pattern: str, path: str = ".", glob: str | None = None) -> str:
        try:
            rx = re.compile(pattern)
        except re.error as e:
            raise ToolError(f"bad regular expression: {e}")
        p = self._path(path)
        files = [p] if p.is_file() else sorted(_walk(p))
        out, n = [], 0
        for f in files:
            rel = f.relative_to(self.ws).as_posix()
            if glob and not (fnmatch.fnmatch(f.name, glob) or fnmatch.fnmatch(rel, glob)):
                continue
            try:
                data = f.read_bytes()
            except OSError:
                continue
            if b"\x00" in data[:8192]:
                continue
            for i, line in enumerate(data.decode("utf-8", errors="replace").splitlines(), 1):
                if rx.search(line):
                    n += 1
                    if n <= self.limits.grep:
                        where = self._enclosing(rel, i) if ARMS[self.arm].get("grep_context") and rel.endswith(".rs") else None
                        out.append(f"{rel}:{i}:{line[:300]}" + (f"   [in {where}]" if where else ""))
        text = "\n".join(out)
        self.bytes_read += len(text)
        if n > self.limits.grep:
            text += f"\n[{n - self.limits.grep} more matches not shown]"
        return text or "(no matches)"

    def t_edit(self, path: str, old_text: str, new_text: str) -> str:
        p = self._path(path)
        if not p.is_file():
            raise ToolError(f"`{path}` is not a file")
        s = p.read_text(encoding="utf-8")
        n = s.count(old_text)
        if n != 1:
            raise ToolError(f"old_text occurs {n} times in `{path}`; it must occur exactly once")
        p.write_text(s.replace(old_text, new_text), encoding="utf-8", newline="")
        self._spans = None
        return f"edited {path}"

    def t_write_file(self, path: str, content: str) -> str:
        p = self._path(path)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(content, encoding="utf-8", newline="")
        self._spans = None
        return f"wrote {path} ({len(content.splitlines())} lines)"

    def t_cargo(self, args: list) -> str:
        if not args or args[0] not in CARGO_SUBCOMMANDS:
            raise ToolError(f"allowed subcommands: {', '.join(sorted(CARGO_SUBCOMMANDS))}")
        if any(not isinstance(a, str) for a in args):
            raise ToolError("args must be strings")
        if any(a.startswith(("--manifest-path", "--target-dir", "--config", "-Z")) for a in args):
            raise ToolError("that option is not allowed")
        r = run_code([CARGO, *args], cwd=self.ws, env=cargo_env(self.target_dir), timeout=CARGO_TIMEOUT)
        out = (r.stdout + r.stderr).decode(errors="replace")
        return f"exit code {r.returncode}\n{cap(out, self.limits.cargo_out)}"

    # -- fxmap tools --
    def _fxmap(self, *args: str) -> str:
        r = run_fxmap(self.ws, *args, scip=self.scip, no_effects=self.no_effects)
        out = r.stdout.decode(errors="replace")
        if r.returncode not in (0, 1):
            err = "\n".join(l for l in r.stderr.decode(errors="replace").splitlines() if not l.startswith("fxmap: warning"))
            raise ToolError((err or out).strip()[:2000])
        return out

    def t_fxmap_tree(self, depth: int | None = None, all: bool = False, **kw) -> str:
        args = ["tree", "--from", kw.get("from") or "crate"]
        if depth is not None:
            args += ["--depth", str(depth)]
        if all:
            args.append("--all")
        return self._fxmap(*args)

    def t_fxmap_show(self, node: str, effect: str | None = None, full: bool = False) -> str:
        return self._fxmap("show", node, *(["--effect", effect] if effect else []), *(["--full"] if full else []))

    def t_fxmap_callers(self, node: str, depth: int | None = None) -> str:
        return self._fxmap("callers", node, *(["--depth", str(depth)] if depth is not None else []))

    def t_fxmap_path(self, to: str, **kw) -> str:
        return self._fxmap("path", kw["from"], to)


@functools.lru_cache(maxsize=None)
def _has_scip_rev() -> bool:
    """Whether the fxmap build in use takes `--scip-rev` (older builds, used by runs started
    before it, do not)."""
    try:
        return "--scip-rev" in subprocess.run([str(FXMAP)], capture_output=True, text=True, timeout=30).stdout
    except OSError:
        return False


def run_fxmap(ws: Path, *args: str, scip: Path | None = None, no_effects: bool = False):
    """`scip`: a rust-analyzer index of the task's parent commit, for exact call resolution.
    `no_effects`: fxmap as a navigation tool only (arm N)."""
    env = {"PATH": "/usr/bin:/bin", "HOME": f"/home/{RUN_AS}"} if RUN_AS and os.name != "nt" else None
    if no_effects:
        env = {**(env if env is not None else cargo_env(TARGETS / "target-misc") if WIN_AGENT else os.environ),
               "FXMAP_NO_EFFECTS": "1"}
    # The index is of the workspace's one commit (HEAD); `--scip-rev HEAD` makes fxmap look the
    # lines of files the agent edited up where they were then (via `git diff`), instead of
    # reading a stale index at shifted lines. fxmap needs git for that, and the workspace's
    # repository belongs to the harness user, so git must be told it is safe.
    index = ["--scip", str(scip)] + (["--scip-rev", "HEAD"] if _has_scip_rev() else []) if scip else []
    if scip and _has_scip_rev():
        base = env if env is not None else cargo_env(TARGETS / "target-misc") if WIN_AGENT else dict(os.environ)
        path = base.get("PATH", "")
        if GIT_CMD and str(GIT_CMD) not in path:
            path = os.pathsep.join([path, str(GIT_CMD)])
        env = {**base, "PATH": path, "GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "safe.directory",
               "GIT_CONFIG_VALUE_0": "*"}
    return run_code([str(FXMAP), "--root", str(ws), *index, *args], cwd=ws, env=env, timeout=120)


def _walk(root: Path):
    for d, dirs, files in os.walk(root):
        dirs[:] = sorted(x for x in dirs if x not in (".git", "target"))
        for f in files:
            yield Path(d) / f


def preload_text(ws: Path, arm: str, scip: Path | None = None) -> str | None:
    """The context an arm gets in its system prompt before the first turn."""
    kind = ARMS[arm]["preload"]
    if kind == "fxmap_tree":
        r = run_fxmap(ws, "tree", scip=scip)
        return ("## Crate map (`fxmap tree`, computed from the code at the start of the task)\n\n"
                "```\n" + r.stdout.decode(errors="replace").rstrip() + "\n```")
    if kind == "source":
        parts = []
        for f in sorted((ws / "src").rglob("*.rs")):
            rel = f.relative_to(ws).as_posix()
            parts.append(f"### {rel}\n```rust\n{f.read_text(encoding='utf-8', errors='replace').rstrip()}\n```")
        return "## Source of `src/` at the start of the task\n\n" + "\n\n".join(parts)
    return None
