# Held-out questions (written 2026-12-14, before fnreach was run on these crates)

Three crates fnreach had not been run on, copied from the local cargo registry (no download):
tar 0.4.46, ignore 0.4.26, toml_edit 0.25.12. The questions were written from the source with grep
and reads only, after the fnreach build a65d3c1 was frozen; fnreach is not changed while they run.

H1 (tar, effects): `Archive::unpack(dst)` (src/archive.rs). List every place where unpacking an
archive can create, write, change or delete something on the file system (file:line and what it
does), and for each say what check, if any, keeps it inside `dst`. Is there any change to the file
system that can land outside `dst`?

H2 (ignore, error path): a `.gitignore` in a subdirectory has one line that is not a valid glob.
During a walk built with `WalkBuilder` (src/walk.rs), what happens: which function produces the
error, do the other lines of that file still apply, does the walk stop, and how does the code that
iterates over the walk see the error? Give file:line for each step.

H3 (ignore, effects): which files does a walk built with `WalkBuilder` read in order to decide what
to skip? For each kind of file, the function that reads it (file:line) and the builder option that
turns it off.

H4 (toml_edit, call chain and errors): `"a = 1\na = 2".parse::<DocumentMut>()`. From
`DocumentMut::from_str` (src/document.rs), give the chain of calls to the code that rejects the
second `a`, with file:line, and the error the caller gets. Then list the other situations in which
the same "duplicate key" error is raised.
