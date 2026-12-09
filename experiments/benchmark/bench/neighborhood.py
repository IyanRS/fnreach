"""Model-free check: does lod's neighborhood of a function hold the other code a real change had
to touch, and at what size, compared with what grep and file reads would show?

For each PR in mining/cargo-prs.json: take the functions of the cargo crate (src/) that the PR
changes, as they are at the parent commit ("gold"). Each gold function in turn is the "seed", the
place an agent has found; the other gold functions are what it still has to find. For each seed,
several neighborhoods are compared by recall (share of the other gold functions inside) and size
(characters an agent would read to see it):

  lod1          callers and callees of the seed (one call away), as a listing of id + signature
  lod2          up to two calls away in each direction (callers of callers, callees of callees)
  grep          functions holding a line that matches the seed's name as a word; size = grep output
  grep_files    every function in the files grep matched; size = those files
  same_file     every function in the seed's file; size = that file
  grep+lod1     both
  siblings      the other functions of the seed's impl or module (same path prefix), as a listing
  related       siblings and lod1, as a listing

lod runs without a SCIP index here (one per parent commit would take hours): calls are matched by
name, which links more than rust-analyzer would, so lod's sets are larger than they need to be.
Functions the PR adds don't exist at the parent and are left out, as are tests and other crates.

    python -m bench.neighborhood [--limit N] [--out FILE.json]
"""
from __future__ import annotations

import argparse
import json
import re
import statistics
import subprocess
from collections import defaultdict
from pathlib import Path

from .common import BENCH, FXMAP, ROOT

CARGO = ROOT / "repos" / "cargo"
SCRATCH = BENCH / "work" / "neighborhood"


def git(*args: str) -> str:
    return subprocess.run(["git", "-C", str(CARGO), *args], capture_output=True, text=True,
                          encoding="utf-8", errors="replace", check=True).stdout


def checkout(commit: str) -> Path:
    ws = SCRATCH / commit[:12]
    if not (ws / "src").is_dir():
        ws.mkdir(parents=True, exist_ok=True)
        tar = subprocess.run(["git", "-C", str(CARGO), "archive", commit, "Cargo.toml", "src"],
                             capture_output=True, check=True).stdout
        subprocess.run(["tar", "-x", "-C", str(ws)], input=tar, check=True)
    return ws


def lod_json(ws: Path, *args: str):
    r = subprocess.run([str(FXMAP), "--root", str(ws), *args], capture_output=True, text=True,
                       encoding="utf-8", errors="replace")
    return json.loads(r.stdout)


def changed_ranges(parent: str, merge: str) -> dict[str, list[tuple[int, int]]]:
    """Old-side line ranges of each hunk in src/*.rs. A pure insertion after line a is (a, a+1):
    it changes the function that holds both lines."""
    out: dict[str, list[tuple[int, int]]] = defaultdict(list)
    file = None
    for line in git("diff", "-U0", parent, merge, "--", "src/").splitlines():
        if line.startswith("--- "):
            file = line[6:] if line.startswith("--- a/") else None
        m = re.match(r"@@ -(\d+)(?:,(\d+))? ", line)
        if m and file and file.endswith(".rs"):
            a, n = int(m.group(1)), int(m.group(2) or 1)
            out[file].append((a, a + n - 1) if n else (a, a + 1))
    return out


def gold_fns(spans: list[dict], ranges: dict[str, list[tuple[int, int]]]) -> set[str]:
    by_file = defaultdict(list)
    for s in spans:
        by_file[s["file"]].append(s)
    gold = set()
    for file, rs in ranges.items():
        for a, b in rs:
            insertion = b == a + 1
            hits = [s for s in by_file.get(file, [])
                    if ((s["line"] <= a and s["end_line"] >= b) if insertion
                        else (s["line"] <= b and s["end_line"] >= a))]
            if hits:   # the innermost function (closures and nested fns sit inside others)
                gold.add(max(hits, key=lambda s: s["line"])["id"])
    return gold


