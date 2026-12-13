Plan: add `set log-file := "path"`, modelled on the existing string setting `tempdir`.

**How a setting flows**
1. Lexer and parser: `Keyword` enum (src/keyword.rs:41, next to `Tempdir`). `Parser::parse_set` (src/parser.rs:1616) has a `match keyword`; add `Keyword::LogFile => Some(Setting::LogFile(self.parse_expression()?))` beside src/parser.rs:1722.
2. AST type: `Setting` enum (src/setting.rs:30). Add `LogFile(Expression)` to the three `Tempdir` or-patterns at src/setting.rs:62, 74 and 130. Line 62 is the bool match, 74 returns the expression, and 130 is the Display arm.
3. Tree dump for tests: src/node.rs:321 has another `Setting::Tempdir(value)` or-pattern. Add `LogFile` there.
4. Evaluation: `Evaluator::evaluate_sets` (src/evaluator.rs:59) matches every `Setting`, so a missing arm is a compile error. Add an arm like src/evaluator.rs:148-151: `settings.log_file = Some(self.evaluate_string_const(&value, StringContextKind::Setting, &set.name)?)`.
5. Resolved value: `Settings` struct (src/settings.rs:48 is `tempdir: Option<String>`). Add `log_file: Option<String>`.
6. Analyzer: `Analyzer` builds `Settings` from the sets, and src/analyzer.rs:153 and 235 already inspect settings. No change is expected, but check how it passes sets to `evaluate_sets`.
7. Docs: add a row to the settings table (README.md:4928) and a grammar line (GRAMMAR.md:101). Add parser and integration tests next to the one at src/parser.rs:3096.

**Where to write the line**
Put it at the top of `Recipe::run` (src/recipe.rs:236), just before `let start = Instant::now()` (src/recipe.rs:273).
- Dependencies are covered. `Justfile::run_recipe` calls `recipe.run` for the recipe itself (src/justfile.rs:557). `run_dependencies` calls it for prior and subsequent recipes (src/justfile.rs:546, 567), sequentially (src/justfile.rs:658) or in parallel (src/justfile.rs:644). Every path goes through `Recipe::run`.
- The settings are available there as `context.module.settings`, the same way `is_script(&context.module.settings)` reads them at src/recipe.rs:274.
- Use `chrono::Local::now()`, as src/recipe.rs:355 already does.
- Open the file with `OpenOptions::new().create(true).append(true)`.
- Resolve a relative path against `context.search.working_directory`, as `ExecutionContext::tempdir` does (src/execution_context.rs:20-23).
- Add an `Error` variant such as `LogFileIo` (see `TempdirIo` at src/error.rs:328), with its message arm next to src/error.rs:1089.
- Decide whether `--dry-run` should skip the write. `Recipe::run` is reached in dry-run too, so check `context.config.dry_run`.
- Parallel dependencies run on threads. One `writeln!` on an append-mode file is mostly atomic, but you could serialize it behind the `jobs` semaphore guard that `run` already holds (src/recipe.rs:246).
- Submodules have their own `Settings`, so the log applies per module.

Confidence: medium. I did not read the analyzer's settings construction, `Setting::Display` in full, the `Keyword` string mapping, or whether other `match`es over `Setting` exist elsewhere. I did not check `dry_run` field names or run any build.