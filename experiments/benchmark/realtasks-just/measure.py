"""The pilot's runs: cost of each (turns, context summed over turns, fxmap calls), and one file
per task with its question and the four answers under letters in a fixed shuffled order, for a
judge that must not know the arm. Usage: pilot.py SUBAGENTS_DIR OUT_DIR"""
import json, os, random, sys

D, OUT = sys.argv[1], sys.argv[2]
TASKS = {
    'T1': ('audit', 'A CI service wants to run `just` on justfiles from untrusted pull requests, but only with these invocations: `just --list`, `just --summary`, `just --dump`, `just --fmt --check`, `just --evaluate`, `just --show NAME`, `just --variables`. For each of the seven: can it (a) start an external process, (b) create, write or delete anything on the file system? Give yes/no for each with the `file:line` of the code responsible, or the reason it cannot. Include what happens before the subcommand itself runs (finding and loading the justfile, imports and modules, settings such as dotenv files).',
           ['a73b8d29239780892', 'a39654447ce7192ef'], ['a8ef55fea503e17e8', 'a5bc682f0c6f980c4']),
    'T2': ('refactor', 'We are going to add a parameter to `Recipe::run` (src/recipe.rs). List every call site that has to change (file:line and the function it is in). Then list each function that would have to pass the new value down from `main`, i.e. every chain of calls from `main` to those call sites (function names in order, with the file:line of each call).',
           ['af5b3d4afa8de7d94', 'a3215e1e4d91e98f9'], ['a85e7179324fbcc23', 'a8ce4c24d18892be7']),
    'T3': ('tempfiles', 'A user reports directories and files with names like `just-AbC123` piling up in their temp directory. Find every place where `just` creates a temporary file or directory while running, what it puts there, and which code removes it. Then say in which situations they can be left behind.',
           ['a306425f1ada5fccd', 'a623173954c64ecef'], ['a9faa07058b2c2646', 'ab8b792ba7bee3b7d']),
    'T4': ('confirm', 'Explain how the `[confirm]` recipe attribute works at run time. From `main`, name each function on the way to the point where the user is prompted, in call order, with the file:line of each call. Then say exactly what happens when the user declines: to that recipe, to recipes that depend on it, and to the exit code.',
           ['a389289e78b8c8078', 'a155ef7f43c7aa613'], ['a33fe4ae8c45186c2', 'a36f48bb194ef9fb5']),
    'T5': ('review', 'Review commit c3070cec ("Don\'t stop at the first error when formatting multiple files"; see `git show c3070cec`; the checkout is two small commits later). 1. What behaviour changes, and for which invocations? 2. Which code outside the diff calls or depends on the functions and types the commit changes, and is any of it affected? 3. Name the one risk or missing case you would raise with the author. Ignore the tests\' style.',
           ['aa2ac68728490fac3', 'ad3d3d1df13495c3b'], ['a8fe108982c067a45', 'af7fddf89724732e3']),
    'T6': ('parser', 'In just\'s expression language, how do `+` (concatenation), `/` (path join), `&&` and `||` rank in precedence, and are they left- or right-associative? Show where the parser implements this (function names with file:line) and how `a + b / c` and `a / b + c` parse.',
           ['a446e069d46943652', 'ac85bbcbb298f7a44'], ['af8055e20e4abfba6', 'a740299ca8049065e']),
}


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
        for letter, (arm, r) in zip('ABCD', done):
            key[f'{t}{letter}'] = (arm, r['agent'])
            f.write(f'\n# Answer {letter}\n\n{r["answer"].strip()}\n')
json.dump(key, open(os.path.join(OUT, 'key.json'), 'w'), indent=1)
