"""Paths, subprocess helpers and the cargo environment shared by every stage."""
from __future__ import annotations

import io
import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import time
from dataclasses import dataclass
from pathlib import Path

BENCH = Path(__file__).resolve().parent.parent          # experiments/benchmark
ROOT = BENCH.parent.parent                              # Rust-experiment
REPO = ROOT / "repos" / "just"                          # source of tasks
TASKS = BENCH / "tasks"                                 # committed: task.json + patches
# scratch: workspaces, target dirs. In the sandbox it is a dir shared with the agent user.
WORK = Path(os.environ["BENCH_WORK"]) if os.environ.get("BENCH_WORK") else BENCH / "work"
RUNS = BENCH / "runs"                                   # run logs and results
FXMAP = (Path(os.environ["BENCH_FXMAP"]) if os.environ.get("BENCH_FXMAP")
       else ROOT / "target" / "release" / ("fxmap.exe" if os.name == "nt" else "fxmap"))
CARGO_HOME_BIN = (Path(shutil.which("cargo")).parent if os.name != "nt" and shutil.which("cargo")
                  else Path.home() / ".cargo" / "bin")
# Windows resolves the program from the parent's PATH, not the env we pass, so use a full path.
CARGO = shutil.which("cargo") or str(CARGO_HOME_BIN / ("cargo.exe" if os.name == "nt" else "cargo"))
GIT_USR_BIN = next((p for p in [Path(os.environ.get("ProgramFiles", r"C:\Program Files")) / "Git" / "usr" / "bin"]
                    if os.name == "nt" and (p / "sh.exe").exists()), None)
GIT_CMD = GIT_USR_BIN.parent.parent / "cmd" if GIT_USR_BIN and (GIT_USR_BIN.parent.parent / "cmd" / "git.exe").exists() else None


def sh(args: list[str], cwd: Path | None = None, env: dict | None = None, timeout: float | None = None,
       check: bool = True, input: bytes | None = None) -> subprocess.CompletedProcess:
    p = subprocess.run(args, cwd=cwd, env=env, timeout=timeout, input=input, capture_output=True)
    if check and p.returncode != 0:
        raise RuntimeError(f"{' '.join(map(str, args))} failed ({p.returncode}):\n{p.stderr.decode(errors='replace')[-4000:]}")
    return p


# Sandbox (see sandbox/README.md): code the model can influence (cargo, tests, fxmap) runs as this
# user, which has no sudo, no network and no access to the harness user's files.
RUN_AS = os.environ.get("BENCH_RUN_AS") or None
AGENT_CARGO_HOME = os.environ.get("BENCH_AGENT_CARGO_HOME") or None
WIN_AGENT = os.name == "nt" and RUN_AS is not None
if RUN_AS and not WIN_AGENT:
    os.umask(0o002)   # files the harness writes in WORK stay writable for the agent's group
# Windows agent account (see winagent/README.md): everything it touches lives under one folder
# outside the signed-in user's profile, which the account cannot read.
AGENT_ROOT = Path(os.environ.get("BENCH_AGENT_ROOT", r"C:\lodbench"))
if WIN_AGENT:
    WORK = Path(os.environ.get("BENCH_WORK") or AGENT_ROOT / "work")
    FXMAP = Path(os.environ.get("BENCH_FXMAP") or AGENT_ROOT / "bin" / "fxmap.exe")
    AGENT_CARGO_HOME = AGENT_CARGO_HOME or str(AGENT_ROOT / "cargo")
AGENT_CARGO = AGENT_ROOT / "toolchain" / "bin" / "cargo.exe"   # a plain toolchain copy, no rustup
# Cargo target dirs (builds, and cargo's own test projects under target/tmp) take tens of GB:
# BENCH_TARGET_ROOT puts them elsewhere, e.g. on another disk. The agent account needs modify
# rights there (winagent/README.md).
TARGETS = Path(os.environ["BENCH_TARGET_ROOT"]) if os.environ.get("BENCH_TARGET_ROOT") else WORK


