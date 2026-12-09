"""The candidate pool for cargo tasks: merged cargo PRs that fix a linked issue.

usage (from experiments/benchmark, with cargo cloned at repos/cargo):
  python -m bench.cargo_prs list --since 2026-06-01 [--until 2026-12-07]
      writes mining/cargo-prs.json (no network)
  python -m bench.cargo_prs issues
      fetches the title and body of every linked issue into mining/cargo-issues/N.json
      (network: the public GitHub API, unauthenticated, about 60 requests an hour)

The rule is mechanical, so nobody picks tasks by hand: a first-parent merge on cargo's
default branch whose title ends in `(#PR)`, whose message says it fixes or closes an issue,
and which changes 1 to 6 non-test `.rs` files under `src/`. `tests` lists the test files it
changed; a code-change task also needs at least one there (see DESIGN.md, "Real work on cargo").
This is the rule that produced the localization tasks (`tasks/loc-cargo-*`), with a date
window instead of "the last 600 commits".
"""
from __future__ import annotations

import json
import re
import subprocess
import sys
import time
import urllib.request

from .common import BENCH, ROOT

CARGO_REPO = ROOT / "repos" / "cargo"
OUT = BENCH / "mining"
FIXES = re.compile(r"(?i)\b(?:fix(?:es|ed)?|close[sd]?|resolve[sd]?)\s*:?\s+"
                   r"(?:https://github\.com/rust-lang/cargo/issues/|#)(\d+)")


def git(*a: str) -> str:
    return subprocess.run(["git", "-C", str(CARGO_REPO), *a], capture_output=True, text=True,
                          encoding="utf-8", check=True).stdout


def list_prs(since: str, until: str | None) -> list[dict]:
    rng = ["--since", since] + (["--until", until] if until else [])
    log = git("log", "--first-parent", "--format=%H%x00%P%x00%cI%x00%B%x01", *rng)
    out = []
    for rec in log.split("\x01"):
        rec = rec.strip("\n")
        if not rec:
            continue
        h, parents, date, body = rec.split("\x00", 3)
        ps = parents.split()
        if len(ps) < 2:
            continue
        m = re.search(r"\(#(\d+)\)\s*$", body.splitlines()[0])
        if not m:
            continue
        pr = int(m.group(1))
        issues = sorted({int(x) for x in FIXES.findall(body)} - {pr})
        if not issues:
            continue
        files = git("diff", "--name-only", ps[0], h).split()
        src = [f for f in files if f.startswith("src/") and f.endswith(".rs") and "/tests/" not in f
               and not f.startswith("src/doc")]
        if not 1 <= len(src) <= 6:
            continue
        other_code = [f for f in files if f.endswith(".rs") and not f.startswith(("src/", "tests/"))]
        out.append(dict(merge=h, parent=ps[0], date=date[:10], pr=pr, issues=issues,
                        title=body.splitlines()[0], src=src, other_code=other_code,
                        tests=[f for f in files if f.startswith("tests/")]))
    return out


def fetch_issues() -> None:
    prs = json.loads((OUT / "cargo-prs.json").read_text(encoding="utf-8"))
    d = OUT / "cargo-issues"
    d.mkdir(parents=True, exist_ok=True)
    for n in sorted({i for p in prs for i in p["issues"]}):
        f = d / f"{n}.json"
        if f.exists():
            continue
        req = urllib.request.Request(f"https://api.github.com/repos/rust-lang/cargo/issues/{n}",
                                     headers={"Accept": "application/vnd.github+json", "User-Agent": "fxmap-bench"})
        with urllib.request.urlopen(req, timeout=30) as r:
            x = json.load(r)
        # Only what a statement needs; no user data.
        keep = {"number": x["number"], "title": x["title"], "body": x.get("body") or "",
                "labels": [l["name"] for l in x.get("labels", [])], "is_pr": "pull_request" in x}
        f.write_text(json.dumps(keep, indent=1), encoding="utf-8")
        print("fetched", n, flush=True)
        time.sleep(1.5)


def main(argv: list[str]) -> int:
    if argv[:1] == ["list"]:
        opt = lambda k: argv[argv.index(k) + 1] if k in argv else None
        prs = list_prs(opt("--since") or "2026-06-01", opt("--until"))
        OUT.mkdir(exist_ok=True)
        (OUT / "cargo-prs.json").write_text(json.dumps(prs, indent=1), encoding="utf-8")
        with_tests = sum(1 for p in prs if any(t.endswith(".rs") for t in p["tests"]))
        print(f"{len(prs)} PRs ({with_tests} change a test .rs file) -> {OUT / 'cargo-prs.json'}")
    elif argv[:1] == ["issues"]:
        fetch_issues()
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