def evaluate(pr: dict) -> dict | None:
    ws = checkout(pr["parent"])
    spans = lod_json(ws, "in", "--json")
    tree = lod_json(ws, "tree", "--json")["nodes"]
    calls = {n["id"]: set(n["calls"]) for n in tree if n.get("calls") is not None}
    callers: dict[str, set[str]] = defaultdict(set)
    for f, cs in calls.items():
        for c in cs:
            callers[c].add(f)
    span = {s["id"]: s for s in spans}
    gold = gold_fns(spans, changed_ranges(pr["parent"], pr["merge"]))
    if len(gold) < 2:
        return {"pr": pr["pr"], "gold": sorted(gold), "skipped": "fewer than 2 changed functions"}

    files: dict[str, list[str]] = {}
    for p in (ws / "src").rglob("*.rs"):
        files[p.relative_to(ws).as_posix()] = p.read_text(encoding="utf-8", errors="replace").splitlines()
    fns_in = defaultdict(list)
    for s in spans:
        fns_in[s["file"]].append(s)

    def enclosing(file: str, line: int) -> str | None:
        hits = [s for s in fns_in.get(file, []) if s["line"] <= line <= s["end_line"]]
        return max(hits, key=lambda s: s["line"])["id"] if hits else None

    def listing(ids: set[str]) -> int:   # one line per function: id, signature, call site
        return sum(len(i) + len(span[i]["sig"]) + 30 for i in ids if i in span)

    def far(seed: str, step: dict[str, set[str]], depth: int) -> set[str]:
        seen, front = set(), {seed}
        for _ in range(depth):
            front = {n for f in front for n in step.get(f, ())} - seen - {seed}
            seen |= front
        return seen

    rows = []
    for seed in sorted(gold):
        others = gold - {seed}
        name = seed.rsplit("::", 1)[-1]
        rx = re.compile(rf"\b{re.escape(name)}\b")
        g_fns, g_files, g_chars = set(), set(), 0
        for file, lines in files.items():
            for i, text in enumerate(lines, 1):
                if rx.search(text):
                    g_chars += len(file) + len(str(i)) + 3 + len(text[:300])
                    g_files.add(file)
                    e = enclosing(file, i)
                    if e:
                        g_fns.add(e)
        g_fns.discard(seed)
        lod1 = (calls.get(seed, set()) | callers.get(seed, set())) - {seed}
        lod2 = far(seed, calls, 2) | far(seed, callers, 2)
        seed_file = span[seed]["file"]
        same = {s["id"] for s in fns_in[seed_file]} - {seed}
        prefix = seed.rsplit("::", 1)[0]
        sibs = {i for i in span if i.rsplit("::", 1)[0] == prefix} - {seed}
        gf = {s["id"] for f in g_files for s in fns_in.get(f, [])} - {seed}
        file_chars = lambda fs: sum(len("\n".join(files.get(f, []))) for f in fs)
        sets = {
            "lod1": (lod1, listing(lod1)),
            "lod2": (lod2, listing(lod2)),
            "grep": (g_fns, g_chars),
            "grep_files": (gf, file_chars(g_files)),
            "same_file": (same, file_chars({seed_file})),
            "grep+lod1": (g_fns | lod1, g_chars + listing(lod1 - g_fns)),
            "siblings": (sibs, listing(sibs)),
            "related": (sibs | lod1, listing(sibs | lod1)),
        }
        other_file = {o for o in others if span[o]["file"] != seed_file}
        rows.append({
            "seed": seed, "others": len(others), "others_other_file": len(other_file),
            **{k: {"recall": len(s & others) / len(others),
                   "recall_other_file": (len(s & other_file) / len(other_file)) if other_file else None,
                   "fns": len(s), "chars": c} for k, (s, c) in sets.items()},
        })
    return {"pr": pr["pr"], "gold": sorted(gold), "seeds": rows}


def summarize(results: list[dict]) -> str:
    done = [r for r in results if "seeds" in r]
    kinds = list(done[0]["seeds"][0].keys())[3:] if done else []
    out = [f"{len(done)} PRs with 2+ changed functions in src/ (of {len(results)}); "
           f"each PR weighs the same (its seeds averaged first)", ""]
    out.append(f"{'neighborhood':<12} {'recall':>7} {'recall, other files':>20} {'fns':>7} {'chars':>9}")
    for k in kinds:
        def per_pr(field, key=k):
            vals = []
            for r in done:
                xs = [s[key][field] for s in r["seeds"] if s[key][field] is not None]
                if xs:
                    vals.append(statistics.mean(xs))
            return vals
        rec, rof, fns, ch = per_pr("recall"), per_pr("recall_other_file"), per_pr("fns"), per_pr("chars")
        out.append(f"{k:<12} {statistics.mean(rec):>7.2f} {statistics.mean(rof) if rof else float('nan'):>14.2f} (n={len(rof):>2})"
                   f" {statistics.median(fns):>7.0f} {statistics.median(ch):>9.0f}")
    out.append("")
    out.append("recall: share of the PR's other changed functions inside the neighborhood (mean over PRs);")
    out.append("'other files': only those outside the seed's file (PRs that have some); fns and chars: medians.")
    return "\n".join(out)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--limit", type=int)
    ap.add_argument("--out", default=str(BENCH / "runs" / "neighborhood.json"))
    a = ap.parse_args()
    prs = json.load(open(BENCH / "mining" / "cargo-prs.json", encoding="utf-8"))[: a.limit]
    results = []
    for i, pr in enumerate(prs, 1):
        try:
            r = evaluate(pr)
        except Exception as e:   # a parent lod can't parse, a missing commit, ...
            r = {"pr": pr["pr"], "skipped": f"{type(e).__name__}: {e}"[:300]}
        results.append(r)
        print(f"[{i}/{len(prs)}] {pr['pr']}: {len(r.get('gold', []))} changed fns"
              + (f" ({r['skipped']})" if "skipped" in r else ""), flush=True)
    Path(a.out).write_text(json.dumps(results, indent=1), encoding="utf-8")
    print()
    print(summarize(results))


if __name__ == "__main__":
    main()
