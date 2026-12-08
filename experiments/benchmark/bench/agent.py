"""One run: a task, an arm, a sample index and a model. The loop is the same for every arm.

History is append-only: assistant content goes back unchanged (thinking blocks included), and
there is no context editing or compaction, so context strategy is a property of the arm.
"""
from __future__ import annotations

import json
import shutil
import time
from dataclasses import asdict
from pathlib import Path

from .common import (CARGO, WORK, cargo_env, kill_agent_processes, load_json, make_workspace, rmtree,
                     run_code, save_json)
from .grade import agent_patch, grade
from .models import ContextLimit, Usage, cost
from .tools import ARMS, Toolbox, arm_tools, preload_text

SYSTEM = """\
You are a software engineer working in a checkout of the `just` command runner, a Rust project. \
The repository root is your working directory; use the tools to explore it, edit files and run \
cargo. Implement the change the user describes so that the acceptance tests pass without \
breaking other tests. You work alone: nobody will answer questions. When the change is \
complete, reply with a short summary and stop calling tools."""

SYSTEM_QUESTION = """\
You are a software engineer working in a checkout of {project}, a Rust project. \
The repository root is your working directory; use the tools to explore it (you may also run \
cargo). Answer the user's question about the code accurately. You work alone: nobody will \
answer questions. When you are done, reply with your answer in the requested format and stop \
calling tools."""

BUDGET = {"max_turns": 80, "max_input_tokens": 3_000_000, "max_seconds": 45 * 60}


def grade_answer(task: dict, text: str) -> dict:
    """Question tasks: the last ```json block of the final reply, scored item by item."""
    import re
    expected = task["answers"]
    blocks = re.findall(r"```(?:json)?\s*(\{.*?\})\s*```", text, re.S)
    try:
        given = json.loads(blocks[-1]) if blocks else None
    except json.JSONDecodeError:
        given = None
    if not isinstance(given, dict):
        return {"resolved": False, "score": 0.0, "answers": None, "wrong": sorted(expected),
                "grade_error": "no parsable JSON answer"}
    given = {k.strip().strip("`"): v for k, v in given.items()}
    wrong = sorted(k for k, v in expected.items() if given.get(k) is not v)
    return {"resolved": not wrong, "score": round(1 - len(wrong) / len(expected), 3), "answers": given,
            "wrong": wrong, "grade_error": None}


MAX_FILES = 5


def grade_files(task: dict, text: str) -> dict:
    """Localization tasks: the last ```json block names the files to change, {"files": [...]}, most
    likely first. Only the first MAX_FILES count. Solved when every gold source file is among them;
    the run's gold_recall/gold_precision measure the rest."""
    import re
    blocks = re.findall(r"```(?:json)?\s*(\{.*?\})\s*```", text, re.S)
    try:
        given = json.loads(blocks[-1]) if blocks else None
    except json.JSONDecodeError:
        given = None
    files = given.get("files") if isinstance(given, dict) else None
    if not isinstance(files, list):
        return {"resolved": False, "changed": [], "grade_error": "no parsable JSON file list"}
    named = []
    for f in files[:MAX_FILES]:
        f = str(f).strip().strip("`").replace("\\", "/").removeprefix("./")
        if f not in named:
            named.append(f)
    return {"resolved": set(task["src_files"]) <= set(named), "changed": named, "grade_error": None}


