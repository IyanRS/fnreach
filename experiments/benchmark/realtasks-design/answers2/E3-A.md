Premise check: in this checkout, defaults already look lazy at the recipe level. Nothing evaluates them at parse, analysis, or invocation-parse time. They are evaluated per recipe, just before it runs.

**Where and when defaults are evaluated today**
- `Parameter.default` is an unevaluated `Option<Expression>` (parameter.rs:5). The analyzer only checks ordering, in that a required parameter after a defaulted one is an error (analyzer.rs:526-540).
- The invocation parser only checks presence. A parameter with a default, or a star or flag parameter, may be omitted (invocation_parser.rs:172). It leaves an empty `Value` in `arguments`. A missing required parameter gives `PositionalArgumentCountMismatch` or `MissingOption` (invocation_parser.rs:176-211).
- Evaluation happens in `Evaluator::evaluate_parameters` (evaluator.rs:746). If `argument.elements().is_empty()` and a default exists, it calls `evaluator.evaluate_value(default)` (evaluator.rs:782-784). Non-empty arguments are used as given, or go through `parameter.value` for options (evaluator.rs:793-805).
- The caller is `Justfile::run_recipe` (justfile.rs:494, call at 527-528). It runs after the `ran` mutex check (justfile.rs:506-512) and before `recipe.confirm` (540), the prior dependencies (546), and `recipe.run` (557).

**Flow to execution**
- `evaluate_parameters` returns `(Scope, positional Vec<String>, env BTreeMap)` (evaluator.rs:752, 838). Each parameter is checked with `check_value_count` and `check_pattern_match` (807-811), then bound into the scope via `Binding` (825-835).
- `run_recipe` takes `outer.child()` as the recipe scope (justfile.rs:530). It passes `positional`, `env`, and `&scope` to `recipe.run` (justfile.rs:557-565). The `$1`-style args and exports come from there.
- Dependency arguments are evaluated in the dependent's evaluator (justfile.rs:604-637). They are passed as non-empty values, or as an empty group when the dependency omits an argument. The dependency's own `run_recipe` then fills in defaults.

**What lazier evaluation would mean**
- Defaults are already evaluated only when the recipe is about to run. So "lazy" would have to mean something finer, such as evaluating a default only when the parameter is first referenced. That would need `Binding` to be lazy. `eager: false` already exists at evaluator.rs:827, so some lazy-binding machinery is there, but I did not trace how it is used.
- `evaluate_parameters` would have to stop evaluating defaults eagerly (evaluator.rs:783).
- The positional list built at evaluator.rs:813-817 needs concrete values for `$1` and for the command's arguments. Lazy defaults would conflict with that.
- `check_value_count` and `check_pattern_match` (evaluator.rs:807-811) validate defaults today. They would have to be deferred or skipped.
- The `ran` key (ran.rs:7-17) is the raw `arguments`. An omitted argument is an empty `Value`, so a dependency called with an explicit value equal to the default does not dedupe against one that omits it. That is the same today.

**Behaviour differences, as far as I traced them**
- Errors: a failing default, such as a bad backtick or an undefined variable, currently fails the whole recipe before its prior dependencies and confirm run (justfile.rs:527-546). A lazier scheme would let those run first.
- `--dry-run`: `evaluate_parameters` runs before `recipe.run`, so defaults are evaluated even in dry-run. I did not check where dry-run is applied. Defaults with backticks may therefore run in dry-run today.
- Listing: `--list` and `--show` only print the default's source text (parameter.rs:88-89). They are unaffected.

Confidence: medium. I did not read `recipe.run`, `Scope::bind`, or the lazy-binding behaviour of `eager`. I did not check dry-run or backtick handling, or the CLI entry at justfile.rs:190.