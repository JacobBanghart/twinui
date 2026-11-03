"""Probe rust-analyzer inside a screen!'s view block.

usage: python3 -I lsp_probe.py WORKSPACE FILE OUT.json
Starts rust-analyzer (RA, default ~/.cache/rust-analyzer/ra), waits for indexing, then asks
hover / definition / completion / references / rename at the spots in probes.json; with
TYPO="old=>new;;old=>new", edits the file in memory and asks typo_probes.json's, recording the
diagnostics. RUST_SRC_PATH points rust-analyzer at std's source if the toolchain lacks rust-src.
"""
import json, os, subprocess, sys, threading, time, queue

RA = os.environ.get("RA", os.path.expanduser("~/.cache/rust-analyzer/ra"))
HERE = os.path.dirname(os.path.abspath(__file__))
root, path, out_path = sys.argv[1], sys.argv[2], sys.argv[3]
text = open(path).read()
lines = text.split("\n")
uri = "file://" + os.path.abspath(path)

env = dict(os.environ)
proc = subprocess.Popen(["nice", "-n", "10", RA], cwd=root, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                        stderr=open(out_path + ".log", "w"), env=env)
msgs = queue.Queue()

def reader():
    f = proc.stdout
    while True:
        header = b""
        while not header.endswith(b"\r\n\r\n"):
            c = f.read(1)
            if not c:
                return
            header += c
        n = int([l for l in header.decode().split("\r\n") if l.lower().startswith("content-length")][0].split(":")[1])
        msgs.put(json.loads(f.read(n)))

threading.Thread(target=reader, daemon=True).start()
next_id = [0]

def send(obj):
    body = json.dumps(obj).encode()
    proc.stdin.write(b"Content-Length: %d\r\n\r\n" % len(body) + body)
    proc.stdin.flush()

pending = {}
progress = {}
diagnostics = {}

def pump(timeout):
    try:
        m = msgs.get(timeout=timeout)
    except queue.Empty:
        return
    if "id" in m and "method" in m:  # server request
        result = None
        if m["method"] == "workspace/configuration":
            result = [{"procMacro": {"enable": True}, "cargo": {"targetDir": True, "buildScripts": {"enable": True}},
                       "checkOnSave": False}] * len(m["params"]["items"])
        send({"jsonrpc": "2.0", "id": m["id"], "result": result})
    elif "id" in m:
        pending[m["id"]] = m
    elif m.get("method") == "$/progress":
        tok, v = m["params"]["token"], m["params"]["value"]
        if v["kind"] == "begin":
            progress[tok] = v.get("title")
        elif v["kind"] == "end":
            progress.pop(tok, None)
    elif m.get("method") == "textDocument/publishDiagnostics":
        diagnostics[m["params"]["uri"]] = m["params"]["diagnostics"]

def request(method, params, timeout=300):
    next_id[0] += 1
    i = next_id[0]
    send({"jsonrpc": "2.0", "id": i, "method": method, "params": params})
    end = time.time() + timeout
    while i not in pending and time.time() < end:
        pump(1)
    return pending.pop(i, {"error": "timeout"})

def notify(method, params):
    send({"jsonrpc": "2.0", "method": method, "params": params})

request("initialize", {"processId": os.getpid(), "rootUri": "file://" + os.path.abspath(root),
                       "capabilities": {"window": {"workDoneProgress": True},
                                        "textDocument": {"hover": {"contentFormat": ["markdown"]},
                                                         "completion": {"completionItem": {"snippetSupport": False}},
                                                         "publishDiagnostics": {}},
                                        "workspace": {"configuration": True}},
                       "initializationOptions": {"procMacro": {"enable": True}, "cargo": {"targetDir": True},
                                                 "checkOnSave": False}})
notify("initialized", {})
notify("textDocument/didOpen", {"textDocument": {"uri": uri, "languageId": "rust", "version": 1, "text": text}})

# Wait until progress has been seen and then quiet for a while.
start = time.time()
seen = False
quiet_since = None
while time.time() - start < 1500:
    pump(1)
    if progress:
        seen, quiet_since = True, None
    elif seen:
        quiet_since = quiet_since or time.time()
        if time.time() - quiet_since > 20:
            break
print("indexed in %.0fs" % (time.time() - start), file=sys.stderr)
end = time.time() + 30
while time.time() < end:
    pump(1)
open_diagnostics = [{"line": x["range"]["start"]["line"] + 1, "message": x["message"][:200]} for x in diagnostics.get(uri, [])]
print("diagnostics on open:", open_diagnostics, file=sys.stderr)