def run_code(args: list[str], cwd: Path, env: dict, timeout: float, input: bytes | None = None
             ) -> subprocess.CompletedProcess:
    """Run a command the model can influence. Without a sandbox user it is a plain `sh`.

    With one, it runs through sudo as that user, with exactly `env`, umask 002, and coreutils
    `timeout`, which kills the whole process group (sudo would not pass a kill on to it)."""
    if WIN_AGENT:
        from .winrun import run_as
        if args and str(args[0]) == CARGO:   # the agent cannot read the signed-in user's toolchain
            args = [str(AGENT_CARGO), *args[1:]]
        return run_as(args, cwd, env if env is not None else cargo_env(TARGETS / "target-misc"), timeout,
                      input=input)
    if not RUN_AS:
        if os.name == "nt":   # keep the desktop responsive while builds and tests run
            p = subprocess.run(args, cwd=cwd, env=env, timeout=timeout, input=input, capture_output=True,
                               creationflags=subprocess.BELOW_NORMAL_PRIORITY_CLASS)
            return p
        return sh(args, cwd=cwd, env=env, timeout=timeout, check=False, input=input)
    wrapped = ["sudo", "-n", "-u", RUN_AS, "--", "/usr/bin/env", "-i", *[f"{k}={v}" for k, v in env.items()],
               "/usr/bin/timeout", "-k", "10", str(int(timeout)),
               "/bin/sh", "-c", 'umask 002 && exec "$@"', "sh", *args]
    p = sh(wrapped, cwd=cwd, timeout=timeout + 60, check=False, input=input)
    if p.returncode == 124:
        raise subprocess.TimeoutExpired(args, timeout)
    return p


def kill_agent_processes() -> None:
    """Leftovers of an earlier run (a test that never exits) must not leak into the next one."""
    # On Windows each run_code call already kills its whole process tree (a job object).
    if RUN_AS and not WIN_AGENT:
        sh(["sudo", "-n", "-u", RUN_AS, "--", "pkill", "-KILL", "-u", RUN_AS], check=False)


def git(*args: str, cwd: Path = REPO, input: bytes | None = None, check: bool = True) -> str:
    return sh(["git", *args], cwd=cwd, input=input, check=check).stdout.decode(errors="replace")


KEEP_ENV = {"SYSTEMROOT", "WINDIR", "TEMP", "TMP", "USERPROFILE", "HOMEDRIVE", "HOMEPATH", "HOME",
            "APPDATA", "LOCALAPPDATA", "PROGRAMDATA", "PROGRAMFILES", "PROGRAMFILES(X86)", "COMSPEC",
            "PATHEXT", "NUMBER_OF_PROCESSORS", "PROCESSOR_ARCHITECTURE", "OS", "USERNAME",
            "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN", "LANG"}


