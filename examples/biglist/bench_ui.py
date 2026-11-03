"""Helpers for bench-android.

coords FILE   uiautomator XML -> "test-tag x y" per tagged node (the Toggle as "ticking")
frames        gfxinfo framestats on stdin -> count, median, p90 and max frame time (ms) and
              how many took over 34 ms (two vsyncs)
"""
import re
import sys
import xml.etree.ElementTree as ET


def coords(path):
    for node in ET.parse(path).iter("node"):
        b = [int(v) for v in re.findall(r"\d+", node.get("bounds", "[0,0][0,0]"))]
        x, y = (b[0] + b[2]) // 2, (b[1] + b[3]) // 2
        rid = node.get("resource-id") or ""
        if rid:
            print(rid.split("/")[-1], x, y)
        if node.get("text") == "Tick row 0 every second":
            # The toggleable row is the text's parent; a tap on the text toggles it.
            print("ticking", x, y)


def frames(text):
    rows, header = [], None
    for line in text.splitlines():
        cells = line.strip().rstrip(",").split(",")
        if cells[0] == "Flags":
            header = cells
            continue
        if header and len(cells) == len(header) and cells[0].isdigit():
            row = dict(zip(header, map(int, cells)))
            if row["Flags"] == 0:
                rows.append((row["FrameCompleted"] - row["IntendedVsync"]) / 1e6)
    if not rows:
        return "count=0"
    rows.sort()
    at = lambda q: rows[round((len(rows) - 1) * q)]
    # The emulator draws at 60 Hz in software: most frames take a vsync or two anyway.
    missed = sum(1 for r in rows if r > 34)
    return f"count={len(rows)} median_ms={at(0.5):.1f} p90_ms={at(0.9):.1f} max_ms={rows[-1]:.1f} over34={missed}"


def probes(text):
    """Probe lines -> per (n, action): count, median and max of diff_us and native_us."""
    groups = {}
    for line in text.splitlines():
        fields = dict(re.findall(r"(\w+)=(\S+)", line))
        if "diff_us" in fields:
            n = int(fields["n"])
            size = 10 ** (len(str(n)) - 1) if n >= 100 else n  # the phase: appends grow it
            groups.setdefault((size, fields["action"]), []).append((int(fields["diff_us"]), int(fields["native_us"])))
    for (n, action), samples in sorted(groups.items()):
        med = lambda xs: sorted(xs)[len(xs) // 2]
        diff, native = [s[0] for s in samples], [s[1] for s in samples]
        print(f"n={n} action={action} count={len(samples)} diff_med={med(diff)} diff_max={max(diff)} native_med={med(native)} native_max={max(native)}")


if __name__ == "__main__":
    if sys.argv[1] == "coords":
        coords(sys.argv[2])
    elif sys.argv[1] == "probes":
        probes(sys.stdin.read())
    else:
        print(frames(sys.stdin.read()))
