# `cargo::unused_dependencies` false positive under `cargo test` when the lib produces no rlib

A user filed this issue against Cargo:

> ### Problem
>
> `cargo test` reports a dependency as unused when the bin target does not use it, but the lib target does, if the lib `crate-type = ["staticlib"]`.
>
> ### Steps
>
> # Minimal repro files
>
> ## `Cargo.toml`
> ```
> [package]
> name = "repro"
> edition = "2024"
>
> [lib]
> crate-type = ["staticlib"]
>
> [dependencies]
> itoa = "1"
> ```
>
> ## `src/lib.rs`
> ```
> pub fn repro_len() -> usize {
>     itoa::Buffer::new().format(42u32).len()
> }
> ```
>
> ## `src/main.rs`
> ```
> fn main() {}
> ```
>
> # Results
> ```
> $ cargo +nightly test --no-run
> warning: unused dependency `itoa`
>  --> Cargo.toml:9:1
>   |
> 9 | itoa = "1"
>   | ^^^^^^^^^^
>   |
>   = note: `cargo::unused_dependencies` is set to `warn` by default
> help: consider removing the dependency on `itoa`
> help: to still use for development builds, move to `dev-dependencies`
> ```
>
> # Expected
>
> no warning, `src/lib.rs` uses itoa (in a public function). The [`unused_dependencies` docs](https://doc.rust-lang.org/cargo/reference/lints.html#unused_dependencies) states:
> > Checks for dependencies that are not used by **any** of the cargo targets.
>
> ### Possible Solution(s)
>
> _No response_
>
> ### Notes
>
> _No response_
>
> ### Version
>
> ```text
> This warning is emitted since `nightly-2026-09-03`, and newer
> ```

Find the source files in this checkout that need to change to fix this issue. Count only the
non-test source files a fix would edit (not files under `tests/`, and not documentation).

You do not need to change any code. When you are done, end your final reply with a fenced JSON
block that lists the files to change, most likely first, at most 5, as paths relative to the
repository root, for example:

```json
{"files": ["src/ops/example.rs"]}
```
