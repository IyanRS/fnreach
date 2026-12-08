"""The agent's tools, per arm, and their sandboxed implementations.

Every path is relative to the workspace root and may not leave it. Outputs are capped the same
way in every arm. The lod tools re-analyze the working tree on every call, so they see the
agent's own edits.
"""
from __future__ import annotations

import fnmatch
import os
import re
import subprocess
from pathlib import Path

from .common import CARGO, LOD, RUN_AS, cargo_env, run_code

MAX_OUT = 30_000          # characters of any tool result
MAX_READ_LINES = 800
MAX_GREP = 200
CARGO_TIMEOUT = 600
CARGO_SUBCOMMANDS = {"build", "check", "test", "fmt", "clippy"}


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

LOD_TOOLS = [
    {"name": "lod_tree", "description": (
        "Show the crate as a tree of modules with derived summaries: each module's public items "
        "(one-line signatures), its effects (fs, stdout, process, env, panic, ...: what it or "
        "anything it calls can do) and the error types it returns. Computed from the current code. "
        "Use `from` to zoom into a module and `depth` to limit how far down it goes."),
     "input_schema": _s("", **{"from": _p("string", "Module path to start from, e.g. `crate` or `crate::parser`. Default `crate`.", True)},
                        depth=_p("integer", "How many levels below `from` to show. Default: all.", True),
                        all=_p("boolean", "Also show private functions. Default false.", True))},
    {"name": "lod_show", "description": (
        "Show one module or function in detail: signature, file and line, effects with the call "
        "chain that causes each, error types, callers and callees."),
     "input_schema": _s("", node=_p("string", "Path like `crate::parser` or `crate::parser::Parser::parse_recipe`."))},
    {"name": "lod_callers", "description": (
        "Who calls a function, as a tree upward with the file and line of each call, then every "
        "function that reaches it through any chain of calls, counted by module, and the public "
        "functions among them: what a change to it can affect. For a module: the calls into it "
        "from outside it."),
     "input_schema": _s("", node=_p("string", "Function or module path; a unique tail such as `Parser::parse_recipe` is enough."),
                        depth=_p("integer", "Levels of the upward tree. Default 3.", True))},
    {"name": "lod_path", "description": (
        "A shortest chain of calls from one function to another, with the file and line of each "
        "call: how `from` ends up running `to`. Either end may be a module (any function in it)."),
     "input_schema": _s("", **{"from": _p("string", "Function or module the chain starts at.")},
                        to=_p("string", "Function or module the chain ends at."))},
]

EXACT_NOTE = (" Calls are resolved by rust-analyzer with type information (not by name), so callers, "
              "callees and the call chains behind effects are exact for this platform.")


def arm_tools(arm: str, exact: bool) -> list[dict]:
    """The arm's tools; with an index, the lod tools say their call graph is exact."""
    if not exact:
        return ARMS[arm]["tools"]
    return [{**t, "description": t["description"] + EXACT_NOTE} if t["name"].startswith("lod_") else t
            for t in ARMS[arm]["tools"]]


ARMS = {
    "A": {"tools": BASE_TOOLS, "preload": None},
    "B": {"tools": BASE_TOOLS + LOD_TOOLS, "preload": None},
    "C": {"tools": BASE_TOOLS + LOD_TOOLS, "preload": "lod_tree"},
    "R": {"tools": BASE_TOOLS, "preload": "source"},
}


