"""usage: python -m bench <command> [options]   (run from experiments/benchmark)

  mine      --since DATE [--until DATE]        write task candidates from just's history
  mine      --repo cargo                       write the fix-cargo-<PR> candidates (DESIGN.md, real work)
  prefetch                                     download every task's dependencies (network), once
  validate  [--ids ID..] [--limit N] [--all] [--per-stratum N]
                                               find F2P/P2P tests; newest unvalidated first
  tasks                                        list tasks and their status
  run       --out NAME --model M [--arms A,B,B+,C,H,L,R,T] [--samples N] [--ids ID.. | --limit N]
            [--effort high] [--seed 0] [--keep]
            M: claude-opus-5-5 | claude-sonnet-5-5 | claude-haiku-5-5 | scripted-oracle | scripted-noop
               | local:<id>  (a model on an OpenAI-compatible server at BENCH_LOCAL_URL,
                              default LM Studio's http://127.0.0.1:1234/v1)
  summary   --out NAME                         per-arm table from runs/NAME/results.jsonl
  scip      --repo R --commit SHA --out NAME   rust-analyzer index of repos/R at SHA, at work/NAME/index.scip
                                               (a task uses it with "scip": "NAME/index.scip")
"""
from __future__ import annotations

import argparse
import json
import os
import random
import sys
from collections import defaultdict
from statistics import mean, median

from .common import RUNS, TASKS, load_json


def all_tasks(status: str | None = None) -> list[dict]:
    out = [load_json(p) for p in sorted(TASKS.glob("*/task.json"))]
    out.sort(key=lambda t: t["date"], reverse=True)
    return [t for t in out if status is None or t["status"] == status]


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(add_help=True)
    ap.add_argument("cmd")
    ap.add_argument("--since"), ap.add_argument("--until")
    ap.add_argument("--ids", nargs="*"), ap.add_argument("--limit", type=int), ap.add_argument("--all", action="store_true")
    ap.add_argument("--out"), ap.add_argument("--model"), ap.add_argument("--arms", default="A,B,C,R")
    ap.add_argument("--samples", type=int, default=1), ap.add_argument("--effort", default="high")
    ap.add_argument("--seed", type=int, default=0), ap.add_argument("--keep", action="store_true")
    ap.add_argument("--worker", type=int, default=0)
    ap.add_argument("--repo", default="just"), ap.add_argument("--commit")
    ap.add_argument("--per-stratum", type=int, help="validate: the N newest tasks of each size stratum")
    a = ap.parse_args(argv)
    if a.ids is not None:  # accept "x y" and "x,y" alike
        a.ids = [i for part in a.ids for i in part.split(",") if i]

    if a.cmd == "mine":
        from .mine import mine, mine_cargo
        made = mine_cargo() if a.repo == "cargo" else mine(a.since or "2026-06-01", a.until)
        print(f"{len(made)} candidate tasks in {TASKS}")
    elif a.cmd == "prefetch":
        from .mine import prefetch
        print(f"{prefetch()} distinct Cargo.lock files fetched")
    elif a.cmd == "validate":
        from .mine import validate as validate_just, validate_cargo
        validate = lambda tid, w: (validate_cargo if tid.startswith("fix-cargo-") else validate_just)(tid, w)
        todo = ([t["id"] for t in all_tasks()] if a.all else a.ids if a.ids is not None
                else [t["id"] for s in ("1", "2-4", "5+", "single", "multi")
                      for t in [t for t in all_tasks() if t["stratum"] == s][: a.per_stratum]] if a.per_stratum
                else [t["id"] for t in all_tasks("candidate") + all_tasks("error")])
        if a.limit:
            todo = todo[: a.limit]
        for i, tid in enumerate(todo, 1):
            t = validate(tid, a.worker)
            print(f"[{i}/{len(todo)}] {tid} {t['status']:<8} f2p={t.get('n_f2p', '-')} p2p={t.get('n_p2p', '-')} "
                  f"{t['validate_seconds']}s {t.get('reason', '')}", flush=True)
    elif a.cmd == "tasks":
        ts = all_tasks()
        by = defaultdict(int)
        for t in ts:
            by[(t["status"], t["stratum"])] += 1
            print(f"{t['id']}  {t['date']}  {t['status']:<9} {t['stratum']:<4} f2p={t.get('n_f2p', '-'):<3} {t['title'][:70]}")
        print("\n" + "  ".join(f"{s}/{k}: {n}" for (s, k), n in sorted(by.items())))
    elif a.cmd == "run":
        return run(a)
    elif a.cmd == "scip":
        from .common import make_index
        if not (a.commit and a.out):
            ap.error("scip needs --commit and --out")
        print(make_index(a.repo, a.commit, a.out))
    elif a.cmd == "summary":
        summary(RUNS / a.out)
    else:
        print(__doc__)
        return 2
    return 0


