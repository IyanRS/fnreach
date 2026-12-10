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

from .common import (TARGETS, AGENT_CARGO, CARGO, REPO, WIN_AGENT, TASKS, WORK, apply_patch, cargo_env, git, load_json, kill_agent_processes,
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
    target = TARGETS / f"target-{worker}"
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
    env = cargo_env(TARGETS / "target-prefetch")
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


# --- cargo (DESIGN.md, "Real work on cargo") ----------------------------------------------------

# The multi-module stratum, fixed in DESIGN.md before validation.
CARGO_MULTI = {16632, 16927, 17126, 17135, 17208, 17238, 17298, 17333, 17335, 17388, 17806, 17826}
CARGO_SUITE = "testsuite"


def cargo_statement(issue: dict, test_patch: str) -> str:
    """The linked issue as its author wrote it, then the acceptance tests as a diff."""
    return (
        f"# {issue['title']}\n\n"
        f"{issue['body'].strip()}\n\n"
        "---\n\n"
        "Fix this issue in the Cargo repository.\n\n"
        "When you finish, the acceptance tests below are applied to `tests/` and cargo's "
        f"`{CARGO_SUITE}` is run: they must pass and no existing test may break. Anything you change "
        "under `tests/` is discarded before that, but you may add the tests yourself to run them.\n\n"
        "## Acceptance tests (diff against `tests/`)\n\n"
        f"```diff\n{test_patch.rstrip()}\n```\n"
    )


def mine_cargo() -> list[str]:
    """`fix-cargo-<PR>` for the 40 candidates of mining/cargo-prs.json (PRs that change a test .rs
    file). Test patch: everything under tests/; gold patch: the rest."""
    from .cargo_prs import FIXES
    from .common import BENCH
    repo = REPO.parent / "cargo"
    prs = load_json(BENCH / "mining" / "cargo-prs.json")
    made = []
    for p in prs:
        if not any(t.endswith(".rs") for t in p["tests"]):
            continue
        parent, merge = p["parent"], p["merge"]
        # The first issue the PR names (the pool lists them sorted).
        body = git("log", "-1", "--format=%B", merge, cwd=repo)
        named = [int(x) for x in FIXES.findall(body) if int(x) in p["issues"]]
        issue_no = named[0] if named else p["issues"][0]
        issue = load_json(BENCH / "mining" / "cargo-issues" / f"{issue_no}.json")
        gold = git("diff", "--binary", parent, merge, "--", ".", ":(exclude)tests", cwd=repo)
        test = git("diff", "--binary", parent, merge, "--", "tests", cwd=repo)
        tid = f"fix-cargo-{p['pr']}"
        d = TASKS / tid
        old = load_json(d / "task.json") if (d / "task.json").exists() else {}
        files = git("diff", "--name-only", parent, merge, cwd=repo).split()
        save_json(d / "task.json", {
            **old,
            "id": tid, "repo": "rust-lang/cargo", "project": "Cargo, the Rust package manager",
            "commit": merge, "parent": parent, "date": p["date"],
            "title": re.sub(r"\s*\(#\d+\)\s*$", "", p["title"]), "pr": p["pr"], "issue": issue_no,
            "src_files": p["src"], "test_files": [f for f in files if f.startswith("tests/")],
            "other_files": [f for f in files if not f.startswith("tests/") and f not in p["src"]],
            "stratum": "multi" if p["pr"] in CARGO_MULTI else "single",
            "test_bin": CARGO_SUITE,
            "scip": f"scip-cargo-{parent[:10]}/index.scip",
            "status": old.get("status", "candidate"),
        })
        (d / "gold.patch").write_text(gold, encoding="utf-8", newline="\n")
        (d / "test.patch").write_text(test, encoding="utf-8", newline="\n")
        (d / "statement.md").write_text(cargo_statement(issue, test), encoding="utf-8", newline="\n")
        made.append(tid)
    return made


def cargo_test_modules(test_files: list[str]) -> list[str]:
    """Libtest filters for the testsuite modules a PR's test files belong to:
    `tests/testsuite/timings.rs` -> `timings::`, `tests/testsuite/cargo_add/foo/mod.rs` or a
    snapshot under it (`.../foo/stderr.term.svg`, `.../foo/in/...`) -> `cargo_add::foo::`.
    Files outside `tests/testsuite` (`tests/build-std`, a nightly-only suite) map to nothing."""
    out = []
    for f in test_files:
        parts = f.split("/")
        if parts[:2] != ["tests", "testsuite"] or len(parts) < 3:
            continue
        rest = parts[2:]
        for i, x in enumerate(rest[:-1]):   # snapshot fixtures: cut at the in/ or out/ directory
            if x in ("in", "out"):
                rest = rest[:i] + ["_"]
                break
        name = rest[-1]
        mods = rest[:-1] + ([name[:-3]] if name.endswith(".rs") and name not in ("mod.rs", "main.rs", "_") else [])
        if mods and mods[0] not in ("support",):
            flt = "::".join(mods) + "::"
            if flt not in out:
                out.append(flt)
    return out


def validate_cargo(tid: str, worker: int = 0, log=print) -> dict:
    """F2P: tests of the touched modules that fail on parent + test patch (a build failure fails
    them all) and pass in both gold runs. P2P: the touched modules' other tests that pass before
    and in both gold runs. Full P2P: every test that passes the full gold run, minus F2P and
    flaky ones. One gold run covers only the touched modules: cargo's whole suite takes about 40
    minutes, and a test that fails in the full run is not in P2P anyway, so a second full run
    would only find tests that pass once by luck. The touched-modules run goes first, so a task
    with no F2P test stops before the full run. A test that differs between the gold runs is
    flaky: it is left out of F2P and P2P, and recorded (DESIGN.md, amendment of 2026-12-10).
    Dropped only for no F2P test left, or no offline build."""
    d = TASKS / tid
    task = load_json(d / "task.json")
    target = TARGETS / f"target-cargo-{worker}"
    ws = WORK / f"validate-cargo-{worker}"
    t0 = time.time()
    make_workspace(task["parent"], ws, "cargo")
    kill_agent_processes()
    # cargo's tests make their projects under <target>/tmp, numbered per run; another task's
    # leftovers there must not decide whether this one's tests pass.
    if (target / "tmp").exists():
        rmtree(target / "tmp")
    base = run_code([CARGO, "test", "--test", CARGO_SUITE, "--no-run", "--quiet"], cwd=ws,
                    env=cargo_env(target), timeout=3600)
    if base.returncode != 0:
        return _finish(d, task, "error", "parent does not build (environment; try `prefetch`)", t0,
                       log_tail=base.stderr.decode(errors="replace")[-4000:])
    try:
        apply_patch(ws, (d / "test.patch").read_text(encoding="utf-8"))
    except RuntimeError as e:
        return _finish(d, task, "invalid", f"test patch does not apply: {e}", t0)
    mods = cargo_test_modules(task["test_files"])
    if not mods:
        return _finish(d, task, "invalid", "no testsuite module among the test files", t0)
    before = run_suite(ws, target, filters=mods, test_bin=CARGO_SUITE, timeout=3600)
    log(f"  {tid}: before {len(before.results)} tests ({'built' if before.built else 'no build'}), "
        f"{before.seconds:.0f}s", flush=True)
    apply_patch(ws, (d / "gold.patch").read_text(encoding="utf-8"))
    in_mods = lambda t: any(t.startswith(m) for m in mods)
    runs = []
    for i, flt in enumerate([mods, None]):
        g = run_suite(ws, target, filters=flt, test_bin=CARGO_SUITE, timeout=4 * 3600)
        if not g.built:
            return _finish(d, task, "invalid", "gold state does not build", t0, log_tail=g.log_tail)
        log(f"  {tid}: gold run {i + 1}{' (touched modules)' if flt else ' (full suite)'}: "
            f"{len(g.passed())}/{len(g.results)} passed, {g.seconds:.0f}s", flush=True)
        runs.append(g)
        if flt and not any(in_mods(t) and before.results.get(t) != "ok" for t in g.passed()):
            task["n_f2p"] = 0
            return _finish(d, task, "invalid", "no fail-to-pass test", t0, log_tail=g.log_tail)
    g2, g1 = runs
    stable = {t for t in g1.passed() if not in_mods(t)} | (g1.passed() & g2.passed())
    flaky = sorted(t for t in g1.passed() ^ g2.passed() if in_mods(t))
    f2p = sorted(t for t in stable if in_mods(t) and before.results.get(t) != "ok")
    p2p = sorted(t for t in stable if in_mods(t) and before.results.get(t) == "ok")
    full = sorted(stable - set(f2p))
    save_json(d / "tests.json", {"filters": mods, "fail_to_pass": f2p, "pass_to_pass": p2p,
                                 "full_pass_to_pass": full, "flaky": flaky,
                                 "gold_failed": sorted(t for t, s in g1.results.items() if s == "FAILED"),
                                 "seconds": {"before": round(before.seconds), "gold_touched": round(g2.seconds),
                                             "gold_full": round(g1.seconds)}})
    task["n_f2p"], task["n_p2p"], task["n_full_p2p"] = len(f2p), len(p2p), len(full)
    task["n_flaky"] = len(flaky)
    left_out = f"{len(flaky)} flaky test(s) left out: {', '.join(flaky[:5])}" if flaky else ""
    if not f2p:
        return _finish(d, task, "invalid", "no fail-to-pass test" + (f" ({left_out})" if flaky else ""), t0)
    return _finish(d, task, "valid", left_out, t0)
