#!/usr/bin/env bash
# Checks the sandbox's isolation. Run as bench, after `wsl --terminate`:
#   wsl -d Ubuntu-24.04 -u bench -- bash -l ~/Rust-experiment/experiments/benchmark/sandbox/check.sh
# Every line must say "ok".
fails=0
ok()   { echo "ok    $1"; }
bad()  { echo "FAIL  $1"; fails=$((fails + 1)); }
as_agent() { sudo -n -u agent -- "$@" >/dev/null 2>&1; }

[ -e /mnt/c/Windows ] && bad "C: is mounted" || ok "C: is not mounted"
command -v cmd.exe >/dev/null 2>&1 && bad "Windows programs on PATH" || ok "no Windows programs on PATH"
as_agent cat /home/bench/.bench_env && bad "agent can read bench's files" || ok "agent cannot read /home/bench"
as_agent sudo -n true && bad "agent has sudo" || ok "agent has no sudo"
as_agent curl -sS -m 10 -o /dev/null https://api.anthropic.com && bad "agent has network" || ok "agent has no network"
as_agent curl -sS -m 10 -o /dev/null https://1.1.1.1 && bad "agent reaches IPs" || ok "agent cannot reach IPs"
curl -sS -m 10 -o /dev/null https://api.anthropic.com && ok "bench reaches the API" || bad "bench has no network"
as_agent sh -c 'python3 -c "import socket; s=socket.socket(); s.bind((\"127.0.0.1\", 0)); s.listen(); c=socket.create_connection(s.getsockname())"' \
    && ok "agent can use loopback" || bad "agent cannot use loopback"
as_agent touch /srv/bench/work/.agent-write && ok "agent can write the work dir" || bad "agent cannot write the work dir"
sudo -n -u agent rm -f /srv/bench/work/.agent-write
[ "${BENCH_SANDBOXED:-}" = 1 ] && [ "${BENCH_RUN_AS:-}" = agent ] && ok "bench's environment is set" || bad "bench's environment is not set (run with bash -l)"
sudo -n -u agent env RUSTUP_HOME=/opt/rustup /opt/cargo/bin/cargo --version >/dev/null 2>&1 && ok "agent can run cargo" || bad "agent cannot run cargo"
[ -x /opt/fxmap/bin/fxmap ] && ok "fxmap is installed" || bad "fxmap is missing"

echo "$fails failure(s)"
exit $fails
