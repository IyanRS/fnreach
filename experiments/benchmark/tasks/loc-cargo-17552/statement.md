# `cargo install` from a directory-source-replaced registry fails for dependency-free crates

A user filed this issue against Cargo:

> ### Problem
>
> `cargo install`ing from a [directory source](https://doc.rust-lang.org/cargo/reference/source-replacement.html#directory-sources) fails for binary packages with no dependencies. It succeeds if the package has a dependency. This is a stable-to-stable regression first present in cargo 1.96.0.
>
> ### Steps
>
> 1. `$CARGO_HOME/config.toml`:
>   ```toml
>   [source.local]
>   directory = "/tmp/cargo-registry"
>   [source.crates-io]
>   replace-with = "local"
>   ```
> 2. `mkdir -p /tmp/cargo-registry && cd /tmp/cargo-registry`
> 3. `cargo new --lib --vcs=none my-lib && cargo new --bin --vcs=none my-bin`
> 4. `echo '{"files":{}}' > my-bin/.cargo-checksum.json` (and for my-lib)
> 5. `cargo +1.95.0 install my-bin && cargo uninstall my-bin` (succeeds)
> 6. `cargo +1.96.0 install my-bin && cargo uninstall my-bin` (fails)
> 7. edit `my-bin/Cargo.toml`:
>   ```diff
>    [dependencies]
>   +my-lib = "0.1.0"
>   ```
> 6. `cargo +1.96.0 install my-bin && cargo uninstall my-bin` (succeeds)
>
> ### Possible Solution(s)
>
> <details><summary>LLM analysis</summary>
>
> `DirectorySource::download()` (`src/cargo/sources/directory.rs`) looks up `self.packages` without calling `update()` — unlike `query()`, which lazily updates first. In `cargo install`, the package selected by `select_dep_pkg` is downloaded a *second* time through a fresh source instance during the compile step ("Installing my-bin v0.1.0" prints before the failure, so selection works). A dependency-free crate never triggers `query()` on that fresh instance, so `download()` hits an empty map. With ≥1 dependency, resolution queries the source and populates the map first — which is exactly the dep-free/dep-full split the script demonstrates. The async `Source`/`RegistryData` migration touching `directory.rs` landed in the regression window (April 2026, between 1.95.0 and 1.96.0), e.g. "Make download and finish_download async" (2026-04-18) — worth a bisect from there.
>
> </details>
>
> ### Notes
>
> LLM disclaimer: I ran into this issue and did initial repro minimization using an LLM. The reproduction provided here and issue report is non-LLM.
>
> ### Version
>
> ```text
> cargo 1.97.1 (c980f4866 2026-06-30)
> release: 1.97.1
> commit-hash: c980f4866141969fab6254a680546a277789d6f0
> commit-date: 2026-06-30
> host: x86_64-unknown-linux-gnu
> libgit2: 1.9.2 (sys:0.20.4 vendored)
> libcurl: 8.20.0-DEV (sys:0.4.88+curl-8.20.0 vendored ssl:OpenSSL/3.6.2)
> ssl: OpenSSL 3.6.2 7 Apr 2026
> os: Ubuntu 26.4.0 (resolute) [64-bit]
> ```

Find the source files in this checkout that need to change to fix this issue. Count only the
non-test source files a fix would edit (not files under `tests/`, and not documentation).

You do not need to change any code. When you are done, end your final reply with a fenced JSON
block that lists the files to change, most likely first, at most 5, as paths relative to the
repository root, for example:

```json
{"files": ["src/ops/example.rs"]}
```
