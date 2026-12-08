# OUT_DIR is also set when running the program

A user filed this issue against Cargo:

> The docs for `OUT_DIR` say (emphasis mine)
>
> > If the package has a build script, this is set to the folder where the build script should place its output. See below for more information. **(Only set during compilation.)**
>
> However, [in actuality](https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&gist=d69cb85aaf815acf8886bc467a26edaf), the environment variable is also set when the program is executed.
>
> Either the docs should be adjusted to match the actual behavior, or the actual behavior should be adjusted to match the docs.

Find the source files in this checkout that need to change to fix this issue. Count only the
non-test source files a fix would edit (not files under `tests/`, and not documentation).

You do not need to change any code. When you are done, end your final reply with a fenced JSON
block that lists the files to change, most likely first, at most 5, as paths relative to the
repository root, for example:

```json
{"files": ["src/ops/example.rs"]}
```
