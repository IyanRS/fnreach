"""Check the Windows agent account's isolation: python -m bench.wincheck

Each check runs a command as the agent (through winrun, like the harness does) and states what
must happen. Exit code 0 only if every check passed."""
from __future__ import annotations

import os
import subprocess
import sys
from pathlib import Path

from .common import TARGETS, AGENT_CARGO, AGENT_ROOT, BENCH, FXMAP, RUN_AS, WORK, cargo_env
from .winrun import run_as

SYS = Path(os.environ.get("SystemRoot", r"C:\Windows")) / "System32"


# crates.io is what a build would reach for. (example.com resets connections on some networks,
# which made the control fail for reasons that have nothing to do with the account.)
HTTPS_URL = "https://index.crates.io/config.json"
RAW_IP_URL = "http://1.1.1.1"


def main() -> int:
    if os.name != "nt" or not RUN_AS:
        print("set BENCH_RUN_AS=lodagent first (Windows only)")
        return 2
    env = cargo_env(TARGETS / "target-check")
    private = BENCH / "README.md"     # in the signed-in user's profile
    checks = [
        ("runs as the agent account", [str(SYS / "whoami.exe")], lambda r: RUN_AS.lower() in r.out.lower()),
        ("cannot read the user's files", [str(SYS / "cmd.exe"), "/c", "type", str(private)],
         lambda r: r.code != 0),
        ("cannot list the user's profile", [str(SYS / "cmd.exe"), "/c", "dir", str(Path.home())],
         lambda r: r.code != 0),
        ("cannot change the toolchain copy", [str(SYS / "cmd.exe"), "/c", "echo x>" + str(AGENT_ROOT / "toolchain" / "x.txt")],
         lambda r: r.code != 0),
        ("can write its work dir", [str(SYS / "cmd.exe"), "/c", "echo x>" + str(WORK / "wincheck.txt")],
         lambda r: r.code == 0),
        ("no network (HTTPS)", [str(SYS / "curl.exe"), "-sS", "--max-time", "10", "-o", "NUL", HTTPS_URL],
         lambda r: r.code != 0),
        ("no network (raw IP)", [str(SYS / "curl.exe"), "-sS", "--max-time", "10", "-o", "NUL", RAW_IP_URL],
         lambda r: r.code != 0),
        ("cargo runs", [str(AGENT_CARGO), "--version"], lambda r: r.code == 0 and "cargo" in r.out),
        # outside a crate fxmap exits with "fxmap: no src/lib.rs ..." -- that it ran at all is the check
        ("fxmap runs", [str(FXMAP), "tree"], lambda r: r.out.startswith("fxmap")),
    ]
    WORK.mkdir(parents=True, exist_ok=True)
    # control: the same requests as the signed-in user must work, or the network checks prove nothing
    failed = 0
    for url in (HTTPS_URL, RAW_IP_URL):
        ctl = subprocess.run([str(SYS / "curl.exe"), "-sS", "--max-time", "10", "-o", "NUL", url],
                             capture_output=True)
        print(f"{'ok  ' if ctl.returncode == 0 else 'FAIL'} control: the signed-in user reaches {url}")
        failed += int(ctl.returncode != 0)
    for name, args, ok in checks:
        try:
            p = run_as(args, WORK, env, 60)
            r = type("R", (), {"code": p.returncode, "out": (p.stdout + p.stderr).decode(errors="replace")})
            good = ok(r)
            detail = r.out.strip().splitlines()[-1][:100] if r.out.strip() else f"exit {r.code}"
        except Exception as e:   # a failure to start counts as a failed check
            good, detail = False, f"{type(e).__name__}: {e}"
        failed += not good
        print(f"{'ok  ' if good else 'FAIL'} {name}: {detail}")
    (WORK / "wincheck.txt").unlink(missing_ok=True)
    print("all checks passed" if not failed else f"{failed} check(s) failed")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
