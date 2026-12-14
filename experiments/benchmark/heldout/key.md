# Answer key for the held-out questions

Written from the source before the answers were judged. The judges score against it. Line numbers
are those of the copies in `D:\claude\lodbench-targets\heldout\`.

## H1 (tar: what `Archive::unpack` changes on disk, and whether it can land outside `dst`)

Must have:
- `_unpack` (src/archive.rs:219) creates `dst` with `create_dir_all` (archive.rs:221) and canonicalizes
  it (230). Directory entries are put off to the end and sorted in reverse (archive.rs:252-254).
- `unpack_in` (src/entry.rs:382): a `..` component skips the entry (`return Ok(false)`, ~415); root,
  prefix and `.` are dropped.
- `ensure_dir_created` (entry.rs:904): `create_dir_all` of missing parents (919), each one's parent
  first checked by `validate_inside_dst` (917).
- `validate_inside_dst` (entry.rs:924): canonicalizes the parent and requires `starts_with(dst)`;
  called on the entry's parent at entry.rs:437 before `unpack`.
- Directories: `create_dir` (entry.rs:448); an existing path is accepted only if it is a directory.
- Hard links: `fs::hard_link` (entry.rs:548); the link's source is checked with `validate_inside_dst`
  (543).
- Symlinks: `symlink` (entry.rs:560); with `overwrite`, `remove_file` then `symlink` (564). The
  target is NOT checked, so a symlink inside `dst` may point anywhere.
- Regular files: `OpenOptions::create_new` (entry.rs:647), with `overwrite` `remove_file` first (654);
  `io::copy` (667), `set_len` for sparse files (675).
- Metadata: mtime (588 for symlinks, 695 for files), ownership (only if preserve_ownerships),
  permissions (`set_perms`, ~818-843), xattrs (`set_xattrs`, 709, only if enabled).
- Outside `dst`: no write goes through a path outside `dst` in a single run: later entries under a
  planted symlink fail the canonical parent check. What does point outside is a symlink's target
  (dangling or not). A race (check then use) is a fair caveat.

Credit also: `create_new` does not follow an existing symlink at the final component.

## H2 (ignore: one invalid glob in a subdirectory's `.gitignore`)

Must have:
- The error: `GitignoreBuilder::add_line` (src/gitignore.rs:447) builds the glob and maps the failure
  to `Error::Glob` (~515-524).
- Other lines apply: `GitignoreBuilder::add` (gitignore.rs:392) loops over all lines, tags each error
  with path and line (416-417) and goes on; the valid globs are kept. `create_gitignore`
  (src/dir.rs:896) keeps the error (`maybe_push_ignore_io`, 920) and the matcher from `build()` (923);
  only if `build()` itself fails is the matcher emptied (925-928).
- Collected in `Ignore::add_child_path` (dir.rs:273) and returned by `add_child` (dir.rs:258) as
  `(Ignore, Option<Error>)`; several errors become `Error::Partial`.
- The walk does not stop: `Walk::next` (src/walk.rs ~1146-1149) sets `ent.err = err` and returns
  `Some(Ok(ent))`; the parallel walker does the same (walk.rs ~1509-1511).
- The caller sees an `Ok(DirEntry)` for that directory and reads the error with `DirEntry::error()`
  (walk.rs ~97); it is not an `Err` item, and if the caller never asks it is silent.

Credit also: when the directory itself is skipped, the error is dropped (walk.rs ~1142).

## H3 (ignore: the files a `WalkBuilder` walk reads to decide what to skip)

Must have, each with its reader and its off switch:
- `.ignore`: `create_gitignore` from `add_child_path` (dir.rs ~298-308); `ignore(false)` (walk.rs:823).
- `.gitignore`: dir.rs ~310-319; `git_ignore(false)` (walk.rs:848).
- `.git/info/exclude`: dir.rs ~323-335, git dir from `resolve_git_commondir` (dir.rs:941, which reads a
  `.git` file and `commondir` for worktrees); `git_exclude(false)` (walk.rs:859).
- The global gitignore (`core.excludesFile` from `~/.gitconfig` / `$XDG_CONFIG_HOME/git/config`, else
  `$XDG_CONFIG_HOME/git/ignore`): `build_global` (gitignore.rs:364) from `IgnoreBuilder::build` (dir.rs
  ~705-712); `git_global(false)` (walk.rs:837).
- The parents' ignore files: `add_parents` (dir.rs:182); `parents(false)` (walk.rs:812).
- Custom names (`add_custom_ignore_filename`, walk.rs:747), read at dir.rs ~285-297: no switch, read only
  when added.
- Files given to `add_ignore` (walk.rs:718): read once there, no switch.

Credit also: `standard_filters(false)` turns off the standard ones; `require_git` decides whether git's
files apply outside a repository.

## H4 (toml_edit: the duplicate key)

Must have:
- Chain: `DocumentMut::from_str` (src/document.rs:209-210) → `Document::from_str` (118-119) →
  `Document::parse` (25-28) → `parser::parse_document` (src/parser/mod.rs:17, calls `document` ~34) →
  `document::document` (src/parser/document.rs:21) → `State::capture_key_value` (called at 111, defined
  at 276) → `Entry::Occupied` (~327) → `ParseError::new("duplicate key")` with the second key's span and
  the first as context (~336-340).
- The caller gets `Err(TomlError)` with the message "duplicate key", its span on the second `a`;
  `Document::parse` returns the error held by the sink (document.rs:29-30); only the first error is kept
  (src/error.rs ~209-217).
- The other places: document.rs:323 (a dotted key into a table defined by a `[table]` header),
  379 (an `[[array]]` header over a key that is not an array of tables), 441 (a `[table]` header over an
  existing table or value), 540 (`descend_path`: a dotted key through a table defined explicitly);
  inline_table.rs:213 (dotted keys mixed in an inline table), 223 (`{a = 1, a = 2}`), 314
  (`descend_path` in an inline table).

## Round 2 (written while the runs were going, before reading any answer)

H5 (regex-automata): ast and hir errors (src/meta/regex.rs:3485, 3495; syntax config: nest_limit, unicode,
utf8...); the forward NFA (strategy.rs:472) and, when hybrid or dfa is on, the reverse NFA (520), failing on
the size limit (nfa/thompson/builder.rs:1306, `Config::nfa_size_limit`) or too many states; the PikeVM and
the bounded backtracker (`?` at strategy.rs:479-481) on a Unicode word boundary without the feature (the
backtracker skipped by `backtrack(false)`). Engines that turn into `None` instead: one-pass
(wrappers.rs:395), lazy DFA forward and reverse (593, 609), full DFA (887, 911) and the reverse ones; the
reverse strategies fall back to `Core` (strategy.rs:162-183).

H6 (h2): the limit is in tokio-util's `LengthDelimitedCodec` (set at codec/framed_read.rs:88-90, from
server.rs:386 and on SETTINGS ack); `map_err` (framed_read.rs:425-433) turns its error into
`library_go_away(FRAME_SIZE_ERROR)` (429); `poll2` -> `handle_poll2_result` (connection.rs:440) ->
`handle_go_away` (497): all streams errored, GOAWAY(FRAME_SIZE_ERROR, last processed id) queued and sent,
connection closed, no RST_STREAM; the driver gets `Err(h2::Error)` from `poll_accept`/`accept` (server.rs:426,
513) with reason FRAME_SIZE_ERROR.

H7 (clap_builder): `get_matches` -> `get_matches_from` -> `try_get_matches_from_mut` ... on `Err`
`e.exit()` (command.rs:763-765) -> `Error::exit` (error/mod.rs:245): `print` then `process::exit(exit_code)`.
`--help` -> `DisplayHelp`, `--version` -> `DisplayVersion`: stdout, exit 0; unknown argument ->
`UnknownArgument`: stderr, exit 2 (`stream` at error/mod.rs:222, `exit_code` at 233, codes in util/mod.rs:26,32).

H8 (h2): every connection error raised as `Error::GoAway` by the library and handled in `handle_go_away`:
frame decoding (PROTOCOL_ERROR, framed_read.rs:139-366; COMPRESSION_ERROR 340; FRAME_SIZE_ERROR 429), the
ENHANCE_YOUR_CALM cases (header list way too large 180/359, too many CONTINUATIONs 311, too many remote
resets recv.rs:896, too many internal resets streams.rs:1656/1705), stream-state and flow-control errors
(recv.rs, send.rs, state.rs, streams.rs), peer.rs:81/89, settings.rs:78, a failed `send_reset`
(connection.rs:456); and the NO_ERROR ones: idle close (connection.rs:289-293), no streams or references
left (243), the second GOAWAY of a graceful shutdown (560).
