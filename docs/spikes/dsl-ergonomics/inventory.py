"""Element x attribute uses in screen!/components! view code, from the source as written.

usage: python3 -I inventory.py DIR... ; prints JSON {element: {attr: {app: count}}} and element counts.
"""
import json, re, sys, pathlib

ELEMENTS = "Column Row Stack Flow Modal Progress Scroll Card Text TextField Button Toggle List Canvas Image Photo Icon Spacer Divider".split()


def view_regions(src):
    """The parts of the file that are view language: from the first `component`/`view` in a
    screen!, or the whole of components!, to the macro's closing brace."""
    out = []
    for m in re.finditer(r"twinui::(screen|components)!\s*\{", src):
        depth, i = 0, m.end() - 1
        while True:
            c = src[i]
            if c == "{":
                depth += 1
            elif c == "}":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        body = src[m.end():i]
        if m.group(1) == "screen":
            k = re.search(r"\n\s*(component\s+\w+\s*\(|view\s*[({])", body)
            body = body[k.start():] if k else ""
        out.append(body)
    return out


def strip_comments_and_strings(s):
    s = re.sub(r"//[^\n]*", "", s)
    return re.sub(r'"(\\.|[^"\\])*"', '""', s)


def calls(body):
    for m in re.finditer(r"\b([A-Z]\w*|header)\s*\(", body):
        name = m.group(1)
        depth, i = 0, m.end() - 1
        while True:
            c = body[i]
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
                if depth == 0:
                    break
            i += 1
        args = body[m.end():i]
        # top-level `name:` (not `::`)
        depth, names, tok = 0, [], ""
        for part in re.split(r"([(),])", args):
            if part == "(":
                depth += 1
            elif part == ")":
                depth -= 1
            elif part == "," or part == "":
                continue
            elif depth == 0:
                n = re.match(r"\s*([a-z_]\w*)\s*:(?!:)", part)
                if n:
                    names.append(n.group(1))
        yield name, names


def main():
    table, counts = {}, {}
    for d in sys.argv[1:]:
        app = pathlib.Path(d).parts[-2] if pathlib.Path(d).name == "src" else pathlib.Path(d).name
        for f in sorted(pathlib.Path(d).glob("*.rs")):
            for region in view_regions(f.read_text()):
                for name, names in calls(strip_comments_and_strings(region)):
                    if name not in ELEMENTS:
                        name = "component:" + name
                    counts.setdefault(name, {}).setdefault(app, 0)
                    counts[name][app] += 1
                    for a in names:
                        table.setdefault(name, {}).setdefault(a, {}).setdefault(app, 0)
                        table[name][a][app] += 1
    json.dump({"attrs": table, "elements": counts}, sys.stdout, indent=1, sort_keys=True)


main()
