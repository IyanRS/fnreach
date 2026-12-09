# Running the model's code as a separate Windows account

The benchmark runs code the model wrote (builds, `build.rs`, tests, `fxmap`). On Windows that code
runs as a standard local account, `lodagent`, in the background: nobody signs in to it, and the
harness keeps running as the signed-in user. No VM or hypervisor is involved.

What the account can and cannot do (checked by `python -m bench.wincheck`):

- It is a standard user (not an administrator).
- It cannot read the signed-in user's profile (`C:\Users\<you>`), where the repo, tasks and
  results live. The harness copies a workspace into `C:\lodbench\work` for each run.
- It has no outbound network: a Windows Firewall rule blocks all its outgoing connections.
  DNS lookups still work (Windows resolves names in a system service), so a test could leak a few
  bytes through a lookup; it cannot connect anywhere.
- It can write only `C:\lodbench\{work,cargo,home,tmp}`; the toolchain copy and `fxmap.exe` are
  read-only for it.
- Every command runs in a job object owned by the harness, at below-normal priority, so a
  timeout or a hung test kills the whole process tree.

## Setup (once)

1. `create-account.ps1`, elevated (it asks for admin rights): creates `lodagent`, asks you to
   choose its password, stores it in your Credential Manager (generic credential
   `lodbench-agent`; only your account can read it), and adds the firewall rule.
2. `setup-dirs.ps1`, not elevated: creates `C:\lodbench`, copies the Rust toolchain (without
   docs), the cargo registry cache and `target\release\fxmap.exe`, and sets the permissions.
   Run it again after `python -m bench prefetch`, a toolchain update or a `fxmap` rebuild.
3. `python -m bench.wincheck` with `BENCH_RUN_AS=lodagent`: every line must say `ok`.
4. Optional, for cargo's real-work tasks: cargo's test suite writes its test projects under the
   target dir, about 10 GB per full run. To keep target dirs off a small system disk, make a
   folder elsewhere that the agent can modify, the same way as `C:\lodbench\work`:
   `icacls D:\x /inheritance:r /grant:r "*S-1-5-18:(OI)(CI)F" "*S-1-5-32-544:(OI)(CI)F" "*<your SID>:(OI)(CI)F" "*<lodagent SID>:(OI)(CI)M"`,
   and set `BENCH_TARGET_ROOT=D:\x` for every `python -m bench` command.

Then run the benchmark with `BENCH_RUN_AS=lodagent` set (and `BENCH_JOBS`, default 2):

```
BENCH_RUN_AS=lodagent python -m bench run --model ... --ids ... --out runs/...
```

## Undo

```
Remove-LocalUser lodagent                                             # elevated
Remove-NetFirewallRule -DisplayName "lodbench: block lodagent outbound"  # elevated
cmdkey /delete:lodbench-agent
Remove-Item -Recurse -Force C:\lodbench
```

Windows may also have created `C:\Users\lodagent` (the account's profile) the first time a
process started as it; remove it in Settings > Accounts or with an elevated `Remove-Item`.
