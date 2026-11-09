"""What a shared modifier set (with `gap:`, `margin_*`, `Box`) would remove from an app's views.

Parses every view (and component) in an app's src (DIR) into a tree, then counts the
patterns that modifiers absorb. Heuristic and conservative: a merge is counted only where the
result is unambiguous; nothing is rewritten.

usage: python3 -I estimate.py DIR
"""
import collections, pathlib, re, sys

CONTAINERS = {"Column", "Row", "Flow", "Stack", "Scroll"}
LEAVES = {"Text", "Icon", "Image", "Photo", "TextField"}


def regions(src):
    out = []
    for m in re.finditer(r"twinui::(screen|components)!\s*\{", src):
        depth, i = 0, m.end() - 1
        while True:
            depth += src[i] == "{"
            depth -= src[i] == "}"
            if depth == 0:
                break
            i += 1
        start = m.end()
        if m.group(1) == "screen":
            k = re.search(r"\n\s*(component\s+\w+\s*\(|view\s*[({])", src[start:i])
            if not k:
                continue
            start += k.start()
        out.append((start, i))
    return out


def blank(src):
    """Comments and string contents replaced by spaces: offsets (and lines) stay put."""
    src = re.sub(r"//[^\n]*", lambda m: " " * len(m.group(0)), src)
    return re.sub(r'"(\\.|[^"\\])*"', lambda m: '"' + " " * (len(m.group(0)) - 2) + '"', src)


class Node:
    def __init__(self, kind, args, line, head_end, end, children, other=None):
        self.kind, self.args, self.line, self.head_end, self.end = kind, args, line, head_end, end
        self.children, self.other = children, other or []

    def named(self):
        return dict(re.findall(r"(\w+):\s*([^,]+?)\s*(?:,|$)", self.args))

    def __repr__(self):
        return f"{self.kind}@{self.line}"


class Parser:
    def __init__(self, text, base):
        self.t, self.i, self.base = text, 0, base

    def line(self, off):
        return self.base.count("\n", 0, off) + 1

    def ws(self):
        while self.i < len(self.t) and self.t[self.i].isspace():
            self.i += 1

    def group(self, open_, close):
        depth, j = 0, self.i
        while True:
            depth += self.t[j] == open_
            depth -= self.t[j] == close
            if depth == 0:
                break
            j += 1
        inner = self.t[self.i + 1:j]
        self.i = j + 1
        return inner

    def block(self):
        """`{ nodes }` -> (children, offset of the closing brace)."""
        self.ws()
        assert self.t[self.i] == "{", self.t[self.i:self.i + 40]
        self.i += 1
        kids = []
        while True:
            self.ws()
            if self.t[self.i] == "}":
                end = self.i
                self.i += 1
                return kids, end
            kids.append(self.node())

    def node(self):
        self.ws()
        start = self.i
        m = re.match(r"(if|for)\b", self.t[self.i:])
        if m:
            # The condition runs to the block's `{`.
            j = self.t.index("{", self.i)
            args = self.t[self.i + len(m.group(1)):j]
            self.i = j
            kids, end = self.block()
            other = []
            self.ws()
            if self.t.startswith("else", self.i):
                self.i += 4
                other, end = self.block()
            return Node(m.group(1), args.strip(), self.line(start), self.line(j), self.line(end), kids, other)
        m = re.match(r"[A-Za-z_]\w*", self.t[self.i:])
        assert m, self.t[self.i:self.i + 60]
        kind = m.group(0)
        self.i += len(kind)
        args = ""
        if self.i < len(self.t) and self.t[self.i] == "(":
            args = self.group("(", ")")
        head_end = self.i
        self.ws()
        if self.t[self.i] == "|":
            j = self.t.index("|", self.i + 1)
            self.i = j + 1
            self.ws()
        if self.t[self.i] == "{":
            kids, end = self.block()
            return Node(kind, " ".join(args.split()), self.line(start), self.line(head_end), self.line(end), kids)
        self.i = head_end
        return Node(kind, " ".join(args.split()), self.line(start), self.line(head_end), self.line(head_end), [])


def roots(path):
    src = path.read_text()
    text = blank(src)
    out = []
    for a, b in regions(src):
        body = text[a:b]
        for m in re.finditer(r"(component\s+\w+\s*\([^)]*\)|view\s*(\([^)]*\))?)\s*\{", body):
            p = Parser(text, src)
            p.i = a + m.end() - 1
            kids, _ = p.block()
            out.extend(kids)
    return out


def walk(nodes, parent=None):
    for n in nodes:
        yield n, parent, nodes
        yield from walk(n.children, n)
        yield from walk(n.other, n)


def size(arg):
    return arg.replace("size:", "").strip()


