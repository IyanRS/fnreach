"""Mine benchmark tasks from `just`'s first-parent history and validate them.

A task is a commit that changes `src/` and `tests/`. It is split into a gold patch (everything
outside `tests/`) and a test patch (`tests/`). Validation runs the integration suite to find
fail-to-pass (F2P) tests: failing on parent + test patch, passing (twice) on parent + test patch +
gold patch. Pass-to-pass (P2P) tests pass both gold runs. No model is involved.
"""
from __future__ import annotations

import hashlib
import re
import time
from pathlib import Path

from .common import (AGENT_CARGO, CARGO, REPO, WIN_AGENT, TASKS, WORK, apply_patch, cargo_env, git, load_json, kill_agent_processes,
                     make_workspace, rmtree, run_code, run_suite, save_json, sh)

SKIP_TITLE = re.compile(r"^(Release|Bump|Update (dependencies|changelog)|Merge )", re.I)


def stratum(n_src: int) -> str:
    return "1" if n_src <= 1 else "2-4" if n_src <= 4 else "5+"


def statement(title: str, test_patch: str) -> str:
    """Task text: the change, plus the acceptance tests that grading adds to tests/.

    `just`'s tests compare exact output, so the tests are the spec; giving them avoids
    measuring how well the agent guesses error wording. They are given as a diff because they
    are withheld from the working tree."""
    return (
        f"# {title}\n\n"
        "Implement this change in the `just` repository.\n\n"
        "When you finish, the acceptance tests below are applied to `tests/` and the integration "
        "suite is run: they must pass and no existing test may break. Anything you change under "
        "`tests/` is discarded before that, but you may add the tests yourself to run them.\n\n"
        "## Acceptance tests (diff against `tests/`)\n\n"
        f"```diff\n{test_patch.rstrip()}\n```\n"
    )


def mine(since: str, until: str | None = None) -> list[str]:
    rng = [f"--since={since}"] + ([f"--until={until}"] if until else [])
    shas = git("log", "--first-parent", "--reverse", "--format=%H", *rng, "HEAD", "--", "src").split()
    made = []
    for sha in shas:
        title = git("log", "-1", "--format=%s", sha).strip()
        date = git("log", "-1", "--format=%cs", sha).strip()
        files = git("diff", "--name-only", f"{sha}^", sha).split()
        src = [f for f in files if f.startswith("src/") and f.endswith(".rs")]
        tests = [f for f in files if f.startswith("tests/")]
        if not src or not tests or SKIP_TITLE.match(title):
            continue
        tid = f"just-{sha[:10]}"
        d = TASKS / tid
        gold = git("diff", "--binary", f"{sha}^", sha, "--", ".", ":(exclude)tests")
        test = git("diff", "--binary", f"{sha}^", sha, "--", "tests")
        m = re.search(r"\(#(\d+)\)\s*$", title)
        clean_title = re.sub(r"\s*\(#\d+\)\s*$", "", title)
        old = load_json(d / "task.json") if (d / "task.json").exists() else {}
        save_json(d / "task.json", {
            **old,
            "id": tid, "repo": "casey/just", "commit": sha, "parent": git("rev-parse", f"{sha}^").strip(),
            "date": date, "title": clean_title, "pr": int(m.group(1)) if m else None,
            "src_files": src, "test_files": tests,
            "other_files": [f for f in files if f not in src and f not in tests],
            "stratum": stratum(len(src)),
            "status": old.get("status", "candidate"),
        })
        (d / "gold.patch").write_text(gold, encoding="utf-8", newline="\n")
        (d / "test.patch").write_text(test, encoding="utf-8", newline="\n")
        (d / "statement.md").write_text(statement(clean_title, test), encoding="utf-8", newline="\n")
        made.append(tid)
    return made


def test_modules(ws: Path, test_files: list[str]) -> list[str]:
    """`tests/functions.rs` -> `functions::`. Helper files (lib.rs, test.rs, ...) map to nothing."""
    lib = (ws / "tests" / "lib.rs").read_text(encoding="utf-8")
    declared = set(re.findall(r"^\s*mod (\w+);", lib, re.M))
    out = []
    for f in test_files:
        stem = Path(f).stem
        if Path(f).parent.as_posix() == "tests" and stem in declared:
            out.append(f"{stem}::")
    return out