def cargo_env(target_dir: Path) -> dict:
    """Offline cargo with a per-worker target dir (reused across tasks, so builds are incremental).

    The environment is built from a whitelist with a fixed PATH, not inherited: just's tests
    look up `sh`, PowerShell and other interpreters, so validation and grading must see the same
    environment whether they were started from Git Bash, PowerShell or a detached process."""
    env = {k: v for k, v in os.environ.items() if k.upper() in KEEP_ENV}
    if os.name == "nt":
        sysroot = os.environ.get("SYSTEMROOT", r"C:\Windows")
        path = [str(CARGO_HOME_BIN)] + ([str(GIT_USR_BIN)] if GIT_USR_BIN else []) + [
            rf"{sysroot}\System32", sysroot, rf"{sysroot}\System32\Wbem",
            rf"{sysroot}\System32\WindowsPowerShell\v1.0"]
    else:
        path = [str(CARGO_HOME_BIN), "/usr/local/bin", "/usr/bin", "/bin"]
    # cargo's tests check for a `git` executable (without one every git-related test's output gets
    # a warning); just's environment stays as it was. cargo's target dirs are named target-cargo-*.
    if GIT_CMD and "cargo" in target_dir.name:
        path.insert(2 if GIT_USR_BIN else 1, str(GIT_CMD))
    env["PATH"] = os.pathsep.join(path)
    if WIN_AGENT:   # nothing may point into the signed-in user's profile
        home = AGENT_ROOT / "home"
        env = {k: v for k, v in env.items() if k.upper() not in
               {"USERPROFILE", "HOMEDRIVE", "HOMEPATH", "HOME", "APPDATA", "LOCALAPPDATA", "TEMP", "TMP",
                "USERNAME", "CARGO_HOME", "RUSTUP_HOME", "RUSTUP_TOOLCHAIN"}}
        env["PATH"] = os.pathsep.join([str(AGENT_CARGO.parent)] + path[1:])
        env.update(USERPROFILE=str(home), HOME=str(home), APPDATA=str(home / "AppData" / "Roaming"),
                   LOCALAPPDATA=str(home / "AppData" / "Local"), TEMP=str(AGENT_ROOT / "tmp"),
                   TMP=str(AGENT_ROOT / "tmp"), USERNAME=RUN_AS, CARGO_HOME=AGENT_CARGO_HOME)
    elif RUN_AS:
        env.update(HOME=f"/home/{RUN_AS}", USER=RUN_AS, LOGNAME=RUN_AS, LANG="C.UTF-8",
                   XDG_RUNTIME_DIR=f"/srv/bench/xdg-{RUN_AS}")   # made by sandbox/setup.sh
        if AGENT_CARGO_HOME:
            env["CARGO_HOME"] = AGENT_CARGO_HOME
    env["CARGO_TARGET_DIR"] = str(target_dir)
    env["CARGO_NET_OFFLINE"] = "true"
    # cargo's own tests drop every CARGO_* variable they inherit, so a CARGO_TERM_COLOR here
    # would also remove the `always` its snapshot tests set: about 380 of them failed.
    if "cargo" not in target_dir.name:
        env["CARGO_TERM_COLOR"] = "never"
    env.pop("RUSTFLAGS", None)
    # Load limit (BENCH_JOBS, default 2): parallel compiler jobs and test threads. The dev PC
    # crashed twice under sustained full load, so builds and tests stay well below its 8 cores.
    jobs = os.environ.get("BENCH_JOBS", "2")
    env["CARGO_BUILD_JOBS"] = jobs
    env["RUST_TEST_THREADS"] = jobs
    return env


# --- workspaces -------------------------------------------------------------------------------

def make_workspace(commit: str, dest: Path, repo: str = "just") -> Path:
    """A fresh copy of `commit` of `repos/<repo>` with a one-commit git repo: no history to peek at."""
    if dest.exists():
        rmtree(dest)
    dest.mkdir(parents=True)
    data = sh(["git", "archive", "--format=tar", commit], cwd=REPO.parent / repo).stdout
    with tarfile.open(fileobj=io.BytesIO(data)) as t:
        t.extractall(dest, filter="data")
    # `git archive` gives every file its commit's date. Cargo decides what to rebuild by mtime,
    # and a worker's target dir is shared across tasks, so an older commit's sources would look
    # older than what another task built there and be skipped: a stale build script or crate.
    # Files dated now are newer than every earlier build.
    now = time.time()
    for root, _, files in os.walk(dest):
        for f in files:
            try:
                os.utime(os.path.join(root, f), (now, now))
            except OSError:   # a dangling symlink
                pass
    if os.name == "nt":
        fix_symlinks(dest)
    if RUN_AS and not WIN_AGENT:   # the "data" filter drops group write; the agent's group needs it
        sh(["chmod", "-R", "g+rwX", str(dest)])
    for a in (["init", "-q"], ["add", "-A"],
              ["-c", "user.name=bench", "-c", "user.email=bench@localhost", "commit", "-q", "-m", "base"]):
        git(*a, cwd=dest)
    return dest


def fix_symlinks(dest: Path) -> None:
    """tarfile keeps a symlink's target as git stores it, with `/`. Windows cannot resolve such a
    link (canonicalize fails), so cargo's snapshot tests, whose `in` folders are links, all failed."""
    for root, dirs, files in os.walk(dest):
        for name in dirs + files:
            p = os.path.join(root, name)
            if not os.path.islink(p):
                continue
            target = os.readlink(p)
            if "/" not in target:
                continue
            is_dir = os.path.isdir(os.path.join(root, target))
            (os.rmdir if os.path.isdir(p) else os.unlink)(p)
            os.symlink(target.replace("/", "\\"), p, target_is_directory=is_dir)