def cap(s: str, n: int = MAX_OUT) -> str:
    if len(s) <= n:
        return s
    return s[: n // 3] + f"\n... [{len(s) - n} characters omitted] ...\n" + s[-(2 * n) // 3:]


class ToolError(Exception):
    pass


class Toolbox:
    def __init__(self, ws: Path, arm: str, target_dir: Path, scip: Path | None = None):
        self.ws = ws.resolve()
        self.arm = arm
        self.target_dir = target_dir
        self.scip = scip
        self.names = {t["name"] for t in ARMS[arm]["tools"]}
        self.schemas = {t["name"]: t["input_schema"] for t in ARMS[arm]["tools"]}
        self.bytes_read = 0        # source text returned by read_file / grep (navigation cost)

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
            return cap(getattr(self, "t_" + name)(**inp)), False
        except ToolError as e:
            return f"error: {e}", True
        except subprocess.TimeoutExpired:
            return "error: command timed out", True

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
        start = max(1, start_line)
        end = min(len(lines), end_line if end_line is not None else start + MAX_READ_LINES - 1, start + MAX_READ_LINES - 1)
        body = "\n".join(f"{i:>5}  {lines[i - 1]}" for i in range(start, end + 1))
        self.bytes_read += len(body)
        more = f"\n[lines {start}-{end} of {len(lines)}]" if end < len(lines) or start > 1 else ""
        return (body or "(empty file)") + more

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
                    if n <= MAX_GREP:
                        out.append(f"{rel}:{i}:{line[:300]}")
        text = "\n".join(out)
        self.bytes_read += len(text)
        if n > MAX_GREP:
            text += f"\n[{n - MAX_GREP} more matches not shown]"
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
        return f"edited {path}"

    def t_write_file(self, path: str, content: str) -> str:
        p = self._path(path)
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(content, encoding="utf-8", newline="")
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
        return f"exit code {r.returncode}\n{cap(out, 20_000)}"

    # -- lod tools --
    def _lod(self, *args: str) -> str:
        r = run_lod(self.ws, *args, scip=self.scip)
        out = r.stdout.decode(errors="replace")
        if r.returncode not in (0, 1):
            err = "\n".join(l for l in r.stderr.decode(errors="replace").splitlines() if not l.startswith("lod: warning"))
            raise ToolError((err or out).strip()[:2000])
        return out

    def t_lod_tree(self, depth: int | None = None, all: bool = False, **kw) -> str:
        args = ["tree", "--from", kw.get("from") or "crate"]
        if depth is not None:
            args += ["--depth", str(depth)]
        if all:
            args.append("--all")
        return self._lod(*args)

    def t_lod_show(self, node: str) -> str:
        return self._lod("show", node)

    def t_lod_callers(self, node: str, depth: int | None = None) -> str:
        return self._lod("callers", node, *(["--depth", str(depth)] if depth is not None else []))

    def t_lod_path(self, to: str, **kw) -> str:
        return self._lod("path", kw["from"], to)


def run_lod(ws: Path, *args: str, scip: Path | None = None):
    """`scip`: a rust-analyzer index of the task's parent commit, for exact call resolution."""
    env = {"PATH": "/usr/bin:/bin", "HOME": f"/home/{RUN_AS}"} if RUN_AS and os.name != "nt" else None
    index = ["--scip", str(scip)] if scip else []
    return run_code([str(LOD), "--root", str(ws), *index, *args], cwd=ws, env=env, timeout=120)


def _walk(root: Path):
    for d, dirs, files in os.walk(root):
        dirs[:] = sorted(x for x in dirs if x not in (".git", "target"))
        for f in files:
            yield Path(d) / f


def preload_text(ws: Path, arm: str, scip: Path | None = None) -> str | None:
    """The context an arm gets in its system prompt before the first turn."""
    kind = ARMS[arm]["preload"]
    if kind == "lod_tree":
        r = run_lod(ws, "tree", scip=scip)
        return ("## Crate map (`lod tree`, computed from the code at the start of the task)\n\n"
                "```\n" + r.stdout.decode(errors="replace").rstrip() + "\n```")
    if kind == "source":
        parts = []
        for f in sorted((ws / "src").rglob("*.rs")):
            rel = f.relative_to(ws).as_posix()
            parts.append(f"### {rel}\n```rust\n{f.read_text(encoding='utf-8', errors='replace').rstrip()}\n```")
        return "## Source of `src/` at the start of the task\n\n" + "\n\n".join(parts)
    return None
