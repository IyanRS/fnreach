"""Claude Code PostToolUse hook: after a Read of a Rust file, add what fnreach knows about the
functions defined in the lines read (effects through any chain of calls, callers, callees).

The agent gets fnreach's non-local facts with the code it is already looking at, without having to
call a tool. Each function is shown once per session. Anything that goes wrong is silent: the
hook never blocks a read.

Install (in .claude/settings.json of the project):

    {"hooks": {"PostToolUse": [{"matcher": "Read", "hooks": [
        {"type": "command", "command": "python fnreach/hooks/claude_read.py"}]}]}}

Environment:
    FNREACH_BIN   the fnreach executable (default: `fnreach` on PATH, then target/release/fnreach[.exe] here)
    FNREACH_SCIP  a rust-analyzer SCIP index of the crate (`rust-analyzer scip DIR`) for exact
              calls; default: index.scip in the crate root, if there is one
"""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

MAX_CHARS = 1500


def find_fnreach() -> str | None:
    if os.environ.get("FNREACH_BIN"):
        return os.environ["FNREACH_BIN"]
    if shutil.which("fnreach"):
        return "fnreach"
    here = Path(__file__).resolve().parents[2] / "target" / "release"
    for name in ("fnreach.exe", "fnreach"):
        if (here / name).exists():
            return str(here / name)
    return None


def crate_root(file: Path) -> Path | None:
    """The nearest directory above `file` with a Cargo.toml and `file` under its src/."""
    for d in file.parents:
        if (d / "Cargo.toml").exists() and (d / "src").is_dir():
            return d if (d / "src") in file.parents else None
    return None


def main() -> None:
    event = json.load(sys.stdin)
    if event.get("tool_name") != "Read":
        return
    inp = event.get("tool_input") or {}
    file = Path(inp.get("file_path") or "")
    if file.suffix != ".rs" or not file.is_file():
        return
    root, fnreach = crate_root(file.resolve()), find_fnreach()
    if not root or not fnreach:
        return
    start = int(inp.get("offset") or 1)
    end = start + int(inp.get("limit") or 2000) - 1
    scip = os.environ.get("FNREACH_SCIP") or (str(root / "index.scip") if (root / "index.scip").exists() else None)
    cmd = [fnreach, "--root", str(root), *(["--scip", scip] if scip else []),
           "in", file.resolve().relative_to(root).as_posix(), str(start), str(end)]
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=30)
    except (OSError, subprocess.TimeoutExpired):
        return
    if r.returncode not in (0, 1):
        return

    # Show each function once per session.
    seen_file = Path(tempfile.gettempdir()) / f"fnreach-hook-{event.get('session_id', 'none')}.json"
    try:
        seen = set(json.loads(seen_file.read_text()))
    except (OSError, ValueError):
        seen = set()
    rows, keep = [], False
    for line in r.stdout.splitlines():
        parts = line.split()
        if len(parts) >= 2 and parts[0].startswith("l."):
            keep = parts[1] not in seen
            if keep:
                seen.add(parts[1])
                rows.append(line)
        elif keep and parts[:2] == ["called", "at"]:   # call sites of the function above
            rows.append(line)
    if not any(row.lstrip().startswith("l.") for row in rows):
        return
    try:
        seen_file.write_text(json.dumps(sorted(seen)))
    except OSError:
        pass
    if any("?" in row.split("effects=", 1)[-1].split("}")[0] for row in rows if "effects=" in row):
        rows.append("  (? = possible, not certain)")
    note = ("fnreach (call graph of the crate): the functions in the lines just read. effects = what "
            "each can do through any chain of calls; callers/callees within the crate; `called at` = "
            "where callers elsewhere use it. "
            "`fnreach show NODE --effect NAME` gives one call chain with its call sites.\n" + "\n".join(rows))
    if len(note) > MAX_CHARS:
        note = note[:MAX_CHARS] + "\n  ..."
    print(json.dumps({"hookSpecificOutput": {"hookEventName": "PostToolUse", "additionalContext": note}}))


if __name__ == "__main__":
    try:
        main()
    except Exception:
        pass
