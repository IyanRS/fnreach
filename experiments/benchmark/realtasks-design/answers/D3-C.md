Plan: add `log_file`, a string setting that works like `tempdir`. The `Tempdir` handling shows every place to touch.

**Files to change, following the setting from parser to runner**
1. `src/keyword.rs:41` (next to `Tempdir`): add `LogFile`. The keyword list at `src/setting.rs:~90` must also include it (it enumerates keywords).
2. `src/setting.rs`: add `LogFile(Expression)` to the enum (`:30`, beside `Tempdir`). Add it to the same or-patterns as `Tempdir` at `:62` (bool accessor, returns false), `:74` (`expressions_mut`) and `:130` (Display).
3. `src/parser.rs:1722`: in `parse_set`, add `Keyword::LogFile => Some(Setting::LogFile(self.parse_expression()?))`, next to `Keyword::Tempdir`. `parse_set` is at `:1616`.
4. `src/node.rs:321`: add `Setting::LogFile(value)` to the `Setting::Tempdir(value)` arm, so the tree output works. Parser tests are near `src/parser.rs:2970`.
5. `src/settings.rs:48`: add `pub(crate) log_file: Option<String>`. `Settings` derives `Default`, so nothing else is needed there. It also derives `Serialize` (the `dump` output), so check for JSON snapshot tests.
6. `src/evaluator.rs:148`: add `Setting::LogFile(value) => settings.log_file = Some(self.evaluate_string_const(&value, StringContextKind::Setting, &set.name)?)`, copied from the `Tempdir` arm.
7. `src/recipe.rs`: write the log line (see below).
8. Docs and tests: the README settings table, plus a test in `tests/` modelled on the existing tempdir tests.

**Flow:** `Parser::parse_set` builds `Setting`, and `Evaluator` (`src/evaluator.rs:84-150`) evaluates it into `Settings`. That is a field of each `Justfile`, which `ExecutionContext.module` points to (`src/execution_context.rs:6`). `Justfile::run` (`src/justfile.rs:190`) calls `run_recipe` (`:494`), which calls `Recipe::run` (`src/recipe.rs:236`) with that context. `Recipe::run` reads settings through `context.module.settings`, as `:274` does for `is_script`.

**Where to write the file**
- Put it in `Recipe::run`, just before the `let start = Instant::now();` at `src/recipe.rs:274`, so the recipe's start time is logged.
- Every recipe goes through `Recipe::run`. The direct call is at `src/justfile.rs:557`. Dependencies reach it via `run_dependencies` (`:583`), which calls it at `:658` (serial) and `:644` (parallel closure). The `choose` subcommand calls `Justfile::run` too (`src/subcommand.rs:372`).
- Writing in `Justfile::run` or `run_recipe` instead would not cover dependencies correctly.
- Use `context.module.settings.log_file`. A dependency in a submodule then uses its own module's setting, so decide whether that is wanted.
- The line is `OpenOptions::new().create(true).append(true).open(path)` plus `writeln!`. Use `self.recipe_path()` (used at `src/recipe.rs:248`) for the name and `chrono` for the time. `chrono` is already a dependency (`Cargo.toml:23`, used by `function.rs:291` `datetime`).
- Map I/O errors into a new `Error` variant. `Recipe::run` returns `RunResult`.
- Resolve a relative path against `context.working_directory()` (`src/execution_context.rs:44`) or against the justfile directory. Pick one and document it.
- Skip the write when dry-run (`config.dry_run`) is set.
- The parallel dependency path runs recipes concurrently. Appending one line per call is mostly fine, but build the line as a single string and do one `write_all`.

Confidence: medium. I did not check the dry-run handling (`config.dry_run`), the error enum, the existing tempdir tests, the exact keyword list at `src/setting.rs:90`, or the module-scoping behaviour. Nothing was built or run.