def validate(tid: str, worker: int = 0, log=print) -> dict:
    d = TASKS / tid
    task = load_json(d / "task.json")
    target = WORK / f"target-{worker}"
    ws = WORK / f"validate-{worker}"
    t0 = time.time()

    make_workspace(task["parent"], ws)
    # The untouched parent must build. If it does not, the environment is at fault (most often
    # a dependency missing from the offline cache: run `prefetch`), not the task.
    kill_agent_processes()
    base = run_code([CARGO, "test", "--test", "integration", "--no-run", "--quiet"], cwd=ws,
                    env=cargo_env(target), timeout=1800)
    if base.returncode != 0:
        return _finish(d, task, "error", "parent does not build (environment; try `prefetch`)", t0,
                       log_tail=base.stderr.decode(errors="replace")[-4000:])
    try:
        apply_patch(ws, (d / "test.patch").read_text(encoding="utf-8"))
    except RuntimeError as e:
        return _finish(d, task, "invalid", f"test patch does not apply: {e}", t0)
    mods = test_modules(ws, task["test_files"])
    before = run_suite(ws, target, filters=mods or None)
    if not before.built:
        return _finish(d, task, "invalid", "tests do not build without the gold patch", t0, log_tail=before.log_tail)

    apply_patch(ws, (d / "gold.patch").read_text(encoding="utf-8"))
    g1 = run_suite(ws, target)
    if not g1.built:
        return _finish(d, task, "invalid", "gold state does not build", t0, log_tail=g1.log_tail)
    g2 = run_suite(ws, target)
    stable = g1.passed() & g2.passed()
    flaky = sorted((g1.passed() ^ g2.passed()))
    f2p = sorted(t for t in before.results if before.results[t] != "ok" and t in stable)
    p2p = sorted(stable - set(f2p))
    save_json(d / "tests.json", {"fail_to_pass": f2p, "pass_to_pass": p2p, "flaky": flaky,
                                 "gold_failed": sorted(t for t, s in g1.results.items() if s == "FAILED")})
    task["n_f2p"], task["n_p2p"] = len(f2p), len(p2p)
    if not f2p:
        return _finish(d, task, "invalid", "no fail-to-pass test", t0)
    return _finish(d, task, "valid", "", t0)


def prefetch(log=print) -> int:
    """Download the dependencies of every task's parent into the cargo cache, once per distinct
    Cargo.lock, so that the offline builds in validation and runs find them."""
    seen: set[str] = set()
    skipped: set[str] = set()
    ws = WORK / "prefetch"
    env = cargo_env(WORK / "target-prefetch")
    env.pop("CARGO_NET_OFFLINE")
    for p in sorted(TASKS.glob("*/task.json")):
        task = load_json(p)
        parent, repo = task["parent"], task.get("repo", "casey/just").split("/")[-1]
        if not (REPO.parent / repo).exists():
            if repo not in skipped:
                log(f"skipped the {repo} tasks: {REPO.parent / repo} is not cloned")
            skipped.add(repo)
            continue
        lock = git("show", f"{parent}:Cargo.lock", cwd=REPO.parent / repo)
        h = hashlib.sha1(lock.encode()).hexdigest()
        if h in seen:
            continue
        seen.add(h)
        make_workspace(parent, ws, repo)
        # Under the Windows agent account the environment has no rustup home: use the account's
        # plain toolchain copy, which also fills the agent's cargo cache.
        sh([str(AGENT_CARGO) if WIN_AGENT else CARGO, "fetch", "--quiet"], cwd=ws, env=env, timeout=1800)
        log(f"fetched {p.parent.name} ({len(seen)} distinct Cargo.lock)")
    if ws.exists():
        rmtree(ws)
    return len(seen)


def _finish(d: Path, task: dict, status: str, reason: str, t0: float, log_tail: str = "") -> dict:
    task["status"], task["reason"] = status, reason
    task["validate_seconds"] = round(time.time() - t0)
    if log_tail:
        (d / "validate.log").write_text(log_tail, encoding="utf-8", newline="\n")
    save_json(d / "task.json", task)
    return task