def run_one(task_id: str, arm: str, sample: int, make_model, out_dir: Path, worker: int = 0,
            budget: dict | None = None, keep_workspace: bool = False) -> dict:
    """`make_model(ws, task_dir, arm)` returns the model for this run (scripted models need the
    workspace; API models ignore it)."""
    budget = {**BUDGET, **(budget or {})}
    task_dir = Path(__file__).resolve().parent.parent / "tasks" / task_id
    task = load_json(task_dir / "task.json")
    run_id = f"{task_id}.{arm}.{sample}"
    kill_agent_processes()
    ws = make_workspace(task["parent"], WORK / f"ws-{worker}", task["repo"].split("/")[-1])
    if (task_dir / "lod.toml").exists():
        # Project effect rules for lod (e.g. which helper-crate calls start a process). Every arm
        # gets the file so the workspaces only differ in the tools.
        shutil.copyfile(task_dir / "lod.toml", ws / "lod.toml")
    # A rust-analyzer index of the parent commit (made with `python -m bench scip`), under WORK.
    scip = WORK / task["scip"] if task.get("scip") else None
    if scip and not scip.exists():
        raise EnvironmentError(f"{task_id}: index {scip} is missing")
    target = WORK / f"target-{worker}"
    question = task.get("kind") in ("question", "localize")   # answered in text, nothing to build
    # The untouched checkout must build before the model sees it. If it does not, the environment
    # is broken (most often dependencies missing from the offline cache: run `prefetch`); grading
    # would score that as an unresolved run with every test failing, so stop instead and record
    # nothing. The build also warms the target dir, so the agent's first cargo call is not slower.
    pre_build = None if question else run_code(
        [CARGO, "test", "--test", "integration", "--no-run", "--quiet"], cwd=ws, env=cargo_env(target), timeout=1800)
    if pre_build is not None and pre_build.returncode != 0:
        raise EnvironmentError(f"{task_id}: the task's parent does not build, so the environment is "
                               f"broken (try `python -m bench prefetch`):\n"
                               + pre_build.stderr.decode(errors="replace")[-2000:])
    box = Toolbox(ws, arm, target, scip)
    model = make_model(ws, task_dir, arm)

    pre = preload_text(ws, arm, scip)
    system = (SYSTEM_QUESTION.format(project=task.get("project", "the `just` command runner"))
              if question else SYSTEM) +("\n\n" + pre if pre else "")
    tools = arm_tools(arm, scip is not None)
    statement = (task_dir / "statement.md").read_text(encoding="utf-8")
    messages: list = [{"role": "user", "content": statement}]

    log_path = out_dir / "transcripts" / f"{run_id}.jsonl"
    log_path.parent.mkdir(parents=True, exist_ok=True)
    log = log_path.open("w", encoding="utf-8", newline="\n")
    log.write(json.dumps({"kind": "start", "run": run_id, "model": model.model, "arm": arm,
                          "system_chars": len(system), "preload_chars": len(pre or ""),
                          "tools": [t["name"] for t in tools], "budget": budget}) + "\n")

    total = Usage()
    calls: dict[str, int] = {}
    read_files: list[str] = []
    first_gold_read = None
    gold = set(task["src_files"])
    t0 = time.time()
    outcome = "turn_limit"
    turn = None
    turns = 0
    for turns in range(1, budget["max_turns"] + 1):
        if total.total_input() > budget["max_input_tokens"]:
            outcome = "token_limit"
            break
        if time.time() - t0 > budget["max_seconds"]:
            outcome = "time_limit"
            break
        tt = time.time()
        try:
            turn = model.turn(system, tools, messages)
        except ContextLimit as e:
            # a local model's context window is full; the history is never compacted
            log.write(json.dumps({"kind": "context_limit", "turn": turns, "error": str(e)}) + "\n")
            outcome = "context_limit"
            break
        total.add(turn.usage)
        messages.append({"role": "assistant", "content": turn.content})
        entry = {"kind": "turn", "turn": turns, "seconds": round(time.time() - tt, 2),
                 "stop_reason": turn.stop_reason, "usage": asdict(turn.usage), "blocks": turn.blocks,
                 "raw": turn.raw}
        uses = [b for b in turn.blocks if b.get("type") == "tool_use"]
        if turn.stop_reason == "refusal":
            log.write(json.dumps(entry, default=str) + "\n")
            outcome = "refusal"
            break
        if turn.stop_reason == "end_turn" and not uses:
            log.write(json.dumps(entry, default=str) + "\n")
            outcome = "finished"
            break
        if turn.stop_reason == "pause_turn":
            log.write(json.dumps(entry, default=str) + "\n")
            continue
        results = []
        for b in uses:
            name, inp = b["name"], b.get("input")
            calls[name] = calls.get(name, 0) + 1
            if turn.stop_reason == "max_tokens":
                text, err = "error: your output hit the token limit, so this call was not run", True
            else:
                text, err = box.call(name, inp)
            if name == "read_file" and not err:
                p = inp["path"].replace("\\", "/").removeprefix("./")
                read_files.append(p)
                if first_gold_read is None and p in gold:
                    first_gold_read = turns
            results.append({"type": "tool_result", "tool_use_id": b["id"], "content": text, **({"is_error": True} if err else {})})
        entry["tool_results"] = [{"id": r["tool_use_id"], "is_error": r.get("is_error", False),
                                  "chars": len(r["content"]), "content": r["content"]} for r in results]
        log.write(json.dumps(entry, default=str) + "\n")
        if not results:
            # max_tokens without a tool call: let the model continue
            messages.append({"role": "user", "content": "(Your previous reply hit the output limit. Continue.)"})
        else:
            messages.append({"role": "user", "content": results})
    agent_seconds = time.time() - t0

    patch = agent_patch(ws)
    (out_dir / "patches").mkdir(parents=True, exist_ok=True)
    (out_dir / "patches" / f"{run_id}.patch").write_text(patch, encoding="utf-8", newline="\n")
    if question:
        final = "".join(b.get("text", "") for b in turn.blocks if b.get("type") == "text") if turn else ""
        g = {**(grade_files(task, final) if task["kind"] == "localize" else
                {**grade_answer(task, final), "changed": []}), "grade_seconds": 0}
    else:
        g = grade(ws, task_dir, target)
    edited_src = {f for f in g.get("changed", []) if not f.startswith("tests/")}
    hit = edited_src & gold
    result = {
        "run": run_id, "task": task_id, "arm": arm, "sample": sample, "model": model.model,
        "effort": getattr(model, "effort", None), "context_tokens": getattr(model, "context_tokens", None),
        "stratum": task["stratum"],
        "outcome": outcome, "resolved": g["resolved"], "built": g.get("built"),
        "f2p_passed": g.get("f2p_passed"), "f2p_total": g.get("f2p_total"), "p2p_failed": g.get("p2p_failed"),
        "p2p_failed_names": g.get("p2p_failed_names", []),
        "turns": turns, "tool_calls": calls,
        "usage": asdict(total), "cost_usd": round(cost(model.model, total), 4),
        "agent_seconds": round(agent_seconds), "grade_seconds": g.get("grade_seconds"),
        "preload_chars": len(pre or ""), "source_chars_read": box.bytes_read,
        "files_read": sorted(set(read_files)), "files_edited": sorted(edited_src),
        "gold_recall": round(len(hit) / len(gold), 3) if gold else None,
        "gold_precision": round(len(hit) / len(edited_src), 3) if edited_src else None,
        "first_gold_read_turn": first_gold_read,
        "grade_error": g.get("grade_error"),
    }
    if task.get("kind") == "question":
        result.update(score=g["score"], answers=g["answers"], wrong=g["wrong"])
    log.write(json.dumps({"kind": "result", **result}) + "\n")
    log.close()
    with (out_dir / "results.jsonl").open("a", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(result) + "\n")
    if not keep_workspace:
        rmtree(ws)
    return result
