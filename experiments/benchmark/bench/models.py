"""Model backends behind one interface: `turn(system, tools, messages) -> Turn`.

`AnthropicModel` calls the Messages API. `ScriptedModel` replays a fixed plan of tool calls so the
loop, the tools, logging and grading can be tested without spending tokens.
"""
from __future__ import annotations

import json
from dataclasses import dataclass, field
from pathlib import Path

# USD per million tokens: (input, output, cache read). Cache writes (5-minute TTL) cost 1.25x input.
# Prices as published when this was written; results also keep raw token counts.
PRICES = {
    "claude-opus-5-5": (4.00, 20.00, 0.20),
    "claude-sonnet-5-5": (2.00, 10.00, 0.10),
    "claude-haiku-5-5": (0.10, 0.50, 0.01),     # prompts up to 100k tokens; see cost()
    "scripted": (0.0, 0.0, 0.0),
}
CACHE_WRITE_MULT = 1.25


@dataclass
class Usage:
    input: int = 0            # uncached input
    cache_write: int = 0
    cache_read: int = 0
    output: int = 0           # includes thinking

    def total_input(self) -> int:
        return self.input + self.cache_write + self.cache_read

    def add(self, o: "Usage") -> None:
        self.input += o.input
        self.cache_write += o.cache_write
        self.cache_read += o.cache_read
        self.output += o.output


def cost(model: str, u: Usage) -> float:
    pin, pout, pread = PRICES[model]
    if model == "claude-haiku-5-5" and u.total_input() > 100_000:
        pin, pout, pread = 0.50, 2.50, 0.05
    return (u.input * pin + u.cache_write * pin * CACHE_WRITE_MULT + u.cache_read * pread + u.output * pout) / 1e6


@dataclass
class Turn:
    content: list                  # what goes back into the history unchanged (SDK blocks or dicts)
    blocks: list[dict]             # the same content as plain dicts, for logic and logs
    stop_reason: str
    usage: Usage
    raw: dict = field(default_factory=dict)


class AnthropicModel:
    def __init__(self, model: str = "claude-opus-5-5", effort: str = "high", max_tokens: int = 64000):
        import anthropic
        self.client = anthropic.Anthropic()
        self.model, self.effort, self.max_tokens = model, effort, max_tokens

    def turn(self, system: str, tools: list[dict], messages: list) -> Turn:
        # Streaming because max_tokens is large. Tool inputs are NOT streamed eagerly: with
        # eager_input_streaming the API skips validating them, and Sonnet 5.5 produced malformed
        # JSON (`"start_line": 1, 60`) twice in the pilot, once on all 4 retries. Buffered,
        # the API validates the input. No server-side fallbacks: a different model would
        # contaminate the arm, so a refusal ends the run instead.
        # The SDK retries failed connections, but not a stream that drops after it started
        # (e.g. WinError 10054); nothing has run yet at that point, so sending it again is safe.
        import time
        import anthropic
        for attempt in range(4):
            try:
                with self.client.messages.stream(
                    model=self.model,
                    max_tokens=self.max_tokens,
                    system=system,
                    tools=tools,
                    messages=messages,
                    output_config={"effort": self.effort},
                    cache_control={"type": "ephemeral"},
                ) as stream:
                    msg = stream.get_final_message()
                break
            except anthropic.APIConnectionError:
                if attempt == 3:
                    raise
                time.sleep(10 * (attempt + 1))
            except ValueError as e:
                # Kept as a safety net: the SDK's accumulator raises on malformed tool JSON and
                # the message is lost, so ask again.
                if "Unable to parse tool parameter JSON" not in str(e) or attempt == 3:
                    raise
                self.retries_bad_json = getattr(self, "retries_bad_json", 0) + 1
        u = msg.usage
        usage = Usage(u.input_tokens or 0, u.cache_creation_input_tokens or 0,
                      u.cache_read_input_tokens or 0, u.output_tokens or 0)
        blocks = [b.model_dump(exclude_none=True) for b in msg.content]
        raw = {"id": msg.id, "model": msg.model, "stop_reason": msg.stop_reason,
               "stop_details": msg.stop_details.model_dump() if getattr(msg, "stop_details", None) else None}
        return Turn(msg.content, blocks, msg.stop_reason, usage, raw)


class ScriptedModel:
    """Replays `steps`: each step is a list of (tool name, input) calls, or a final text."""
    model = "scripted"

    def __init__(self, steps: list):
        self.steps = list(steps)
        self.i = 0

    def turn(self, system: str, tools: list[dict], messages: list) -> Turn:
        step = self.steps[self.i] if self.i < len(self.steps) else "done"
        self.i += 1
        # a stand-in for tokens, so the accounting path is exercised: ~4 chars per token
        size = (len(system) + len(json.dumps(tools)) + len(json.dumps(messages, default=str))) // 4
        if isinstance(step, str):
            blocks = [{"type": "text", "text": step}]
            return Turn(blocks, blocks, "end_turn", Usage(0, 0, size, len(step) // 4))
        blocks = [{"type": "tool_use", "id": f"toolu_{self.i:03d}_{k}", "name": n, "input": inp}
                  for k, (n, inp) in enumerate(step)]
        return Turn(blocks, blocks, "tool_use", Usage(0, 0, size, len(json.dumps(step)) // 4))


def oracle_steps(task_dir: Path, ws: Path, arm: str) -> list:
    """A scripted agent that navigates a little, then writes the gold files and builds.
    Expected outcome: resolved. Used to test the harness end to end."""
    import tempfile
    from .common import apply_patch, git
    gold = (task_dir / "gold.patch").read_text(encoding="utf-8")
    task = json.loads((task_dir / "task.json").read_text(encoding="utf-8"))
    changed = [l[6:] for l in gold.splitlines() if l.startswith("+++ b/")]
    with tempfile.TemporaryDirectory() as tmp:
        t = Path(tmp)
        git("init", "-q", cwd=t)
        # copy only the files the patch touches, then apply it there
        for f in changed:
            src = ws / f
            if src.exists():
                (t / f).parent.mkdir(parents=True, exist_ok=True)
                (t / f).write_bytes(src.read_bytes())
        apply_patch(t, gold)
        after = {f: (t / f).read_text(encoding="utf-8") for f in changed if (t / f).exists()}
    steps: list = [[("list_dir", {"path": "src"})],
                   [("grep", {"pattern": task["title"].split()[0], "path": "src", "glob": "*.rs"})]]
    if arm in ("B", "C"):
        steps.append([("lod_tree", {"depth": 1}), ("lod_show", {"node": "crate"})])
    steps.append([("read_file", {"path": f, "end_line": 40}) for f in changed if (ws / f).exists()])
    steps.append([("write_file", {"path": f, "content": c}) for f, c in after.items()])
    steps.append([("cargo", {"args": ["build"]})])
    steps.append("Applied the change.")
    return steps


def noop_steps() -> list:
    return [[("list_dir", {"path": "."})], "Nothing to do."]
