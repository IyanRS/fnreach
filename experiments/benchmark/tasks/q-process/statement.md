# Which functions can start a child process?

For each function below, answer whether calling it can start a child process.

Starting a child process means actually running one (`spawn`, `output`, `status` or a wrapper around them). Only building a `std::process::Command` without running it does not count.

Functions:

- `Subcommand::edit` (src/subcommand.rs)
- `Subcommand::choose` (src/subcommand.rs)
- `Compiler::compile` (src/compiler.rs)
- `Config::command_color_stderr` (src/config.rs)
- `Executor::command` (src/executor.rs)
- `Completer::complete_recipe` (src/completer.rs)
- `Subcommand::clean` (src/subcommand.rs)
- `Subcommand::format_file` (src/subcommand.rs)
- `Justfile::run` (src/justfile.rs)
- `load_dotenv` (src/load_dotenv.rs)

Rules:
- "Can" means: there is some input, configuration, command line or justfile for which it happens.
- Follow calls transitively: a function counts if anything it calls (inside `just` or in a library it uses) does it.
- Count only what the `just` process itself does, not what a child process it starts might do.
- Consider every target platform: code under `#[cfg(windows)]`, `#[cfg(unix)]` and so on counts.
- Ignore test-only code (`#[cfg(test)]`, `tests/`).

You do not need to change any code. When you are done, end your final reply with a fenced JSON block that maps each function, written exactly as listed, to `true` or `false`, for example:

```json
{"Subcommand::edit": true, "Subcommand::choose": true, ...}
```
