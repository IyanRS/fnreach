# Which functions can write to the filesystem?

For each function below, answer whether calling it can write to the filesystem.

Writing to the filesystem means creating, writing to, truncating, renaming or deleting a file or directory, temporary ones included. Opening a file in a mode that may create it counts. Reading, listing and checking metadata do not.

Functions:

- `Subcommand::init` (src/subcommand.rs)
- `Subcommand::format_file` (src/subcommand.rs)
- `Subcommand::clean` (src/subcommand.rs)
- `Subcommand::edit` (src/subcommand.rs)
- `Compiler::compile` (src/compiler.rs)
- `Completer::complete_recipe` (src/completer.rs)
- `Cache::status` (src/cache.rs)
- `Subcommand::dump` (src/subcommand.rs)
- `Subcommand::list` (src/subcommand.rs)
- `Config::command_color_stderr` (src/config.rs)

Rules:
- "Can" means: there is some input, configuration, command line or justfile for which it happens.
- Follow calls transitively: a function counts if anything it calls (inside `just` or in a library it uses) does it.
- Count only what the `just` process itself does, not what a child process it starts might do.
- Consider every target platform: code under `#[cfg(windows)]`, `#[cfg(unix)]` and so on counts.
- Ignore test-only code (`#[cfg(test)]`, `tests/`).

You do not need to change any code. When you are done, end your final reply with a fenced JSON block that maps each function, written exactly as listed, to `true` or `false`, for example:

```json
{"Subcommand::init": true, "Subcommand::format_file": true, ...}
```
