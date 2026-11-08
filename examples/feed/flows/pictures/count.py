#!/usr/bin/env python3
"""Holds the pictures flows' server log (server.py) to what each flow should have cost.

  count.py states|list|cancel requests.log
"""

import collections
import re
import sys

ROWS = 200


def main():
    stage, path = sys.argv[1], sys.argv[2]
    lines = [line.split() for line in open(path) if line.strip()]
    served = collections.Counter(p.split("?")[0] for _, p, _, outcome in lines if outcome == "served")
    aborted = collections.Counter(p.split("?")[0] for _, p, _, outcome in lines if outcome == "aborted")
    print(f"{stage}: {len(lines)} requests, {sum(served.values())} served, {sum(aborted.values())} aborted")
    problems = []
    if stage == "states":
        for picture in ["/ready.png", "/slow.png", "/missing.png"]:
            if served[picture] != 1:
                problems.append(f"{picture} served {served[picture]} times, not once")
    else:
        prefix = "/list/" if stage == "list" else "/slow/list/"
        rows = {int(m.group(1)): n for p, n in served.items() if (m := re.fullmatch(re.escape(prefix) + r"(\d+)\.png", p))}
        twice = sorted(row for row, n in rows.items() if n > 1)
        if twice:
            problems.append(f"fetched again after it was served: rows {twice}")
        if stage == "list":
            print(f"list: {len(rows)} of {ROWS} rows' pictures served, each once" if not twice else "")
            if len(rows) != ROWS:
                problems.append(f"{ROWS - len(rows)} rows' pictures never served: {sorted(set(range(1, ROWS + 1)) - set(rows))[:20]}…")
        else:
            cancelled = sum(n for p, n in aborted.items() if p.startswith(prefix))
            print(f"cancel: {cancelled} loads cancelled as their rows left, {len(rows)} rows' pictures served")
            if cancelled == 0:
                problems.append("no load was cancelled: the rows that left kept loading")
    for problem in problems:
        print(f"count: {problem}", file=sys.stderr)
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
