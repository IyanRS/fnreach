"""C2 once `show` lists the errors and calls of the workspace's other crates (see measure7.py); round 10: `show` of several functions brief, three runs per model. The runs: cost of each (turns, context summed over turns, fxmap calls), and one file
per task with its question and the four answers under letters in a fixed shuffled order, for a
judge that must not know the arm. Usage: pilot.py SUBAGENTS_DIR OUT_DIR"""
import json, os, random, sys

D, OUT = sys.argv[1], sys.argv[2]
TASKS = {
    'C1': ('impact', 'We are going to add a parameter to `Filesystem::open_rw_exclusive_create` (src/util/flock.rs). List every call site that has to change (file:line and the function it is in). Then, for the call site in src/ops/cargo_doc.rs and the one in src/context/mod.rs, say which `cargo` subcommands (the files in src/bin/cargo/commands/) can reach it, and give one chain of calls from the subcommand\'s `exec` function to the call site for each subcommand you name (function names in order, with the file:line of each call).',
           ['a3036137b4f29e882', 'a58765d92e187e74f'], ['a5419897bc2aafada', 'a66c113fd88e3c4f3']),
    'C2': ('flow', 'Explain what `cargo new foo` does at run time. From `main` (src/bin/cargo/main.rs), name each function on the way to the code that writes the new package\'s `Cargo.toml`, in call order, with the file:line of each call. Then say exactly what happens in two cases: the destination directory already exists, and the name is not a valid crate name (which function decides, and what error the user gets).',
           ['a2268ad6098ddf821', 'a76d73c30f4a0199a'], ['a91cd8149e15c7414', 'a4b4400adddf15687']),
    'C3': ('dry-run', 'A user says `cargo clean --dry-run` deleted files. Starting from `ops::clean` (src/ops/cargo_clean.rs), find every place `cargo clean` can delete a file or a directory, and for each say what prevents it under `--dry-run`. Then answer: is there any deletion or other write to the file system that `--dry-run` does not prevent?',
           ['a355d9810c2a6bf68', 'a697ce4375df38666'], ['ae1ca734819bb0d05', 'a394dc79d91e713c4']),
}


# C2 on the build whose `show` lists the errors, warnings and calls of the workspace's other
# crates (5fc57fb), with the note's `show` line saying so: the same grep runs as round 7.
NEW = {
    'C2-sonnet': (['ad2a5b54a57e7c42f', 'a7f1c48dd1406a7ed'], ['a297e2da59bbbb909', 'ad88c2a08a6f4ee6b', 'acb4855a78a40824e']),
    'C2-haiku': (['a8805f36561676798', 'af2f37a9bffdac52e'], ['a7261120dfd42a6fb', 'ae2412d3ccbc93699', 'aa90e6ead08308a09']),
}
TASKS = {f'{t}-r10': TASKS['C2'][:2] + NEW[t] for t in NEW}


def run(agent):
    f = os.path.join(D, f'agent-{agent}.jsonl')
    if not os.path.exists(f):
        return None
    turns = ctx = out = fx = fx_bytes = other = 0
    seen, calls, answer = set(), {}, None
    for line in open(f, encoding='utf-8'):
        if not line.strip():
            continue
        d = json.loads(line)
        m = d.get('message') or {}
        c = m.get('content')
        if d.get('type') == 'assistant':
            u, mid = m.get('usage'), m.get('id')
            if u and mid not in seen:
                seen.add(mid)
                turns += 1
                out += u.get('output_tokens', 0)
                ctx += u.get('input_tokens', 0) + u.get('cache_read_input_tokens', 0) + u.get('cache_creation_input_tokens', 0)
            for x in c or []:
                if isinstance(x, dict) and x.get('type') == 'tool_use':
                    inp = x.get('input', {})
                    if x['name'] == 'SubagentHandback':
                        answer = inp.get('message')
                    else:
                        calls[x['id']] = 'fxmap' in (inp.get('command') or '')
        if d.get('type') == 'user' and isinstance(c, list):
            for x in c:
                if isinstance(x, dict) and x.get('type') == 'tool_result' and x.get('tool_use_id') in calls:
                    cc = x.get('content')
                    s = cc if isinstance(cc, str) else ''.join(y.get('text', '') for y in cc or [] if isinstance(y, dict))
                    if calls[x['tool_use_id']]:
                        fx += 1
                        fx_bytes += len(s)
                    else:
                        other += 1
    return dict(agent=agent, turns=turns, ctx=ctx, out=out, fx=fx, fx_bytes=fx_bytes, other=other, answer=answer)


os.makedirs(OUT, exist_ok=True)
key = {}
print(f'{"task":<14}{"arm":<7}{"turns":>6}{"context":>9}{"fxmap calls":>12}{"fxmap KB":>9}{"other calls":>12}')
for t, (name, q, plain, fxm) in TASKS.items():
    runs = [('plain', run(a)) for a in plain] + [('fxmap', run(a)) for a in fxm]
    for arm, r in runs:
        if r is None or r['answer'] is None:
            print(f'{t + " " + name:<14}{arm:<7}  (not finished)')
            continue
        print(f'{t + " " + name:<14}{arm:<7}{r["turns"]:>6}{r["ctx"] // 1000:>8}k{r["fx"]:>12}{r["fx_bytes"] / 1000:>9.1f}{r["other"]:>12}')
    done = [(arm, r) for arm, r in runs if r and r['answer']]
    if len(done) < 4:
        continue
    random.Random(t).shuffle(done)
    with open(os.path.join(OUT, f'{t}.md'), 'w', encoding='utf-8') as f:
        f.write(f'# Question\n\n{q}\n\n(Each answer was limited to 350 words.)\n')
        for letter, (arm, r) in zip('ABCDE', done):
            key[f'{t}{letter}'] = (arm, r['agent'])
            f.write(f'\n# Answer {letter}\n\n{r["answer"].strip()}\n')
json.dump(key, open(os.path.join(OUT, 'key.json'), 'w'), indent=1)
