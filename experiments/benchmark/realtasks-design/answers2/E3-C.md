Premise check: defaults are already evaluated lazily at the recipe level. They are never evaluated at parse, analysis or list time. What is eager is the timing within a recipe's run.

**Where and when today**
- A parameter's default is stored as an unevaluated `Option<Expression>` (src/parameter.rs:5). Parse-time only checks it (src/analyzer.rs:538) and resolves variable references (src/unresolved_recipe.rs:28).
- The invocation parser (src/invocation_parser.rs:76) makes one `Value::new()` per parameter. A parameter with a default may stay empty (src/invocation_parser.rs:172).
- Dependency arguments are evaluated in `Justfile::run_dependencies` (src/justfile.rs:604-637), by the parent's evaluator, at line 611 or 621. A dependency written without an argument is passed as an empty `Value` and not filled in here.
- `run_recipe` (src/justfile.rs:~500) is the only caller of `Evaluator::evaluate_parameters` (src/justfile.rs:528, definition src/evaluator.rs:746). The call is made for command-line recipes (src/justfile.rs:251) and for every dependency (src/justfile.rs:646, 658).
- The default is evaluated at src/evaluator.rs:782-784, only when the argument is empty. It runs with `Scope` = the module scope, plus earlier parameters bound at src/evaluator.rs:825 and the recipe's `[env]` attributes (src/evaluator.rs:761-773).
- The result is checked (src/evaluator.rs:807-811) and pushed into `positional` (src/evaluator.rs:813-817). It is bound in the returned `Scope`.
- `evaluate_parameters` returns `(Scope, positional, env)`. `run_recipe` takes a `scope.child()` (src/justfile.rs:530), then confirm (src/justfile.rs:540), prior dependencies (src/justfile.rs:546), `recipe.run(..., &env, ..., &positional, &scope)` (src/justfile.rs:557), and subsequent dependencies (src/justfile.rs:567).
- The `Ran` dedupe (src/justfile.rs:506, src/ran.rs:7) is keyed on the raw arguments. A default-using call (empty `Value`) and an explicit call with the same value are therefore separate runs.

**What would have to change**
"Truly lazy" would mean evaluating a default only when something reads it. The pieces involved are:
- `Binding` (`eager: false` at src/evaluator.rs:827).
- `Scope::bind` and the variable lookup in `Evaluator`.
- `check_value_count` and `check_pattern_match` (src/evaluator.rs:807-811), which need the value up front.
- `positional` and `env`, which are built before `recipe.run` and need every value.

The practical option is to move the default evaluation for a recipe's parameters so it happens after the prior dependencies, or to bind unevaluated defaults and evaluate them at first use. Either way you must touch `evaluate_parameters` (src/evaluator.rs:746-838) and the order in `run_recipe` (src/justfile.rs:527-565), and thread an evaluator into `Recipe::run`.

**Behaviour that would differ**
- Errors: today a failing default aborts before confirm (src/justfile.rs:540), before priors run, and before the body. Late evaluation would fail after priors have already run. Pattern and count errors would move the same way.
- Dependencies with arguments: today arguments are evaluated eagerly in the parent (src/justfile.rs:611, 621), and an omitted one defaults inside the child's `run_recipe`. Lazy defaults would make shadowing, `{{param}}` interpolation and dependency args that reference parameters order-dependent.
- `--dry-run`: I found no `dry_run` check around parameter evaluation. Defaults, including backtick or function defaults with side effects, are evaluated even in a dry run. A lazy scheme that skipped evaluation would stop that.
- Listing: the default is printed as source text (src/parameter.rs:88, src/usage.rs:205), not evaluated, so listing would not change.

Confidence: medium. I did not verify how `Recipe::run` and `recipe.confirm` use `evaluator.scope`, how dry-run behaves in `recipe.rs`, `--evaluate`/`--show`, shell-completion paths, or the `lists` setting.