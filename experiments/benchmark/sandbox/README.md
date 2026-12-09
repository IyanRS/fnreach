# Sandbox: WSL2 Ubuntu

Real-model runs execute code the model wrote (build scripts, and tests that run justfiles), so
they run in a WSL2 Ubuntu distro, not on Windows.

| What | How |
|---|---|
| No Windows files | `/etc/wsl.conf`: `automount` off, so `C:` is not mounted |
| No Windows programs | `/etc/wsl.conf`: `interop` off |
| Model code runs as `agent` | No sudo. Cannot read `/home/bench`, where the API key lives |
| `agent` has no network | iptables `owner` rule, applied at every boot: loopback only |
| Offline builds | Every task's dependencies are fetched into `agent`'s cargo cache during setup |
| VM limits | `%USERPROFILE%\.wslconfig`: 10 GB RAM, 8 cores, 4 GB swap, sparse disk |

## Steps

Before the restart (needs admin once):

```
wsl --install --no-distribution
```

After the restart:

```
wsl --install -d Ubuntu-24.04 --no-launch
wsl -d Ubuntu-24.04 -u root bash /mnt/c/Users/Proton/Documents/Rust-experiment/experiments/benchmark/sandbox/setup.sh
wsl --terminate Ubuntu-24.04
```

`setup.sh` installs packages and Rust, creates the users, copies the project into
`/home/bench/Rust-experiment`, builds `fxmap`, fetches dependencies, and writes the firewall and
`wsl.conf`. After `--terminate`, the distro restarts without Windows drives.

Then check the isolation. Every line must say `ok`:

```
wsl -d Ubuntu-24.04 -u bench --exec bash -l /home/bench/Rust-experiment/experiments/benchmark/sandbox/check.sh
```

## Using it

Run the harness as `bench` in a login shell, so `~/.bench_env` is loaded:

```
wsl -d Ubuntu-24.04 -u bench --exec bash -lc "cd ~/Rust-experiment/experiments/benchmark && python -m bench tasks"
```

- **`--exec`.** Without it, `wsl.exe` passes the command line through Linux's default shell first,
  so `$(...)` and globs expand before your `cd`.
- **Git Bash.** Set `MSYS_NO_PATHCONV=1`, or Git Bash rewrites `/home/...` arguments into Windows
  paths.
- **Copying files in.** The sandbox has no Windows drives, so pipe a tar. From Git Bash, in
  `experiments/benchmark`:
  `tar -cf - bench | wsl.exe -d Ubuntu-24.04 -u bench --exec tar -C /home/bench/Rust-experiment/experiments/benchmark -xf -`.
  Reverse the pipe to copy results (`tasks/`, `runs/`) out.

## Results of the first setup (2026-12-06)

- `setup.sh` ran through on the first attempt, and `check.sh` passed all 12 checks.
- Two fixes followed:
  - just's `runtime_directory()` test needs `XDG_RUNTIME_DIR`, which `env -i` dropped. The agent
    now gets `/srv/bench/xdg-agent`.
  - Validation counted `#[ignore]`d tests as failures in `gold_failed`. Only `FAILED` counts now.
