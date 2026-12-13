Plan for `set log-file := "path"`. Model it on `set tempdir`, which is a string setting that is read at run time. I only read the files cited below.

Parser to runtime flow
1. `Keyword` enum (src/keyword.rs:41 has `Tempdir`; `IgnoreComments` is at :27). Add `LogFile` with lexeme `log-file`. Extend the lexeme test near :74.
2. `Setting` enum (src/setting.rs:4-35). Add `LogFile(Expression)`. Extend these `match`es:
   - `is_default` (:38-67): add it with the `Tempdir` group, returning false.
   - `expressions_mut` (:69-84): add it to the `Tempdir` arm (:74) so the expression gets resolved.
   - `Display` (:105-142): add it to the arm at :127-133.
3. src/parser.rs:1722: add `Keyword::LogFile => Some(Setting::LogFile(self.parse_expression()?))`, next to the `Tempdir` arm. The `IgnoreComments` arm is at :1643.
4. src/node.rs:318-321: add `Setting::LogFile(value)` to the arm with `Tempdir`, so the tree-walk (`Node`) covers its expression.
5. `Settings` struct (src/settings.rs:20-53, derives `Serialize` and `Default`): add `pub(crate) log_file: Option<String>`. `tempdir: Option<String>` is at :48. `just --dump --dump-format json` serializes the struct, so JSON output and any JSON snapshot tests change.
6. `Evaluator::evaluate_sets` (src/evaluator.rs:61-62, building `Settings` from `Table<Set>`): add an arm like :148-151, `settings.log_file = Some(self.evaluate_string_const(&value, StringContextKind::Setting, &set.name)?)`.
7. Settings reach runtime through `ExecutionContext.module.settings`. The context is built per recipe in `Justfile::run_recipe` (src/justfile.rs:494, struct built at :518-525). The settings are then read in `Recipe::run` (src/recipe.rs:236) through `context.module.settings`, e.g. `is_script(&context.module.settings)` at :274. `ExecutionContext::tempdir` (src/execution_context.rs:14-38) shows the existing pattern: join `self.search.working_directory` with the setting value.

Where to write the line
Put it in `Recipe::run` (src/recipe.rs:236), right after the `loquacious` "running recipe" message (:252-257) and before the `Instant::now()` / `run_script` / `run_shell` dispatch (:273-278). Do not put it in `Justfile::run`.

Dependencies go through `run_dependencies` (src/justfile.rs:583), which calls `run_recipe` (:494), which calls `recipe.run` (:557). So `Recipe::run` runs for every recipe, including priors and subsequents. It also uses the recipe's own module's settings, which is right for `mod` recipes.

Details to handle
- Open with `OpenOptions::new().create(true).append(true)`, and write one line with `self.recipe_path()` (:255) and a timestamp.
- Skip the write when `config.dry_run` is set. I did not check how dry-run is exposed in `Config`.
- Add a helper to `ExecutionContext` for path resolution.
- Add a new `Error` variant in src/error.rs. `TempdirIo` at :328 and :1089 is the template. Both the enum and the `Display` arm need it.
- Add `Time` formatting. I did not check whether the crate has a time dependency, so it may need `std::time::SystemTime` with a Unix timestamp.

Docs and tests
- README setting table.
- Parser test in src/parser.rs.
- Integration test in tests/ (for example tests/settings.rs) covering a recipe with a dependency, a `mod` recipe, and a dry run.
- The JSON dump snapshot.

Confidence: medium. I did not verify the Error enum layout, Config's dry-run field, any existing time or date helper, tests/ structure, shell completion or grammar files that might list settings, or whether `mod` settings interact with imports.