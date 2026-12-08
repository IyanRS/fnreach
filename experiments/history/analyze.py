"""Aggregate a `lod replay` CSV into the tables used in REPORT.md (stdlib only).

usage: python analyze.py just-full.csv
"""
import csv
import statistics as st
import sys
from collections import Counter


def load(path):
    with open(path, newline="", encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    for r in rows:
        for k, v in r.items():
            if k not in ("sha", "date", "status"):
                r[k] = int(v)
    return rows


def pct(n, d):
    return f"{100 * n / d:.1f}%" if d else "-"


def med(xs):
    return st.median(xs) if xs else 0


def classify(r):
    fn = r["fn_summary"] + r["fn_new"] + r["fn_removed"]
    mod = r["mod_summary"] + r["mod_new"] + r["mod_removed"]
    if fn + mod == 0:
        return "none"
    return "fn-only" if mod == 0 else "module"


def table(header, rows):
    w = [max(len(str(x)) for x in col) for col in zip(header, *rows)]
    line = lambda cells: "| " + " | ".join(str(c).ljust(n) for c, n in zip(cells, w)) + " |"
    out = [line(header), "|" + "|".join("-" * (n + 2) for n in w) + "|"]
    out += [line(r) for r in rows]
    return "\n".join(out)


def main(path):
    rows = load(path)
    a = [r for r in rows if r["status"] == "analyzed"]
    status = Counter(r["status"] for r in rows)
    print(f"commits: {len(rows)}  {dict(status)}")
    print(f"date range: {rows[0]['date']} .. {rows[-1]['date']}\n")

    # Eras: quartiles of the analyzed commits, in history order.
    q = len(a) // 4
    eras = [a[i * q:(i + 1) * q] if i < 3 else a[3 * q:] for i in range(4)]
    body = []
    for i, e in enumerate(eras):
        kinds = Counter(classify(r) for r in e)
        body.append([
            f"{e[0]['date'][:7]}..{e[-1]['date'][:7]}",
            len(e),
            f"{med([r['fns'] for r in e]):.0f} / {med([r['mods'] for r in e]):.0f}",
            pct(kinds["none"], len(e)),
            pct(kinds["fn-only"], len(e)),
            pct(kinds["module"], len(e)),
            pct(sum(r["root_changed"] for r in e), len(e)),
            f"{100 * med([r['coarse_invalid_chars'] / max(r['coarse_chars'], 1) for r in e]):.1f}% / {100 * st.mean([r['coarse_invalid_chars'] / max(r['coarse_chars'], 1) for r in e]):.1f}%",
            f"{100 * med([r['changed_nontest'] / max(r['src_nontest'], 1) for r in e]):.1f}% / {100 * st.mean([r['changed_nontest'] / max(r['src_nontest'], 1) for r in e]):.1f}%",
        ])
    print("## By era (quartiles of commits that touched src/)\n")
    print(table(["era", "commits", "fns / modules (median)", "no summary change", "fn summaries only",
                 "module summary changed", "root changed", "coarse view invalidated (median / mean)",
                 "changed files, non-test (median / mean)"], body))

    # Commit size.
    print("\n## By commit size (files changed in src/)\n")
    body = []
    for name, lo, hi in [("1 file", 1, 1), ("2-5 files", 2, 5), ("6-20 files", 6, 20), (">20 files", 21, 10**9)]:
        e = [r for r in a if lo <= r["rs_changed"] <= hi]
        if not e:
            continue
        kinds = Counter(classify(r) for r in e)
        body.append([name, len(e), pct(kinds["none"], len(e)), pct(kinds["fn-only"], len(e)), pct(kinds["module"], len(e)),
                     pct(sum(r["root_changed"] for r in e), len(e)),
                     f"{100 * med([r['coarse_invalid_chars'] / max(r['coarse_chars'], 1) for r in e]):.1f}%"])
    print(table(["commit size", "commits", "no summary change", "fn summaries only", "module summary changed",
                 "root changed", "coarse invalidated (median)"], body))

    # Cumulative cost of keeping context current over the whole history.
    tok = lambda key: sum(r[key] for r in a) / 4
    print("\n## Cumulative tokens to keep held context current over all analyzed commits (chars/4)\n")
    body = [
        ["coarse view: re-read only invalidated module summaries", f"{tok('coarse_invalid_chars'):,.0f}"],
        ["coarse view: re-read the whole view every commit", f"{tok('coarse_chars'):,.0f}"],
        ["raw files: re-read changed files (non-test estimate)", f"{tok('changed_nontest'):,.0f}"],
        ["raw files: re-read changed files (whole files)", f"{tok('changed_bytes'):,.0f}"],
        ["raw files: read the git diff instead", f"{tok('diff_bytes'):,.0f}"],
    ]
    print(table(["strategy", "tokens"], body))

    # Effects saturation: how informative are module effect sets?
    last = [r for r in rows if r["fns"] > 0][-1]
    print(f"\nfinal size: {last['fns']} fns, {last['mods']} modules, {last['src_bytes'] // 1024} KB src "
          f"({last['src_nontest'] // 1024} KB non-test est.), coarse view {last['coarse_chars'] // 1024} KB")
    heights = Counter(r["max_height"] for r in a)
    print(f"max levels a fn summary change travelled up: {dict(sorted(heights.items()))}")
    kinds_all = Counter(classify(r) for r in a)
    print(f"overall: none {pct(kinds_all['none'], len(a))}, fn-only {pct(kinds_all['fn-only'], len(a))}, "
          f"module {pct(kinds_all['module'], len(a))}, root {pct(sum(r['root_changed'] for r in a), len(a))}")
    mod_rows = [r for r in a if r["mod_summary"] > 0]
    print(f"module summary changes driven by: interface {pct(sum(r['mod_iface'] > 0 for r in mod_rows), len(mod_rows))}, "
          f"effects {pct(sum(r['mod_effects'] > 0 for r in mod_rows), len(mod_rows))}, "
          f"errors {pct(sum(r['mod_errors'] > 0 for r in mod_rows), len(mod_rows))} of commits with a module summary change")
    print(f"commits where a summary changed in a file the commit did not touch: "
          f"{pct(sum(r['propagated_outside'] > 0 for r in a), len(a))}")
    print(f"commits with load warnings: {sum(r['warnings'] > 0 for r in a)}")


if __name__ == "__main__":
    main(sys.argv[1])
