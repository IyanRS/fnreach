Plan for `set log-file := "path"`. Model it on `tempdir`, a string setting that is evaluated and later read at run time.

**Parser to runtime flow**
1. `src/keyword.rs`: add `LogFile` next to `Tempdir` (:41). The kebab-case spelling comes from the enum's existing handling, which I did not check.
2. `src/setting.rs`: add `LogFile(Expression)` to the enum (:4-35). Then extend the matches that list `Tempdir`: `is_default` (:62, returns false), `expressions_mut` (:74, so variables get resolved) and `Display` (:130).
3. `src/parser.rs:1722`: add `Keyword::LogFile => Some(Setting::LogFile(self.parse_expression()?))`, copying the `Tempdir` arm. `DotenvPath` has the same pattern at :1671.
4. `src/node.rs:321`: add `Setting::LogFile(value)` to the arm that lists `Setting::Tempdir(value)`, so the tree walk covers it.
5. `src/settings.rs:48`: add `pub(crate) log_file: Option<String>` to `Settings`. Its derive is `Default` and `Serialize` (:19), so `just --dump --dump-format json` output changes too.
6. `src/evaluator.rs:148-149`: add a `Setting::LogFile` arm that evaluates the expression into `settings.log_file`, copying the `Tempdir` arm. `DotenvPath` at :87 is the const-evaluation variant.
7. `Justfile::run` (`src/justfile.rs:190`) calls `evaluate_scopes` (:234), which builds the per-module `Settings`. `run_recipe` (:494) builds an `ExecutionContext` (:518) holding the module (`module.settings`). That context is passed to `Recipe::run`.

**Where to write the line**
Put it in `Recipe::run` (`src/recipe.rs:236`), just before `let start = Instant::now()` (:273). Its inputs are:
- `self.recipe_path()` (:255) for the name.
- `context.module.settings.log_file` for the path. `ExecutionContext::tempdir` reads settings the same way (`src/execution_context.rs:22-23`).
- `context.search.working_directory` to resolve relative paths, as `execution_context.rs:23` does for tempdir.

`Recipe::run` is the single choke point. Both `Justfile::run_recipe` calls it (`justfile.rs:557`): once for each invocation (:251) and once for each dependency through `run_dependencies` (:546 for priors, :567 for subsequents). So dependencies are covered with no extra work. `run_dependencies` is not shown past :599, so I assume it ends up calling `run_recipe`. Logging in `run_recipe` before `recipe.run` would also work, but it would miss the skip at :510.

Open the file with `OpenOptions::new().create(true).append(true)`. Write one line holding the recipe path and an RFC3339 or Unix timestamp. Add an `Error` variant for I/O failure, modelled on `TempdirIo` (`src/error.rs:328`, message at :1089). The `jobs.acquire()` guard (:246) is held there, so parallel recipes will not interleave writes badly. Use a single `write_all` call per line anyway.

**Other files**
- `README.md`, the grammar docs and the shell completions list the settings.
- `tests/` integration tests. Add a test with a dependency recipe and a relative path.
- `src/settings.rs` and the parser unit tests.

**Decision for you:** whether `--dry-run` and `--list` should log. `Recipe::run` is the choke point, but I did not check how dry-run suppresses execution.

Confidence: medium. I did not read `evaluator.rs:140-155`, `parser.rs`, `keyword.rs` or `node.rs` around the cited lines, and I did not verify the dry-run path or the kebab-case keyword derivation. I also did not check which docs and tests list the settings.