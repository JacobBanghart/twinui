"""uiautomator XML on stdin -> one line per node with text or a description: text|desc|x,y."""
import re
import sys
import xml.etree.ElementTree as ET

for node in ET.fromstring(sys.stdin.read()).iter("node"):
    text, desc = node.get("text") or "", node.get("content-desc") or ""
    if not (text or desc):
        continue
    b = [int(v) for v in re.findall(r"\d+", node.get("bounds", "[0,0][0,0]"))]
    print(f"{text}|{desc}|{(b[0] + b[2]) // 2},{(b[1] + b[3]) // 2}")
