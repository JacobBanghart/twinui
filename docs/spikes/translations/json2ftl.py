#!/usr/bin/env python3
"""An app's i18next JSON (i18n/locales/<locale>/<ns>.json) -> Fluent (<out>/<locale>/<ns>.ftl).

Usage: json2ftl.py <locales dir> <out dir>

  a.b.c          -> a-b-c                 (Fluent ids can't hold dots)
  {{name}}       -> { $name }
  key_one/_other -> key = { $count -> [one] … *[other] … }
  a literal { or } -> {"{"} / {"}"}; a line starting [ * . -> {"["} …; leading or trailing blanks -> {" "}
Prints collisions and anything it can't express."""
import json, re, sys
from pathlib import Path

PLURAL = re.compile(r"^(.*)_(zero|one|two|few|many|other)$")
VAR = re.compile(r"\{\{\s*([A-Za-z0-9_]+)\s*\}\}")

def flat(d, p=""):
    for k, v in d.items():
        if isinstance(v, dict):
            yield from flat(v, p + k + ".")
        else:
            yield p + k, v

def ident(key):
    return key.replace(".", "-")

def pattern(text):
    out, pos = [], 0
    for m in VAR.finditer(text):
        out.append(literal(text[pos:m.start()]))
        out.append("{ $" + m.group(1) + " }")
        pos = m.end()
    out.append(literal(text[pos:]))
    s = "".join(out)
    lines = s.split("\n")
    fixed = []
    for i, line in enumerate(lines):
        if i > 0 and line[:1] in ("[", "*", "."):
            line = '{"' + line[0] + '"}' + line[1:]
        if line == "" and i > 0:
            line = '{""}'  # a blank line inside a value would end it
        if line[:1] == " ":
            line = '{" "}' + line[1:]
        # Fluent drops a line's trailing blanks ("Wearing: {{wearing}}. " is glued to the SMS's
        # next sentence): keep them as a literal.
        stripped = line.rstrip(" ")
        if stripped != line:
            line = stripped + '{"' + line[len(stripped):] + '"}'
        fixed.append(line)
    return fixed

def literal(text):
    return text.replace("{", '{"{"}').replace("}", '{"}"}') if ("{" in text or "}" in text) else text

def emit(lines, indent="    "):
    if len(lines) == 1:
        return " " + lines[0]
    return "\n" + "\n".join(indent + l for l in lines)

def convert(src, dst):
    seen = {}
    for locale in sorted(p for p in src.iterdir() if p.is_dir()):
        for f in sorted(locale.glob("*.json")):
            entries, plurals = {}, {}
            for key, value in flat(json.loads(f.read_text())):
                m = PLURAL.match(key)
                if m:
                    plurals.setdefault(m.group(1), {})[m.group(2)] = value
                else:
                    entries[key] = value
            out = [f"# Generated from {locale.name}/{f.name} by json2ftl.py.", ""]
            ids = {}
            for key in sorted(set(entries) | set(plurals)):
                fid = ident(key)
                if fid in ids:
                    print(f"collision: {locale.name}/{f.stem}: {key} and {ids[fid]}", file=sys.stderr)
                ids[fid] = key
                if key in plurals:
                    forms = plurals[key]
                    body = ["{ $count ->"]
                    for form in ("zero", "one", "two", "few", "many"):
                        if form in forms:
                            body.append(f"   [{form}]" + emit(pattern(forms[form]), "        "))
                    body.append("  *[other]" + emit(pattern(forms["other"]), "        "))
                    body.append("}")
                    if key in entries:
                        print(f"both {key} and {key}_<form> in {f}", file=sys.stderr)
                    out.append(f"{fid} =\n" + "\n".join("    " + l for l in body))
                else:
                    out.append(f"{fid} =" + emit(pattern(entries[key])))
            (dst / locale.name).mkdir(parents=True, exist_ok=True)
            (dst / locale.name / (f.stem + ".ftl")).write_text("\n".join(out) + "\n")

if __name__ == "__main__":
    convert(Path(sys.argv[1]), Path(sys.argv[2]))
