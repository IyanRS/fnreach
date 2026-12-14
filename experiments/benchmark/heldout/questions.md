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

# Round 2 (written 2026-12-14, before fnreach was run on these crates)

Larger crates, from the same registry: regex-automata 0.4.14 (65k lines), h2 0.4.15 (26k),
clap_builder 4.6.0 (29k). fnreach still a65d3c1.

H5 (regex-automata, errors): `meta::Regex::new(pattern)` (src/meta/regex.rs). List every way building
can fail: for each, the function that makes the error (file:line) and the option of `meta::Config` or of
the syntax config that changes it. Which of the internal engines can fail to build without failing
`Regex::new`, and where is that decided?

H6 (h2, error path): the peer sends a frame larger than the maximum frame size this side advertised.
From where the bytes are read, trace what happens: where it is detected, what error is made, whether the
connection is closed or one stream is reset, what is sent to the peer, and what the code that drives a
`server::Connection` sees. Give file:line for each step.

H7 (clap_builder, effects): `Command::get_matches()` (src/builder/command.rs) when the user passes
`--help`, `--version`, or an argument that does not exist. For each: what is printed, to stdout or to
stderr, and with which exit code, with the chain of calls from `get_matches` to the exit.

H8 (h2, effects): list the places where h2 sends a GOAWAY frame on its own (not because the user called
a method to close), with the condition under which each happens.
