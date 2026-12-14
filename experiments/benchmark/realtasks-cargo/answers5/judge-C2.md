# Judge (Opus 5.5) on C2-r5, blind

Scores: A 6 (plain), B 7 (fnreach), C 7.5 (plain), D 8.5 (fnreach). See key.json.

Correct answer: main (main.rs:26) -> cli::main (:62) -> Exec::infer (cli.rs:90, builtin_exec at
:480) -> exec.exec (:100) -> Exec::exec (:490) calls the builtin at :494 ("new" => new::exec,
commands/mod.rs:70) -> new::exec (new.rs:22): new_options :23, ops::new :25 -> cargo_new::new
(:404): get_name :406, "Creating" :407-408, path.exists() :410, check_path :417, check_name :421,
mk :432 (with_context :432-438 wraps only mk) -> mk (:724) writes Cargo.toml at :842. An existing
destination bails at :411-415. An invalid name: check_name; PackageName::new (:153) ->
validate_package_name -> validate_name (empty; leading digit; bad first or later character);
help appended; bails on keyword, build-dir conflict (bin only), `test`, Windows-reserved
(Windows only); only warns on std names, non-ASCII, uppercase.

- A 6: non-ASCII listed as a bail (it warns); expand_aliases call put at ~282 (it is :55);
  no PackageName rules; 4 wrong lines.
- B 7: no false claim; gives the expand_aliases lookup (:55, :287) as the dispatch step and never
  cites Exec::infer; no PackageName rules; bin-only and Windows-only conditions missed; 0 wrong
  lines.
- C 7.5: the most complete on which branches error and which warn; no PackageName rules; 6 wrong
  lines.
- D 8.5: the only answer with PackageName::new -> validate_package_name -> validate_name, the
  rejected characters and both messages; omits the warn-only cases and Exec::infer; 2 wrong
  lines.
