# "error: path too long" on Windows when doing "cargo install --git"

A user filed this issue against Cargo:

> *[View all comments](https://triagebot.infra.rust-lang.org/gh-comments/rust-lang/cargo/issues/13020)*
>
> ### Problem
>
> When attempting to install a crate via git, the checkout process gets to 48% and then errors out with "error: path too long".
>
> ### Steps
>
> 1. Run Windows
> 2. Run `cargo install --git https://github.com/web-infra-dev/rspack`
>
> ### Possible Solution(s)
>
> _No response_
>
> ### Notes
>
> This repo probably doesn't even work, especially since I don't see a binary if I manually check it out and try to build it. However I'm opening this issue because it's very reproducible and the error is generated very early on.
>
> ### Version
>
> ```text
> cargo 1.74.0 (ecb9851af 2023-10-18)
> release: 1.74.0
> commit-hash: ecb9851afd3095e988daaa35a48bc7f3cb748e04
> commit-date: 2023-10-18
> host: x86_64-pc-windows-msvc
> libgit2: 1.7.1 (sys:0.18.0 vendored)
> libcurl: 8.4.0-DEV (sys:0.4.68+curl-8.4.0 vendored ssl:Schannel)
> os: Windows 10.0.22621 (Windows 11 Professional) [64-bit]
>
> Also tested on:
>
> cargo 1.75.0-nightly (8eb8acbb1 2023-10-17)
> release: 1.75.0-nightly
> commit-hash: 8eb8acbb116e7923ea2ce33a50109933ed5ab375
> commit-date: 2023-10-17
> host: x86_64-pc-windows-msvc
> libgit2: 1.7.1 (sys:0.18.1 vendored)
> libcurl: 8.4.0-DEV (sys:0.4.68+curl-8.4.0 vendored ssl:Schannel)
> os: Windows 10.0.22621 (Windows 11 Professional) [64-bit]
> ```

Find the source files in this checkout that need to change to fix this issue. Count only the
non-test source files a fix would edit (not files under `tests/`, and not documentation).

You do not need to change any code. When you are done, end your final reply with a fenced JSON
block that lists the files to change, most likely first, at most 5, as paths relative to the
repository root, for example:

```json
{"files": ["src/ops/example.rs"]}
```
