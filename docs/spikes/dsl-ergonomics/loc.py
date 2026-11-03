"""What nijii's lines are: each line of examples/nijii/src by kind, and where its Spacers sit.

usage: python3 -I loc.py DIR
"""
import re, sys, pathlib, collections

ELEMENTS = set("Column Row Stack Flow Modal Progress Scroll Card Text TextField Button Toggle List Canvas Image Photo Icon Spacer Divider".split())


def regions(src):
    """(start, end) offsets of view language: components and the view of each screen!, and the
    whole of components!."""
    out = []
    for m in re.finditer(r"twinui::(screen|components)!\s*\{", src):
        depth, i = 0, m.end() - 1
        while True:
            c = src[i]
            depth += c == "{"
            depth -= c == "}"
            if depth == 0:
                break
            i += 1
        body_start = m.end()
        if m.group(1) == "screen":
            k = re.search(r"\n\s*(component\s+\w+\s*\(|view\s*[({])", src[body_start:i])
            if not k:
                continue
            body_start += k.start()
        out.append((body_start, i))
    return out


def classify(path):
    src = path.read_text()
    lines = src.split("\n")
    offsets = [0]
    for l in lines:
        offsets.append(offsets[-1] + len(l) + 1)
    view = regions(src)
    in_view = lambda off: any(a <= off < b for a, b in view)
    kinds = []
    in_test = False
    test_depth = 0
    depth = 0
    in_struct = False
    struct_depth = 0
    fn_lines = []  # (start line, kind)
    for n, line in enumerate(lines):
        t = line.strip()
        if "#[cfg(test)]" in t:
            in_test = True
        if not t:
            kinds.append("blank")
            continue
        if in_test:
            kinds.append("rust: tests")
            continue
        if t.startswith("//"):
            kinds.append("view: comment" if in_view(offsets[n]) else "rust: comment / doc")
            continue
        if in_view(offsets[n]):
            if t.startswith("Spacer("):
                kinds.append("view: Spacer")
            elif re.fullmatch(r"\}+", t) or t == "} else {":
                kinds.append("view: closing brace / else")
            elif t.startswith(("if ", "for ")):
                kinds.append("view: if / for")
            elif t.startswith("component "):
                kinds.append("view: component header")
            elif t.startswith("view"):
                kinds.append("view: view header")
            elif re.match(r"[A-Z]\w*\s*(\(|\{|$)", t):
                name = re.match(r"[A-Z]\w*", t).group(0)
                kinds.append("view: element" if name in ELEMENTS else "view: component use")
            else:
                kinds.append("view: attribute continuation")
            continue
        if t.startswith(("use ", "mod ", "pub use ", "pub mod ")):
            kinds.append("rust: imports / modules")
        elif "Model::shared().update" in t or "Model::shared()" in t:
            kinds.append("rust: cross-screen update")
        elif re.search(r"\btrv?\(\"", t) and not t.startswith("fn "):
            kinds.append("rust: translation lookup")
        elif "analytics::" in t:
            kinds.append("rust: analytics")
        elif re.search(r"twinui::(navigation|dialog)::", t):
            kinds.append("rust: navigation / dialogs")
        elif re.match(r"(pub )?\w+: .*,$", t) or re.match(r"(self\.)?form\.\w+ = ", t) or re.search(r"\b(form|row|entity|c|p|d)\.\w+(\.clone\(\))?,?$", t):
            kinds.append("rust: fields and copying (struct fields, record <-> store rows)")
        else:
            kinds.append("rust: logic")
    return lines, kinds


def spacer_positions(src):
    """Each Spacer(size:) in a view by where it is among its siblings: first, last, between."""
    out = collections.Counter()
    gaps = collections.Counter()
    for a, b in regions(src):
        body = re.sub(r"//[^\n]*", "", src[a:b])
        body = re.sub(r'"(\\.|[^"\\])*"', '""', body)
        stack = [[]]  # children per open brace
        i = 0
        while i < len(body):
            m = re.match(r"(if|for|else|[A-Za-z_]\w*)", body[i:])
            if body[i] == "{":
                stack.append([])
                i += 1
            elif body[i] == "}":
                kids = stack.pop()
                for k, kid in enumerate(kids):
                    if kid.startswith("Spacer:"):
                        where = "only child" if len(kids) == 1 else "first" if k == 0 else "last" if k == len(kids) - 1 else "between"
                        out[where] += 1
                i += 1
            elif m and m.group(1)[0].isupper():
                name = m.group(1)
                j = i + len(name)
                arg = ""
                if j < len(body) and body[j] == "(":
                    depth, k2 = 0, j
                    while True:
                        depth += body[k2] == "("
                        depth -= body[k2] == ")"
                        if depth == 0:
                            break
                        k2 += 1
                    arg = body[j + 1:k2]
                    j = k2 + 1
                stack[-1].append(f"Spacer:{arg}" if name == "Spacer" else name)
                if name == "Spacer":
                    gaps[arg.replace("size:", "").strip() or "(fill)"] += 1
                i = j
            else:
                i += 1
    return out, gaps


def main():
    totals = collections.Counter()
    per_file = {}
    positions, gaps = collections.Counter(), collections.Counter()
    for f in sorted(pathlib.Path(sys.argv[1]).glob("*.rs")):
        lines, kinds = classify(f)
        c = collections.Counter(kinds)
        totals.update(c)
        per_file[f.name] = len(lines) - 1
        p, g = spacer_positions(f.read_text())
        positions.update(p)
        gaps.update(g)
    total = sum(v for k, v in totals.items())
    print("lines", total)
    for k, v in sorted(totals.items(), key=lambda kv: (kv[0].split(":")[0], -kv[1])):
        print(f"{v:5}  {k}")
    print("spacers by position among siblings:", dict(positions))
    print("spacer sizes:", dict(gaps.most_common()))


main()
