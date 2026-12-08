# Moving CARGO_HOME invalidates target caches

A user filed this issue against Cargo:

> ### Problem
>
> When the `CARGO_HOME` folder is moved to a new location, subsequent builds invalidate `target` folder caches because source file paths were updated. This is relevant in CI, where a cache folder can be placed in a new location for every build. If the path changes, there is no way to cache crates, so they must be rebuilt every time.
>
> ### Steps
>
> ```
> $ export CARGO_HOME=$(pwd)/home1
> $ cargo new foo
>      Created binary (application) `foo` package
> $ cd foo
> $ echo 'serde = "*"' >> Cargo.toml
> $ cargo build
>     Updating crates.io index
>   Downloaded serde v1.0.140
>   Downloaded 1 crate (76.4 KB) in 0.28s
>    Compiling serde v1.0.140
>    Compiling foo v0.1.0 (/private/tmp/repro/foo)
>     Finished dev [unoptimized + debuginfo] target(s) in 2m 33s
> $ cd ..
> $ mv home1 home2
> $ export CARGO_HOME=$(pwd)/home2
> $ cd foo
> $ cargo build
>    Compiling serde v1.0.140
>    Compiling foo v0.1.0 (/private/tmp/repro/foo)
>     Finished dev [unoptimized + debuginfo] target(s) in 4.74s
> ```
>
> Note that `serde` is built twice, after the `CARGO_HOME` folder is moved.
>
> ### Possible Solution(s)
>
> Perhaps it is possible to have the `CARGO_HOME` portion of crate build paths replaced with something that does not change?
>
> ### Notes
>
> _No response_
>
> ### Version
>
> _No response_

Find the source files in this checkout that need to change to fix this issue. Count only the
non-test source files a fix would edit (not files under `tests/`, and not documentation).

You do not need to change any code. When you are done, end your final reply with a fenced JSON
block that lists the files to change, most likely first, at most 5, as paths relative to the
repository root, for example:

```json
{"files": ["src/ops/example.rs"]}
```
