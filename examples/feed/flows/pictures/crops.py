#!/usr/bin/env python3
"""Holds the pictures flows' crops (takeScreenshot cropOn, in Maestro's output) to the state
each was taken in, by their colors: `placeholder` is the feed's blue-striped asset, `ready` the
server's green picture, `slow` its purple one, `failure` the warning icon on no picture (and `insecure`, the ready picture at an http:
address), and
`back` (the list's first row, cropped as soon as it scrolled back) picture 1's own color, not
its placeholder. PNGs are read by hand (no PIL on every machine).

  crops.py <maestro output directory> placeholder ready failure slow
"""

import struct
import sys
import zlib
from pathlib import Path


def pixels(path):
    data = Path(path).read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", path
    pos, idat, header = 8, b"", None
    while pos < len(data):
        length, kind = struct.unpack(">I4s", data[pos:pos + 8])
        body = data[pos + 8:pos + 8 + length]
        if kind == b"IHDR":
            header = struct.unpack(">IIBBBBB", body)
        elif kind == b"IDAT":
            idat += body
        pos += 12 + length
    width, height, depth, color, _, _, interlace = header
    assert depth == 8 and interlace == 0 and color in (2, 6), f"{path}: {header}"
    channels = 4 if color == 6 else 3
    raw, stride, rows, prev = zlib.decompress(idat), width * channels, [], bytearray(width * channels)
    for y in range(height):
        kind, line = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a = line[i - channels] if i >= channels else 0
            b, c = prev[i], prev[i - channels] if i >= channels else 0
            if kind == 1:
                line[i] = (line[i] + a) & 255
            elif kind == 2:
                line[i] = (line[i] + b) & 255
            elif kind == 3:
                line[i] = (line[i] + (a + b) // 2) & 255
            elif kind == 4:
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                line[i] = (line[i] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(line)
        prev = line
    return [(row[x * channels], row[x * channels + 1], row[x * channels + 2]) for row in rows for x in range(width)]


def share(colors, test):
    return sum(1 for c in colors if test(c)) / len(colors)


def near(target, tolerance=40):
    return lambda c: all(abs(a - b) <= tolerance for a, b in zip(c, target))


GREEN, PURPLE = near((40, 170, 70)), near((130, 60, 200))
BLUE = lambda c: near((59, 89, 152))(c) or near((96, 128, 190))(c)


def hue(n):
    """server.py's color for list picture n."""
    h = (n * 37) % 360 / 60.0
    x = int(255 * (1 - abs(h % 2 - 1)))
    return [(255, x, 0), (x, 255, 0), (0, 255, x), (0, x, 255), (x, 0, 255), (255, 0, x)][int(h) % 6]


CHECKS = {
    "placeholder": lambda p: share(p, BLUE) > 0.9,
    "ready": lambda p: share(p, GREEN) > 0.9,
    "slow": lambda p: share(p, PURPLE) > 0.9,
    # The warning triangle: some ink, and nothing of the three pictures.
    "failure": lambda p: max(share(p, BLUE), share(p, GREEN), share(p, PURPLE)) < 0.05 and len(set(p)) > 2,
    "insecure": lambda p: max(share(p, BLUE), share(p, GREEN), share(p, PURPLE)) < 0.05 and len(set(p)) > 2,
    # A circle of picture 1 in its square (π/4 of it), not the placeholder icon.
    "back": lambda p: share(p, near(hue(1))) > 0.6,
}


def main():
    output, names = Path(sys.argv[1]), sys.argv[2:]
    failed = False
    for name in names:
        found = sorted(output.rglob(f"pictures-{name}.png"))
        if not found:
            print(f"crops: {name}: no crop in {output}", file=sys.stderr)
            failed = True
            continue
        p = pixels(found[-1])
        ok = CHECKS[name](p)
        failed |= not ok
        print(f"crops: {name}: {'ok' if ok else 'WRONG'} (blue {share(p, BLUE):.0%}, green {share(p, GREEN):.0%}, purple {share(p, PURPLE):.0%}, picture 1 {share(p, near(hue(1))):.0%}; {found[-1]})")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
