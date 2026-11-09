"""Lines, closing-brace lines, Spacers and characters of each snippet, today and per candidate.

usage: python3 -I count.py <snippets dir>/
"""
import pathlib, re, sys

rows = {}
for f in sorted(pathlib.Path(sys.argv[1]).iterdir()):
    name, variant = f.stem, f.suffix[1:]
    lines = f.read_text().rstrip("\n").split("\n")
    rows.setdefault(name, {})[variant] = (
        len(lines),
        sum(1 for l in lines if re.fullmatch(r"\s*\}+\s*", l) or l.strip() == "} else {"),
        sum(l.count("Spacer(") for l in lines),
        sum(len(l.strip()) for l in lines),
        max(len(l) for l in lines),
    )
print("snippet | variant | lines | brace lines | Spacers | chars | widest")
for name, vs in rows.items():
    for v in ("today", "b", "a", "c"):
        if v in vs:
            print(name, v, *vs[v], sep=" | ")
tot = {v: [sum(rows[n][v][i] for n in rows) for i in range(4)] for v in ("today", "a", "b", "c")}
for v, t in tot.items():
    print("total", v, *t, sep=" | ")
