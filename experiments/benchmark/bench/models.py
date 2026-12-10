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
    if model.startswith("local:"):     # served on this machine: tokens are recorded, dollars are 0
        return 0.0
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


class ContextLimit(Exception):
    """The request no longer fits the model's context window. The run ends there: the harness
    keeps history append-only (no compaction), so running out of context is part of the result."""


class LocalModel:
    """A model served locally through an OpenAI-compatible chat API (LM Studio, llama.cpp's
    `llama-server`, Ollama). `--model local:<id>` picks it; the id is what the server calls the
    loaded model. The server is at `BENCH_LOCAL_URL` (default LM Studio's
    http://127.0.0.1:1234/v1).

    History stays in the Messages API's shape, as for `AnthropicModel`, and is converted on every
    request. Reasoning is logged as a thinking block but not sent back, as the chat templates of
    open reasoning models drop it from earlier turns anyway. Tokens are counted from the server's
    `usage`; the cost is 0."""

    def __init__(self, model: str, max_tokens: int = 8192):
        import os
        self.model = model                         # "local:<id>", as recorded in results
        self.server_model = model.removeprefix("local:")
        self.url = os.environ.get("BENCH_LOCAL_URL", "http://127.0.0.1:1234/v1").rstrip("/")
        self.max_tokens = max_tokens
        self.effort = None
        self.context_tokens = self._context_length()
        self.last_prompt = 0      # prompt tokens of the previous request of this conversation

    def _context_length(self) -> int | None:
        """The loaded context length, if the server says (LM Studio's REST API does)."""
        import urllib.request
        base = self.url.removesuffix("/v1")
        try:
            with urllib.request.urlopen(f"{base}/api/v0/models/{self.server_model}", timeout=10) as r:
                info = json.loads(r.read())
            return info.get("loaded_context_length") or info.get("max_context_length")
        except Exception:
            return None

    @staticmethod
    def convert(system: str, tools: list[dict], messages: list) -> tuple[list[dict], list[dict]]:
        """Messages API history and tools -> OpenAI chat messages and tools."""
        out: list[dict] = [{"role": "system", "content": system}]
        for m in messages:
            content = m["content"]
            if isinstance(content, str):
                out.append({"role": m["role"], "content": content})
                continue
            blocks = [b if isinstance(b, dict) else b.model_dump() for b in content]
            if m["role"] == "assistant":
                text = "".join(b.get("text", "") for b in blocks if b.get("type") == "text")
                calls = [{"id": b["id"], "type": "function",
                          "function": {"name": b["name"],
                                       "arguments": b["input"] if isinstance(b["input"], str)
                                       else json.dumps(b["input"])}}
                         for b in blocks if b.get("type") == "tool_use"]
                out.append({"role": "assistant", "content": text, **({"tool_calls": calls} if calls else {})})
            else:
                for b in blocks:
                    if b.get("type") == "tool_result":
                        out.append({"role": "tool", "tool_call_id": b["tool_use_id"], "content": b["content"]})
                    elif b.get("type") == "text":
                        out.append({"role": "user", "content": b["text"]})
        fns = [{"type": "function", "function": {"name": t["name"], "description": t["description"],
                                                 "parameters": t["input_schema"]}} for t in tools]
        return out, fns

    def turn(self, system: str, tools: list[dict], messages: list) -> Turn:
        import re
        import time
        import urllib.error
        import urllib.request
        msgs, fns = self.convert(system, tools, messages)
        body = json.dumps({"model": self.server_model, "messages": msgs, "tools": fns,
                           "max_tokens": self.max_tokens}).encode()
        req = urllib.request.Request(f"{self.url}/chat/completions", data=body,
                                     headers={"Content-Type": "application/json"})
        for attempt in range(4):
            try:
                with urllib.request.urlopen(req, timeout=1800) as r:
                    d = json.loads(r.read())
                break
            except urllib.error.HTTPError as e:
                text = e.read().decode(errors="replace")
                if re.search(r"context|too long|exceed|n_ctx|overflow", text, re.I):
                    raise ContextLimit(text[:500]) from e
                # LM Studio reports a crashed engine as a 400; it restarts it, so try again.
                crashed = "Engine protocol" in text or "Channel Error" in text
                if (e.code < 500 and not crashed) or attempt == 3:
                    raise RuntimeError(f"local model server: HTTP {e.code}: {text[:500]}") from e
                if crashed:
                    time.sleep(30)
            except urllib.error.URLError:
                if attempt == 3:
                    raise
            time.sleep(5 * (attempt + 1))
        if "error" in d and "choices" not in d:   # some servers report errors with status 200
            err = json.dumps(d["error"])
            if re.search(r"context|too long|exceed|n_ctx|overflow", err, re.I):
                raise ContextLimit(err[:500])
            raise RuntimeError(f"local model server: {err[:500]}")
        # The history only grows, so the prompt can only grow. If it shrank, the server dropped
        # part of the conversation to make it fit (LM Studio does that instead of failing, on
        # some requests), and the reply was made without it: end the run here, like an overflow.
        prompt = (d.get("usage") or {}).get("prompt_tokens") or 0
        if len(messages) == 1:
            self.last_prompt = 0          # a new run
        # Allow a small dip: chat templates render the latest turn slightly differently (seen:
        # 7 tokens). The truncations seen cut thousands (31,800 -> 16,334).
        # A turn sent without tools (the forced answer) drops the tool definitions, so its prompt
        # is legitimately shorter: no check then.
        if tools and prompt and prompt < self.last_prompt - max(256, self.last_prompt // 50):
            raise ContextLimit(f"the server truncated the conversation: the prompt was {prompt} "
                               f"tokens after {self.last_prompt}")
        self.last_prompt = max(self.last_prompt, prompt)
        choice = d["choices"][0]
        msg = choice["message"]
        text = msg.get("content") or ""
        reasoning = msg.get("reasoning_content") or msg.get("reasoning") or ""
        m = re.match(r"\s*<think>(.*?)</think>\s*", text, re.S)   # reasoning left inline
        if m:
            reasoning, text = reasoning + m.group(1), text[m.end():]
        blocks: list[dict] = []
        if reasoning:
            blocks.append({"type": "thinking", "thinking": reasoning})
        if text.strip():
            blocks.append({"type": "text", "text": text})
        for k, c in enumerate(msg.get("tool_calls") or []):
            args = c["function"].get("arguments") or "{}"
            try:
                inp = json.loads(args) if isinstance(args, str) else args
            except json.JSONDecodeError:
                inp = args   # the tool validator answers "tool input must be a JSON object"
            blocks.append({"type": "tool_use", "id": c.get("id") or f"call_{k}",
                           "name": c["function"]["name"], "input": inp})
        has_calls = any(b["type"] == "tool_use" for b in blocks)
        finish = choice.get("finish_reason")
        # A reply cut because the context is full (not by max_tokens): the server stops
        # generating at the ceiling, and each retry gets a shorter reply. End the run here.
        done = prompt + ((d.get("usage") or {}).get("completion_tokens") or 0)
        if finish == "length" and not has_calls and self.context_tokens and done >= self.context_tokens - 64:
            raise ContextLimit(f"the reply was cut at the context limit: {done} of {self.context_tokens} tokens")
        stop ="tool_use" if has_calls else "max_tokens" if finish == "length" else "end_turn"
        u = d.get("usage") or {}
        cached = (u.get("prompt_tokens_details") or {}).get("cached_tokens") or 0
        usage = Usage(max(0, (u.get("prompt_tokens") or 0) - cached), 0, cached, u.get("completion_tokens") or 0)
        # Only what the model said goes back into the history; the thinking block is for the log.
        content = [b for b in blocks if b["type"] != "thinking"]
        raw = {"id": d.get("id"), "model": d.get("model"), "finish_reason": finish,
               "prompt_tokens": u.get("prompt_tokens"), "context_tokens": self.context_tokens}
        return Turn(content, blocks, stop, usage, raw)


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
    if arm in ("B", "B+", "C"):
        steps.append([("fxmap_tree", {"depth": 1}), ("fxmap_show", {"node": "crate"})])
    steps.append([("read_file", {"path": f, "end_line": 40}) for f in changed if (ws / f).exists()])
    steps.append([("write_file", {"path": f, "content": c}) for f, c in after.items()])
    steps.append([("cargo", {"args": ["build"]})])
    steps.append("Applied the change.")
    return steps


def noop_steps() -> list:
    return [[("list_dir", {"path": "."})], "Nothing to do."]