def run(a) -> int:
    from .agent import run_one
    from .models import AnthropicModel, LocalModel, ScriptedModel, noop_steps, oracle_steps

    if not a.out or not a.model:
        print("run needs --out and --model", file=sys.stderr)
        return 2
    if a.model.startswith("scripted-"):
        kind = a.model.removeprefix("scripted-")
        make = (lambda ws, td, arm: ScriptedModel(oracle_steps(td, ws, arm))) if kind == "oracle" \
            else (lambda ws, td, arm: ScriptedModel(noop_steps()))
    else:
        # The agent's cargo commands compile and run code it wrote (build scripts, tests that
        # execute justfiles). Only do that inside a sandbox: a VM, container or WSL instance, or
        # on Windows as the agent account (winagent/README.md), once its isolation checks pass.
        from .common import WIN_AGENT
        if WIN_AGENT:
            from .wincheck import main as wincheck
            if wincheck() != 0:
                print("refusing to run a real model: the agent account's isolation checks failed", file=sys.stderr)
                return 2
        elif os.environ.get("BENCH_SANDBOXED") != "1":
            print("refusing to run a real model outside a sandbox; set BENCH_SANDBOXED=1 inside one, "
                  "or on Windows set BENCH_RUN_AS=lodagent (see winagent/README.md)", file=sys.stderr)
            return 2
        # A local model runs the same tools as an API model, so the same sandbox rule applies.
        m = LocalModel(a.model) if a.model.startswith("local:") else AnthropicModel(a.model, a.effort)
        make = lambda ws, td, arm: m
    ids = a.ids if a.ids is not None else [t["id"] for t in all_tasks("valid")][: a.limit]
    arms = a.arms.split(",")
    out = RUNS / a.out
    out.mkdir(parents=True, exist_ok=True)
    done = set()
    if (out / "results.jsonl").exists():
        done = {json.loads(l)["run"] for l in (out / "results.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()}
    plan = [(t, arm, s) for t in ids for arm in arms for s in range(a.samples)]
    random.Random(a.seed).shuffle(plan)         # interleave arms so API drift doesn't line up with one
    plan = [p for p in plan if f"{p[0]}.{p[1]}.{p[2]}" not in done]
    print(f"{len(plan)} runs to do ({len(done)} already done) -> {out}", flush=True)
    for i, (tid, arm, s) in enumerate(plan, 1):
        r = run_one(tid, arm, s, make, out, a.worker, keep_workspace=a.keep)
        print(f"[{i}/{len(plan)}] {r['run']:<28} {r['outcome']:<10} resolved={r['resolved']!s:<5} turns={r['turns']:<3} "
              f"in={r['usage']['input'] + r['usage']['cache_write'] + r['usage']['cache_read']:>9} out={r['usage']['output']:>7} "
              f"${r['cost_usd']:.3f} grade={r['grade_seconds']}s", flush=True)
    return 0


def summary(out) -> None:
    rows = [json.loads(l) for l in (out / "results.jsonl").read_text(encoding="utf-8").splitlines() if l.strip()]
    by = defaultdict(list)
    for r in rows:
        by[r["arm"]].append(r)
    print(f"{'arm':<4} {'runs':>5} {'resolved':>9} {'cost/run':>9} {'cost/resolved':>14} {'in tok (med)':>13} {'out tok (med)':>14} {'turns (med)':>12} {'src read (med)':>15}")
    for arm in sorted(by):
        rs = by[arm]
        res = sum(r["resolved"] for r in rs)
        tot = sum(r["cost_usd"] for r in rs)
        tin = [r["usage"]["input"] + r["usage"]["cache_write"] + r["usage"]["cache_read"] for r in rs]
        print(f"{arm:<4} {len(rs):>5} {res / len(rs):>8.0%} {tot / len(rs):>9.3f} {(f'{tot / res:.3f}' if res else '-'):>14} "
              f"{median(tin):>13,.0f} {median(r['usage']['output'] for r in rs):>14,.0f} {median(r['turns'] for r in rs):>12g} "
              f"{median(r['source_chars_read'] for r in rs):>15,.0f}")
    outcomes = defaultdict(lambda: defaultdict(int))
    for r in rows:
        outcomes[r["arm"]][r["outcome"]] += 1
    print("\noutcomes: " + "; ".join(f"{a}: {dict(o)}" for a, o in sorted(outcomes.items())))


if __name__ == "__main__":
    sys.exit(main())
