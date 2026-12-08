# Cargo scripts ignore frontmatter when the file starts with a UTF-8 BOM

A user filed this issue against Cargo:

> ### Problem
>
> Unlike `rustc`, Cargo's `ScriptSource::parse` does not skip a leading UTF-8 byte order mark (BOM) before parsing the shebang or frontmatter of a Rust script.
>
> As a result, embedded manifests are silently ignored when script files are saved with a BOM. This can occur with editors such as Notepad or Visual Studio, or when using `Out-File -Encoding utf8` in Windows PowerShell 5.1.
>
> ### Steps to reproduce
>
> 1. Create a Rust script named `foo.rs` containing frontmatter with an external dependency.
> 2. Save the file using UTF-8 with BOM.
> 3. Run `cargo +nightly -Zscript foo.rs`.
> 4. Alternatively, try adding a dependency using `cargo +nightly -Zscript add --manifest-path foo.rs serde`.
>
> ### Actual behavior
>
> - `cargo -Zscript` ignores the embedded manifest, resulting in missing dependencies (`error[E0433]: cannot find module or crate`) and an unspecified package edition.
> - `cargo -Zscript add` does not recognize the existing frontmatter and inserts a second one before the BOM.
> - The resulting source file is rejected by `rustc` with `unknown start of token: \u{feff}`.
>
> ### Expected behavior
>
> Cargo should handle a leading UTF-8 BOM consistently with `rustc`, as documented in the Rust Reference's [Input format](https://doc.rust-lang.org/reference/input-format.html).
>
> - Existing frontmatter and shebangs should be recognized.
> - Embedded dependencies and package configuration should be respected.
> - Manifest modifications should preserve the BOM.
> - Newly inserted frontmatter should be placed after the BOM.
>
> ### Root cause
>
> `ScriptSource::parse` does not account for a leading UTF-8 BOM before attempting to identify the shebang or frontmatter, unlike the input preprocessing performed by `rustc`.
>
> ### Suggested solution
>
> Skip the leading BOM during parsing while keeping span offsets relative to the original file contents. This ensures that manifest editing preserves the BOM and that newly inserted frontmatter is positioned correctly.
>
> A fix is in #17806.
>
> ---
>
> 🤖 **LLM involvement:** An LLM-based coding assistant was used to identify the bug, develop a reproducer, and draft this report. The findings were reviewed and validated locally by a human.

Find the source files in this checkout that need to change to fix this issue. Count only the
non-test source files a fix would edit (not files under `tests/`, and not documentation).

You do not need to change any code. When you are done, end your final reply with a fenced JSON
block that lists the files to change, most likely first, at most 5, as paths relative to the
repository root, for example:

```json
{"files": ["src/ops/example.rs"]}
```
