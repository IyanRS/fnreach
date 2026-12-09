#!/usr/bin/env bash
# One-time setup of the benchmark sandbox inside a fresh WSL2 Ubuntu 24.04. Run as root:
#
#   wsl -d Ubuntu-24.04 -u root bash /mnt/c/Users/Proton/Documents/Rust-experiment/experiments/benchmark/sandbox/setup.sh
#   wsl --terminate Ubuntu-24.04     # wsl.conf takes effect: no Windows drives, no Windows programs
#
# Layout:
#   bench   runs the harness and holds the API key (/home/bench is 700)
#   agent   runs the model's code (cargo, tests, fxmap): no sudo, no network but loopback
#   /home/bench/Rust-experiment   copy of the project (tasks, runs, repos/just)
#   /srv/bench/work               workspaces and target dirs, shared by both through group benchwork
#   /srv/bench/cargo-agent        agent's CARGO_HOME, with every task's dependencies fetched in advance
#   /opt/rustup, /opt/cargo       Rust toolchain, root-owned
#   /opt/fxmap/bin/fxmap              fxmap, built from the project
set -euo pipefail

SRC=${SRC:-/mnt/c/Users/Proton/Documents/Rust-experiment}
TOOLCHAIN=${TOOLCHAIN:-1.100.1}
ANTHROPIC_SDK=${ANTHROPIC_SDK:-anthropic==2.17.0}
EXP=/home/bench/Rust-experiment
BENCHDIR=$EXP/experiments/benchmark
RUST_ENV=(RUSTUP_HOME=/opt/rustup PATH=/opt/cargo/bin:/usr/local/bin:/usr/bin:/bin)

[ "$(id -u)" = 0 ] || { echo "run as root" >&2; exit 1; }
[ -d "$SRC/experiments/benchmark" ] || { echo "$SRC not found (Windows drives must still be mounted)" >&2; exit 1; }

echo "== packages"
export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -y -q build-essential pkg-config git python3 python3-venv iptables curl ca-certificates sudo

echo "== users"
id bench >/dev/null 2>&1 || useradd -m -s /bin/bash bench
id agent >/dev/null 2>&1 || useradd -m -s /bin/bash agent
groupadd -f benchwork
usermod -aG benchwork bench
usermod -aG benchwork agent
chmod 700 /home/bench
# bench may run commands as agent, and only as agent, without a password
echo 'bench ALL=(agent) NOPASSWD: ALL' > /etc/sudoers.d/bench-agent
chmod 440 /etc/sudoers.d/bench-agent
visudo -cf /etc/sudoers.d/bench-agent

echo "== shared dirs"
install -d -o bench -g benchwork -m 2770 /srv/bench /srv/bench/work /srv/bench/fetch
install -d -o agent -g agent -m 755 /srv/bench/cargo-agent
install -d -o agent -g agent -m 700 /srv/bench/xdg-agent   # XDG_RUNTIME_DIR for just's tests

echo "== Rust $TOOLCHAIN"
if [ ! -x /opt/cargo/bin/cargo ]; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o /tmp/rustup-init.sh
    env RUSTUP_HOME=/opt/rustup CARGO_HOME=/opt/cargo sh /tmp/rustup-init.sh -y --no-modify-path \
        --profile minimal --default-toolchain "$TOOLCHAIN" -c rustfmt -c clippy
    rm /tmp/rustup-init.sh
fi
chmod -R a+rX /opt/rustup /opt/cargo

echo "== project copy"
install -d -o bench -g bench -m 755 "$EXP"
tar -C "$SRC" --exclude=./target --exclude=./repos/just/target --exclude=./experiments/benchmark/work \
    --exclude='__pycache__' -cf - . | tar -C "$EXP" -xf -
chown -R bench:bench "$EXP"
sudo -u bench git config --global --add safe.directory '*'

echo "== fxmap"
sudo -u bench env "${RUST_ENV[@]}" CARGO_HOME=/home/bench/.cargo \
    cargo build --release --quiet --manifest-path "$EXP/Cargo.toml"
install -D -m 755 "$EXP/target/release/fxmap" /opt/fxmap/bin/fxmap

echo "== Python venv"
[ -x /home/bench/venv/bin/python ] || sudo -u bench python3 -m venv /home/bench/venv
sudo -u bench /home/bench/venv/bin/pip install -q "$ANTHROPIC_SDK"

echo "== dependencies of every task, fetched as agent (network is still open)"
sudo -u bench /home/bench/venv/bin/python - "$BENCHDIR" > /tmp/parents.txt <<'EOF'
import json, sys, pathlib
for p in sorted(pathlib.Path(sys.argv[1], "tasks").glob("*/task.json")):
    print(json.loads(p.read_text())["parent"])
EOF
declare -A seen=()
while read -r parent; do
    h=$(sudo -u bench git -C "$EXP/repos/just" show "$parent:Cargo.lock" | sha1sum | cut -c1-12)
    [ -n "${seen[$h]:-}" ] && continue
    seen[$h]=1
    d=/srv/bench/fetch/$h
    install -d -o bench -g benchwork -m 2770 "$d"
    sudo -u bench git -C "$EXP/repos/just" archive "$parent" | sudo -u bench tar -C "$d" -xf -
    chmod -R g+rwX "$d"
    sudo -u agent env "${RUST_ENV[@]}" CARGO_HOME=/srv/bench/cargo-agent \
        cargo fetch --quiet --manifest-path "$d/Cargo.toml"
done < /tmp/parents.txt
echo "fetched ${#seen[@]} distinct Cargo.lock files"
rm -rf /srv/bench/fetch/* /tmp/parents.txt

echo "== bench's environment"
cat > /home/bench/.bench_env <<'EOF'
# sourced by ~/.profile: the harness runs tools as agent, offline, in /srv/bench/work
export RUSTUP_HOME=/opt/rustup
export PATH=/home/bench/venv/bin:/opt/cargo/bin:$PATH
export BENCH_WORK=/srv/bench/work
export BENCH_FXMAP=/opt/fxmap/bin/fxmap
export BENCH_RUN_AS=agent
export BENCH_AGENT_CARGO_HOME=/srv/bench/cargo-agent
export BENCH_SANDBOXED=1
umask 002
EOF
chown bench:bench /home/bench/.bench_env
grep -q bench_env /home/bench/.profile || echo '. ~/.bench_env' >> /home/bench/.profile

echo "== firewall for agent (applied at every boot)"
cat > /usr/local/sbin/bench-firewall.sh <<'EOF'
#!/bin/sh
# agent may use loopback only
for ipt in iptables ip6tables; do
    $ipt -C OUTPUT -o lo -j ACCEPT 2>/dev/null || $ipt -I OUTPUT 1 -o lo -j ACCEPT
    $ipt -C OUTPUT -m owner --uid-owner agent -j REJECT 2>/dev/null || $ipt -A OUTPUT -m owner --uid-owner agent -j REJECT
done
EOF
chmod 755 /usr/local/sbin/bench-firewall.sh
/usr/local/sbin/bench-firewall.sh

echo "== wsl.conf (takes effect after: wsl --terminate Ubuntu-24.04)"
cat > /etc/wsl.conf <<'EOF'
[boot]
systemd=true
command=/usr/local/sbin/bench-firewall.sh

# no Windows drives inside the sandbox
[automount]
enabled=false
mountFsTab=false

# Linux cannot start Windows programs
[interop]
enabled=false
appendWindowsPath=false

[user]
default=bench
EOF

echo "== done. Now run from Windows: wsl --terminate Ubuntu-24.04"
