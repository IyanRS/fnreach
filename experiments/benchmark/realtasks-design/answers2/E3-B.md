Defaults are already mostly lazy in just. They are not evaluated at parse, at listing, or when arguments are parsed. They are evaluated per recipe, right before that recipe runs. What is not lazy is the ordering inside `run_recipe`.

**When and where today**
- Parsing and listing only keep the `Expression`. `Parameter.default: Option<Expression>` is at src/parameter.rs:5. `Display` prints the source text (src/parameter.rs:88). Help text prints `[default: {default}]` unevaluated (src/usage.rs:205).
- Variable resolution checks default expressions against earlier parameters (src/unresolved_recipe.rs:28). Their variable references go into `recipe.variable_references`.
- Before any recipe runs, `Justfile::run` collects `variable_references` over the invoked recipes and their dependencies (src/justfile.rs:225-231). `evaluate_scopes` then evaluates those assignments eagerly (src/justfile.rs:235-246).
- `InvocationParser` leaves an omitted argument as an empty group. It only checks that a default exists, so there is no "missing argument" error (src/invocation_parser.rs:172).
- `Justfile::run` calls `run_recipe(&invocation.arguments, ...)` for each invocation (src/justfile.rs:250).
- `run_recipe` (src/justfile.rs:494) first checks the `Ran` mutex, so an already-run recipe is skipped (src/justfile.rs:507-511).
- It then calls `Evaluator::evaluate_parameters` (src/justfile.rs:528).
- For an empty argument, `evaluate_parameters` evaluates `parameter.default` via `evaluator.evaluate_value` (src/evaluator.rs:783-784). That is the one place defaults are evaluated.
- The same loop checks value count and pattern (src/evaluator.rs:801-806). It builds the `positional` Vec (src/evaluator.rs:808-812) and binds a `Binding` into the evaluator scope (src/evaluator.rs:821-835).
- It returns `(Scope, positional, env)`. `run_recipe` makes `scope = outer.child()` (src/justfile.rs:530). It passes `&scope`, `&env` and `&positional` to `Recipe::run` (src/justfile.rs:563-571), which reaches `run_script` and the line evaluators.

**What is eager today**
- Defaults (backticks, `env()` and so on) are evaluated before the confirm check (src/justfile.rs:540).
- They are also evaluated before the prior dependencies run (src/justfile.rs:548-557). A default therefore cannot observe a prior's side effects, and a failing default prevents the priors from running.
- They are evaluated in `--dry-run` too. I found no dry-run gate in `evaluate_parameters`. `settings.dry_run` only matters elsewhere, in src/settings.rs:97-112.
- Dependency arguments are evaluated in the dependent's evaluator at src/justfile.rs:~595-620. The callee's defaults are evaluated later, in the callee's own `run_recipe`. An argument expression that is empty becomes `Value::new()` (src/justfile.rs:610) and then triggers the default.

**What would have to change**
- `evaluate_parameters` would stop evaluating defaults eagerly. It would bind lazy bindings instead. Bindings already carry an `eager: false` field (src/evaluator.rs:824). The Binding, Scope and variable lookup code would need to evaluate a default on first use.
- The defaults would then be evaluated at first use.
- The up-front value checks (`check_value_count`, `check_pattern_match`, src/evaluator.rs:801-806) and the `positional` list for `$1` or `$@` need the value at once. They would have to be forced at the same point as now, or be skipped for defaults.
- `export` parameters and env building (`evaluator.env`) also need the value.

**Behaviour differences**
- Errors in a default (a failed backtick, a pattern mismatch) would show up only when the value is used. They would no longer stop the recipe before its priors run, and a never-used parameter would never error.
- The order of side effects would change relative to priors, `[confirm]` and `--dry-run` output.
- Dependencies with arguments would not change. Their arguments are still evaluated by the dependent, and the callee's default would just be deferred.
- Listing and `--usage` would not change, because they never evaluate defaults.

Confidence: medium. I did not read `Recipe::run`, `Scope::bind` or the evaluator lookup code, and I did not check whether anything gates backticks in dry-run.