def make_index(repo: str, commit: str, name: str) -> Path:
    """A rust-analyzer SCIP index of `commit` of `repos/<repo>`, at WORK/<name>/index.scip.

    rust-analyzer runs the crate's build scripts and proc macros, so it runs as the agent account
    (offline; dependencies must be in the agent's cargo cache) like any other code from the repo.
    It needs the std source (`rustup component add rust-src`) in the toolchain it uses."""
    ws = make_workspace(commit, WORK / name, repo)
    ra = AGENT_CARGO.parent / "rust-analyzer.exe" if WIN_AGENT else Path(shutil.which("rust-analyzer") or "rust-analyzer")
    r = run_code([str(ra), "scip", ".", "--output", "index.scip", "--num-threads", "2"],
                 cwd=ws, env=cargo_env(TARGETS / f"target-{name}"), timeout=3600)
    out = ws / "index.scip"
    if r.returncode != 0 or not out.exists():
        raise RuntimeError(f"rust-analyzer scip failed ({r.returncode}): " + r.stderr.decode(errors="replace")[-3000:])
    # Keep only the index: the source copy and the build scripts' output are not needed again.
    for x in ws.iterdir():
        if x != out:
            shutil.rmtree(x, ignore_errors=True) if x.is_dir() else x.unlink(missing_ok=True)
    shutil.rmtree(TARGETS / f"target-{name}", ignore_errors=True)
    return out


def apply_patch(ws: Path, patch: str) -> None:
    if patch.strip():
        git("apply", "--whitespace=nowarn", "-", cwd=ws, input=patch.encode())


def rmtree(p: Path) -> None:
    def onerr(func, path, _exc):
        os.chmod(path, 0o700)
        func(path)
    if sys.version_info >= (3, 12):
        shutil.rmtree(p, onexc=onerr)
    else:   # Python 3.11 has only the older, deprecated keyword
        shutil.rmtree(p, onerror=onerr)


# --- running the integration suite ------------------------------------------------------------

TEST_LINE = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)", re.M)


@dataclass
class SuiteResult:
    built: bool
    results: dict[str, str]          # test name -> ok | FAILED | ignored
    seconds: float
    log_tail: str

    def passed(self) -> set[str]:
        return {t for t, s in self.results.items() if s == "ok"}


def run_suite(ws: Path, target_dir: Path, timeout: float = 1800, filters: list[str] | None = None,
              exact: bool = False, test_bin: str = "integration") -> SuiteResult:
    """`cargo test --test <test_bin>` (`integration` for just, `testsuite` for cargo), parsed per
    test. A build failure counts every test as failed.

    `filters` are libtest name filters (substring, or full names with `exact`)."""
    import time
    env = cargo_env(target_dir)
    t0 = time.time()
    b = run_code([CARGO, "test", "--test", test_bin, "--no-run", "--quiet"], cwd=ws, env=env, timeout=timeout)
    if b.returncode != 0:
        return SuiteResult(False, {}, time.time() - t0, b.stderr.decode(errors="replace")[-4000:])
    # no --quiet here: libtest would print dots instead of one line per test
    base = [CARGO, "test", "--test", test_bin, "--"]
    tail = ["--exact"] if (filters and exact) else []
    # Windows starts a process as another user with a command line of at most 1024 characters
    # (CreateProcessWithLogonW): many filters (a change that touches 94 test modules) go in
    # several runs, and the results are merged.
    groups, cur = [], []
    for f in filters or []:
        if cur and len(subprocess.list2cmdline([str(a) for a in base + cur + [f] + tail])) > 900:
            groups.append(cur)
            cur = []
        cur.append(f)
    groups.append(cur)
    results, out = {}, ""
    for g in groups:
        p = run_code(base + g + tail, cwd=ws, env=env, timeout=timeout)
        o = p.stdout.decode(errors="replace")
        results.update({m.group(1): m.group(2) for m in TEST_LINE.finditer(o)})
        out += o + p.stderr.decode(errors="replace")
    return SuiteResult(True, results, time.time() - t0, out[-4000:])


def load_json(p: Path):
    return json.loads(p.read_text(encoding="utf-8"))


def save_json(p: Path, obj) -> None:
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(obj, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
