Premise check: in this checkout parameter defaults already look lazy at the recipe level. They are not evaluated at load or analysis time. They are evaluated when a recipe, or a dependency of it, is about to run. What "lazy" could still mean is later than that point, or only for the parameters that are used.

**Where defaults live and when they are evaluated today**
- `Parameter.default` is an unevaluated `Option<Expression>` (parameter.rs:5). The analyzer only checks its shape: required-after-default at analyzer.rs:526-540, and undefined variables or functions by resolution at unresolved_recipe.rs:28 (test at recipe_resolver.rs:208).
- The command line is turned into `Vec<Value>` groups, one per parameter, in invocation_parser.rs:155-191. A parameter with `default.is_some()`, a Star kind or a flag is allowed to have an empty group (invocation_parser.rs:172). The empty group means "use the default". It is not evaluated here.
- For dependencies, `Justfile::run_dependencies` evaluates only the dependency argument expressions (justfile.rs:605-636). Missing arguments stay empty and are passed to `run_recipe(&arguments, ...)` (justfile.rs:642-660).
- `run_recipe` (justfile.rs:494) takes the module scope (justfile.rs:514) and calls `Evaluator::evaluate_parameters` (justfile.rs:528). That function evaluates `[env]` attributes first (evaluator.rs:761-773). Then, for each parameter with an empty argument, it calls `evaluator.evaluate_value(default)` (evaluator.rs:781-784).
- The result is checked with `check_value_count` and `check_pattern_match` (evaluator.rs:807-811), pushed to `positional` (evaluator.rs:813-817), and bound in the evaluator's scope with `Binding` (evaluator.rs:825). It returns `(Scope, Vec<String>, env)`.
- `run_recipe` then makes a child scope (justfile.rs:530), runs the prior dependencies (justfile.rs:546), calls `recipe.run(..., &env, ..., &positional, &scope)` (justfile.rs:557), and runs the subsequent dependencies (justfile.rs:567).

**What would have to change for finer laziness**
- Pass 1: bind defaults as unevaluated thunks. `Binding` has an `eager: false` field (evaluator.rs:828) that could be the hook. This would also need `Scope` and variable lookup to evaluate on first use, with caching.
- Pass 2: `positional` (evaluator.rs:813) and the exported env need every value up front. Those would have to be forced when the recipe starts, or computed only when `positional-arguments` or `export` is in use.
- Pass 3: the checks at evaluator.rs:807-811 would move to the point of use.
- Dependency argument expressions are evaluated in the dependent's scope (justfile.rs:611), so they could see the default's value. That ordering would have to be kept.

**Behaviour differences**
- Errors: a failing default, such as a backtick or a bad function call, would only fail when the value is used. A pattern mismatch (evaluator.rs:810) would surface later too.
- Dependencies with arguments: today `dep` with a missing argument gets its default evaluated in its own `run_recipe`, so after its parents have run. `ran.mutex(recipe, arguments)` (justfile.rs:506) dedupes on the argument values. Empty arguments are distinct from the evaluated default, so the same recipe called with an explicit value equal to the default would run twice.
- `--dry-run`: I found no `config.dry_run` check in `run_recipe` or `evaluate_parameters`. The only uses are in settings.rs:97-112, so defaults are likely evaluated during a dry run today, and backticks would run. Real laziness would change that.
- Listing: `--list` and `--usage` print the default source text via `Display` (parameter.rs:88, usage.rs:205). They never evaluate defaults, so they would not change.

Confidence: medium. I did not read recipe.rs `run` (around line 380 onward), `Scope::bind` or lookup, the `Ran` type, or the `--show` and `--evaluate` paths. I also did not confirm that dry-run evaluates backticks.