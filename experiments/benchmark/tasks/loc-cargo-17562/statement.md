# Rustup proxy slowdown with Rust-Analyzer

A user filed this issue against Cargo:

> ### Problem
>
> When Rust-Analyzer runs cargo, then it goes through the rustup proxy. Then, the rustup proxy checks which rust toolchain needs to be used. It then calls the correct version of cargo or rustc.
>
> However, this rustup proxy comes with a quite a bit of overhead. Luckily cargo implements a fast path to skip the proxy for subsequent calls.
>
> https://github.com/rust-lang/cargo/blob/cc74001909309fff5322b4d91c29c31ef6139df7/src/context/mod.rs#L1831-L1871
>
> However, Rust-Analyzer does something that breaks this fast path. It sets the `RUSTUP_TOOLCHAIN` to an **absolute path**. Thus causing a profile that looks like this
>
> <img width="1485" height="911" alt="Image" src="https://github.com/user-attachments/assets/ca1d7074-a603-4bba-982d-c255c83656e9" />
>
> ### Steps
>
> *Quick steps*
> 1. Set your `RUSTUP_TOOLCHAIN` environment variable to the **absolute path** of one of your Rust toolchains. For example, mine is set to `%RUSTUP_HOME%\toolchains\nightly-x86_64-pc-windows-msvc`
> 2. Grab a profiler that can trace process creations
> 3. Open a random Rust project, edit a file, run `cargo check`
> 5. Inspect the profile. There should be calls to the `rustup` proxy under the cargo process.
>
> *Original steps that I did*
> 1. Start up a profiler, such as [buildprof](https://github.com/lalitMaganti/buildprof) or [What The Fork](https://danielchasehooper.com/wtf/)
> 2. Start Rust Analyzer (e.g. tell buildprof to start vscode and then open a rust project)
> 3. Edit a file
> 4. Rust Analyzer triggers `cargo check`
> 5. Inspect the profile. There should be a ton of nested calls to `rustup` under the cargo process.
>
> ### Possible Solution(s)
>
> Add support for toolchain paths. There is a comment right there that simply says that toolchain paths are currently not supported.
> https://github.com/rust-lang/cargo/blob/cc74001909309fff5322b4d91c29c31ef6139df7/src/context/mod.rs#L1845
>
> ### Notes
>
> See PR https://github.com/rust-lang/cargo/pull/11917 for info about the fast path. Apparently setting the `RUSTUP_TOOLCHAIN` environment variable to an absolute path was never brought up.
>
> ### Version
>
> ```text
> ~> cargo version --verbose
> cargo 1.100.0-nightly (495c385d0 2026-09-16)
> release: 1.100.0-nightly
> commit-hash: 495c385d0875c4ba51eb72ea0448a2d4c018b8d4
> commit-date: 2026-09-16
> host: x86_64-pc-windows-msvc
> libgit2: 1.9.6 (sys:0.21.0 vendored)
> libcurl: 8.21.0-DEV (sys:0.4.90+curl-8.21.0 vendored ssl:Schannel)
> os: Windows 10.0.26200 (Windows 11 Core) [64-bit]
> ```

Find the source files in this checkout that need to change to fix this issue. Count only the
non-test source files a fix would edit (not files under `tests/`, and not documentation).

You do not need to change any code. When you are done, end your final reply with a fenced JSON
block that lists the files to change, most likely first, at most 5, as paths relative to the
repository root, for example:

```json
{"files": ["src/ops/example.rs"]}
```