def main():
    c = collections.Counter()
    files = sorted(pathlib.Path(sys.argv[1]).glob("*.rs"))
    for f in files:
        for n, parent, siblings in walk(roots(f)):
            kids = [k for k in n.children]
            multi = n.end > n.head_end  # its closing brace on a line of its own
            if n.kind == "Card":
                c["Card"] += 1
                attrs = n.named()
                if len(kids) == 1 and kids[0].kind in CONTAINERS and not any(k in attrs for k in ("size", "width", "height")):
                    # Card { Row {…} }: the Row takes the Card's modifiers. One element head and
                    # one closing brace go.
                    c["Card wrapping one container (merge)"] += 1
                    c["lines saved"] += 1 + (1 if multi else 0)
                    c["lines saved: Card+container merges"] += 1 + (1 if multi else 0)
                    c["braces saved"] += 1 if multi else 0
                elif len(kids) == 1 and kids[0].kind in ("Text",):
                    # Card { Text }: the Text takes them (a badge, a button's words).
                    c["Card wrapping one Text (merge)"] += 1
                    if attrs.get("rigid") != "true" and attrs.get("look") != "tap":
                        # The Card filled across; the Text alone hugs: it needs `fill`.
                        c["  of which fill across (the Text needs a fill)"] += 1
                    c["lines saved"] += 1 if multi else 0
                    c["lines saved: Card+Text merges"] += 1 if multi else 0
                    c["braces saved"] += 1 if multi else 0
                elif len(kids) == 1 and kids[0].kind == "Icon":
                    # A square or tap target around an icon: the Icon takes `frame:` and the rest.
                    c["Card around one Icon (Icon with frame:)"] += 1
                    c["lines saved"] += 1 if multi else 0
                    c["lines saved: Card+Icon merges"] += 1 if multi else 0
                    c["braces saved"] += 1 if multi else 0
                elif len(kids) == 1 and kids[0].kind == "Spacer":
                    c["Card { Spacer(size: 0) } (childless Box)"] += 1
                    c["spacers saved"] += 1
                elif len(kids) == 1 and kids[0].kind not in CONTAINERS | LEAVES | {"if", "for", "Spacer", "Card"}:
                    c["Card around one component use"] += 1
                if (attrs.get("background") == "clear" and attrs.get("border") == "clear") or attrs.get("look") == "tap":
                    c["Card as invisible tap target"] += 1
            if n.kind in CONTAINERS | {"Card", "if", "for"} or n.kind not in LEAVES | {"Spacer", "Divider", "Progress", "Modal", "List", "Button", "Toggle", "Canvas"}:
                pass
            # Spacers among their siblings.
            if n.kind == "Spacer" and n.args:
                i = siblings.index(n)
                container = parent.kind if parent else "root"
                if container == "Card" and len(siblings) == 1:
                    continue
                if i == 0 or i == len(siblings) - 1:
                    c["Spacer first/last: padding or margin"] += 1
                    c["spacers saved"] += 1
                    c["lines saved"] += 1
                    c["lines saved: first/last Spacers"] += 1
                else:
                    c["Spacer between: margin on a neighbour or gap"] += 1
                    c["spacers saved"] += 1
                    c["lines saved"] += 1
                    c["lines saved: between Spacers"] += 1
                    # A neighbour that is a component use can take margin only if component
                    # uses take modifiers.
                    nxt = siblings[i + 1]
                    if nxt.kind not in CONTAINERS | LEAVES | {"Card", "if", "for", "Spacer", "Divider", "Button", "Modal", "List", "Progress"} and siblings[i - 1].kind not in CONTAINERS | LEAVES | {"Card", "Divider"}:
                        c["  of which only a component use beside it"] += 1
            # Column { Spacer, X } or Row { X, Spacer }: a wrapper that exists for a margin.
            if n.kind in ("Column", "Row") and len(kids) >= 2 and not n.args.strip():
                real = [k for k in kids if k.kind != "Spacer"]
                if len(real) == 1 and real[0].kind not in ("if", "for"):
                    c["Column/Row wrapper only for a margin (merge)"] += 1
                    c["lines saved"] += 1 + (1 if multi else 0)
                    c["lines saved: margin wrappers"] += 1 + (1 if multi else 0)
                    c["braces saved"] += 1 if multi else 0
            # Containers whose between-Spacers are all one size, one between every pair: `gap:`.
            if kids and n.kind not in ("if", "for"):
                inner = kids[1:-1] if len(kids) > 2 else []
                spacers = [k for k in kids if k.kind == "Spacer" and k.args]
                between = [k for i, k in enumerate(kids) if k.kind == "Spacer" and k.args and 0 < i < len(kids) - 1]
                if between:
                    alternating = all((k.kind == "Spacer") == (i % 2 == 1) for i, k in enumerate(kids[(1 if kids[0].kind == "Spacer" else 0):(len(kids) - 1 if kids[-1].kind == "Spacer" else len(kids))]))
                    if alternating and len({size(k.args) for k in between}) == 1:
                        c["containers with uniform Spacers (gap:)"] += 1
                        c["  their between-Spacers"] += len(between)
            if n.kind == "Spacer" and not n.args:
                c["flexible Spacer() (stays)"] += 1
            if n.end > n.head_end:
                c["closing-brace lines (if/else counted once each)"] += 1 + (1 if n.other else 0)
    for k, v in sorted(c.items()):
        print(f"{v:5}  {k}")


main()
