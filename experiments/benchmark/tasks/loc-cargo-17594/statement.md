# Unquoted [target.<triple>] rustflags are ignored for triples that contain a dot

A user filed this issue against Cargo:

> ### Problem
>
> The workaround for unquoted target triples containing a dot, introduced with #17536 to fix #17529, doesn't cover rustflags. And rustflags are a very important use case for such target configs, as they are used to set linker scripts for embedded targets.
>
> ### Steps
>
> 1. `git clone https://github.com/rp-rs/rp235x-project-template`
> 2. `cd rp235x-project-template`
> 3. `cargo +nightly build`
>
> This leads to an error message because the linker script is not included:
> ```
> [...]
>   = note: rust-lld: error: undefined symbol: __sidata
> [...]
> ```
>
> `cargo +stable build` works, because it doesn't include #17490 yet.
>
> ### Possible Solution(s)
>
> https://github.com/jannic-dev-forks/cargo/commit/0028d1a99130e621a3093a73aace079f9fa263a3 fixes the issue, but duplicates some code from #17536.
>
> https://github.com/jannic-dev-forks/cargo/commit/a712e7b2fb1e85db8c1ede3fa49daf7bcb1bbd2c looks a bit more elegant. But now, `target_cfg_tuple()` gets called multiple times, causing the warning message to be also printed multiple times:
> ```
> $ cargo build
> warning: reading config from `[target.thumbv8m.main-none-eabihf]`
>   |
>   = note: `[target.thumbv8m.main-none-eabihf]` will be ignored or error in a future version
>   = help: to configure `thumbv8m.main-none-eabihf`, quote the key like `[target."thumbv8m.main-none-eabihf"]`
> warning: reading config from `[target.thumbv8m.main-none-eabihf]`
>   |
>   = note: `[target.thumbv8m.main-none-eabihf]` will be ignored or error in a future version
>   = help: to configure `thumbv8m.main-none-eabihf`, quote the key like `[target."thumbv8m.main-none-eabihf"]`
> warning: reading config from `[target.thumbv8m.main-none-eabihf]`
>   |
>   = note: `[target.thumbv8m.main-none-eabihf]` will be ignored or error in a future version
>   = help: to configure `thumbv8m.main-none-eabihf`, quote the key like `[target."thumbv8m.main-none-eabihf"]`
> warning: reading config from `[target.thumbv8m.main-none-eabihf]`
>   |
>   = note: `[target.thumbv8m.main-none-eabihf]` will be ignored or error in a future version
>   = help: to configure `thumbv8m.main-none-eabihf`, quote the key like `[target."thumbv8m.main-none-eabihf"]`
>     Finished `dev` profile [optimized + debuginfo] target(s) in 0.17s
> ```
>
> ### Notes
>
> _No response_
>
> ### Version
>
> ```text
> cargo 1.101.0-nightly (3960fa69b 2026-10-12)
> release: 1.101.0-nightly
> commit-hash: 3960fa69bb617e3d93c4ddc087c1b32bf12ad907
> commit-date: 2026-10-12
> host: x86_64-unknown-linux-gnu
> libgit2: 1.9.6 (sys:0.21.0 vendored)
> libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
> ssl: OpenSSL 3.6.3 9 Jun 2026
> os: Debian 12.0.0 (bookworm) [64-bit]
>
> Also affects beta:
>
> cargo 1.100.0-beta.5 (7552a885e 2026-09-29)
> release: 1.100.0-beta.5
> commit-hash: 7552a885e7c68a5b5a3dfc5c158059983ac3efb7
> commit-date: 2026-09-29
> host: x86_64-unknown-linux-gnu
> libgit2: 1.9.6 (sys:0.21.0 vendored)
> libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:OpenSSL/3.6.3)
> ssl: OpenSSL 3.6.3 9 Jun 2026
> os: Debian 12.0.0 (bookworm) [64-bit]
> ```

Find the source files in this checkout that need to change to fix this issue. Count only the
non-test source files a fix would edit (not files under `tests/`, and not documentation).

You do not need to change any code. When you are done, end your final reply with a fenced JSON
block that lists the files to change, most likely first, at most 5, as paths relative to the
repository root, for example:

```json
{"files": ["src/ops/example.rs"]}
```