def pos(needle, word, nth=0, offset=0):
    """Position of `word` (+offset chars) inside the nth line containing `needle`."""
    hits = [i for i, l in enumerate(lines) if needle in l]
    line = hits[nth]
    col = lines[line].index(word, lines[line].index(needle) if word in lines[line][lines[line].index(needle):] else 0)
    return {"line": line, "character": col + offset}

def short(result):
    r = result.get("result")
    if r is None:
        return "null" if "error" not in result else "error: %s" % result["error"]
    if isinstance(r, dict) and "contents" in r:
        c = r["contents"]
        return (c.get("value") if isinstance(c, dict) else str(c))[:300]
    if isinstance(r, dict) and "items" in r:
        return [i["label"] for i in r["items"]][:25]
    if isinstance(r, list):
        out = []
        for x in r[:20]:
            u = x.get("uri") or x.get("targetUri")
            rg = x.get("range") or x.get("targetSelectionRange")
            if u:
                out.append("%s:%d" % (u.rsplit("/", 1)[-1], rg["start"]["line"] + 1))
            else:
                out.append(x.get("label", str(x))[:60])
        return out
    if isinstance(r, dict) and "changes" in r:
        return {k.rsplit("/", 1)[-1]: [(e["range"]["start"]["line"] + 1, e["newText"]) for e in v] for k, v in r["changes"].items()}
    if isinstance(r, dict) and "documentChanges" in r:
        return [(d["textDocument"]["uri"].rsplit("/", 1)[-1], [(e["range"]["start"]["line"] + 1, e["newText"]) for e in d["edits"]]) for d in r["documentChanges"] if "edits" in d]
    return str(r)[:300]

probes = json.load(open(os.environ.get("PROBES", os.path.join(HERE, "probes.json"))))
results = [{"spot": "diagnostics on open", "diagnostics": open_diagnostics}]
td = {"uri": uri}
for p in probes:
    at = pos(p["needle"], p["word"], p.get("nth", 0), p.get("offset", 0))
    row = {"spot": p["name"], "line": at["line"] + 1}
    for kind in p["ask"]:
        if kind == "hover":
            row[kind] = short(request("textDocument/hover", {"textDocument": td, "position": at}))
        elif kind == "definition":
            row[kind] = short(request("textDocument/definition", {"textDocument": td, "position": at}))
        elif kind == "references":
            row[kind] = short(request("textDocument/references", {"textDocument": td, "position": at, "context": {"includeDeclaration": False}}))
        elif kind == "completion":
            row[kind] = short(request("textDocument/completion", {"textDocument": td, "position": at}))
        elif kind == "rename":
            row[kind] = short(request("textDocument/rename", {"textDocument": td, "position": at, "newName": p.get("new", "renamed")}))
    results.append(row)
    print(json.dumps(row), file=sys.stderr)

# A typo in the view: does the editor show the macro's error, and where?
typo = os.environ.get("TYPO")
if typo:
    changed = text
    for edit in typo.split(";;"):
        old, new = edit.split("=>")
        assert old in changed, old
        changed = changed.replace(old, new, 1)
    notify("textDocument/didChange", {"textDocument": {"uri": uri, "version": 2}, "contentChanges": [{"text": changed}]})
    diagnostics.pop(uri, None)
    end = time.time() + 90
    while time.time() < end:
        pump(1)
    # Pull diagnostics too (rust-analyzer computes its own on request).
    items = diagnostics.get(uri, [])
    lines[:] = changed.split("\n")
    for p in json.load(open(os.environ.get("TYPO_PROBES", os.path.join(HERE, "typo_probes.json")))):
        at = pos(p["needle"], p["word"], p.get("nth", 0), p.get("offset", 0))
        row = {"spot": "with the typo: " + p["name"], "line": at["line"] + 1}
        for kind in p["ask"]:
            method = {"hover": "textDocument/hover", "definition": "textDocument/definition", "completion": "textDocument/completion"}[kind]
            row[kind] = short(request(method, {"textDocument": td, "position": at}))
        results.append(row)
        print(json.dumps(row), file=sys.stderr)
    results.append({"spot": "typo " + typo, "diagnostics": [
        {"line": x["range"]["start"]["line"] + 1, "col": x["range"]["start"]["character"], "message": x["message"][:200]} for x in items]})
json.dump(results, open(out_path, "w"), indent=1)
request("shutdown", None, 10)
notify("exit", None)
proc.wait(timeout=20)
