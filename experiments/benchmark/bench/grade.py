"""Grade a finished workspace: discard the agent's changes under tests/, apply the task's test
patch, run the integration suite, and check F2P and P2P tests."""
from __future__ import annotations

from pathlib import Path

from .common import apply_patch, git, load_json, run_suite


def agent_patch(ws: Path) -> str:
    git("add", "-A", cwd=ws)
    return git("diff", "--cached", "--binary", "HEAD", cwd=ws)


def grade(ws: Path, task_dir: Path, target: Path) -> dict:
    tests = load_json(task_dir / "tests.json")
    git("add", "-A", cwd=ws)
    changed = [f for f in git("diff", "--cached", "--name-only", "HEAD", cwd=ws).split()]
    # put tests/ back to the task's starting state, then add the acceptance tests
    git("reset", "-q", "HEAD", "--", "tests", cwd=ws)
    git("checkout", "-q", "HEAD", "--", "tests", cwd=ws)
    git("clean", "-fdq", "--", "tests", cwd=ws)
    try:
        apply_patch(ws, (task_dir / "test.patch").read_text(encoding="utf-8"))
    except RuntimeError as e:
        return {"resolved": False, "grade_error": f"test patch does not apply: {e}"[:500], "changed": changed}
    r = run_suite(ws, target)
    if not r.built:
        return {"resolved": False, "built": False, "f2p_passed": 0, "f2p_total": len(tests["fail_to_pass"]),
                "p2p_failed": len(tests["pass_to_pass"]), "changed": changed, "grade_seconds": round(r.seconds),
                "log_tail": r.log_tail[-1500:]}
    ok = r.passed()
    retry = [t for t in tests["fail_to_pass"] + tests["pass_to_pass"] if t not in ok]
    if retry and len(retry) <= 200:
        # one retry for tests that failed, run alone: some of just's tests are timing-sensitive
        # under load. A real regression fails again.
        ok |= run_suite(ws, target, filters=retry, exact=True).passed()
    f2p_pass = [t for t in tests["fail_to_pass"] if t in ok]
    p2p_fail = [t for t in tests["pass_to_pass"] if t not in ok]
    return {
        "resolved": len(f2p_pass) == len(tests["fail_to_pass"]) and not p2p_fail,
        "built": True,
        "f2p_passed": len(f2p_pass), "f2p_total": len(tests["fail_to_pass"]),
        "p2p_failed": len(p2p_fail), "p2p_failed_names": p2p_fail[:20],
        "changed": changed, "grade_seconds": round(r.seconds),
    }
