"""A party's page opens on that party's work: what can be read from the file (demos/page.md, q2 to q4, q7). Run by demos/page.sh."""
import base64, json, math, re, struct, sys
from html.parser import HTMLParser

T = sys.argv[1]
fails = 0

def check(point, ok, said):
    global fails
    print(("PASS " if ok else "FAIL ") + point + ": " + said)
    fails += not ok

def source(name):
    try:
        return open("%s/%s.html" % (T, name), encoding="utf-8").read()
    except FileNotFoundError:
        return ""

def told(text):
    m = re.search(r'<script type="application/json" id="trades">(.*?)</script>', text, re.S)
    return json.loads(m.group(1)) if m else {}

def model(text):
    m = re.search(r'<script type="text/plain" id="house">([A-Za-z0-9+/=]+)</script>', text)
    if not m: return {}, b""
    b = base64.b64decode(m.group(1)); n = struct.unpack("<I", b[12:16])[0]
    return json.loads(b[20:20 + n]), b[28 + n:]

class Rows(HTMLParser):
    def __init__(self, text):
        super().__init__(); self.rows, self.stack, self.words = [], [], []
        self.feed(text)
    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        if tag in ("meta", "br", "input", "img", "link", "hr"): return
        row = self.stack[-1][1] if self.stack else None
        if "data-row" in a:
            row = {"at": a.get("data-at", "").split(), "cells": {}}; self.rows.append(row)
        self.stack.append((tag, row, a.get("data-cell") or (self.stack[-1][2] if self.stack else None)))
    def handle_endtag(self, tag):
        while self.stack and self.stack.pop()[0] != tag: pass
    def handle_data(self, d):
        if not self.stack or self.stack[-1][0] in ("script", "style"): return
        self.words.append(d)
        _, row, cell = self.stack[-1]
        if row is not None and cell: row["cells"][cell] = (row["cells"].get(cell, "") + d).strip()
    def text(self): return re.sub(r"\s+", " ", " ".join(self.words))

page = source("h-sub15"); t = told(page); doc, bin_ = model(page)
nodes = {n["extras"]["path"]: n for n in doc.get("nodes", []) if n.get("extras", {}).get("path")}

# q2: what each run carries, against the name the sample gives it
kinds = t.get("lines", []); carries = t.get("carries", {})
def kind_of(path):
    k = carries.get(path)
    return kinds[k]["name"] if k is not None and k < len(kinds) else None
want = {"cold": "Cold water", "water service": "Cold water", "hot": "Hot water", "waste": "Waste", "soil stack": "Waste", "building drain": "Waste", "vent": "Vent", "refrigerant": "Refrigerant"}
pipes = [(n["name"], p) for p, n in nodes.items() if n["extras"]["kind"] == "pipes"]
cables = [(n["name"], p) for p, n in nodes.items() if n["extras"]["kind"] == "cables"]
wrong = [(name, kind_of(p)) for name, p in pipes if kind_of(p) != next((v for k, v in want.items() if name.startswith(k)), "?")]
wrong += [(name, kind_of(p)) for name, p in cables if kind_of(p) != "Wiring"]
check("q2", len(pipes) == 63 and len(cables) == 16 and not wrong, "%d pipes and %d cables, %d told wrong %s" % (len(pipes), len(cables), len(wrong), wrong[:3]))
rgb = {k["name"]: k["rgb"] for k in kinds}
apart = math.dist(rgb["Wiring"], rgb["Hot water"]) if "Wiring" in rgb and "Hot water" in rgb else 0
all_apart = min((math.dist(a, b) for i, a in enumerate(rgb.values()) for b in list(rgb.values())[i + 1:]), default=0)
check("q2", apart > 150 and all_apart > 60, "wiring is %.0f from hot water; the nearest two of %s are %.0f apart" % (apart, list(rgb), all_apart))

# q3: fixtures drawn by their shapes, inside their own boxes
shapes = t.get("shapes", {})
def bounds_ft(node):
    a = doc["accessors"][doc["meshes"][node["mesh"]]["primitives"][0]["attributes"]["POSITION"]]
    return a["min"], a["max"]
for word in ("bathtub", "water closet", "lavatory"):
    mine = [(p, n) for p, n in nodes.items() if n["extras"]["kind"] == "fixtures" and n["name"].lower().startswith(word)]
    blocks, out = [], []
    for p, n in mine:
        s = shapes.get(p, {}); lo, hi = bounds_ft(n); a = math.radians(s.get("a", 0) / 1000)
        blocks.append(len(s.get("b", [])))
        for x, y, z, w, h, d, round_, made in s.get("b", []):
            c, sn = abs(math.cos(a)), abs(math.sin(a))
            half = ((w * c + d * sn) / 2, h / 2, (w * sn + d * c) / 2)
            for k, at in enumerate((x, y, z)):
                if (at - half[k]) / 1000 < lo[k] - 0.0035 or (at + half[k]) / 1000 > hi[k] + 0.0035: out.append((n["name"], k))
    check("q3", bool(mine) and min(blocks, default=0) > 1 and not out, "%s: %d in the 3D file, blocks %s, %d outside the box %s" % (word, len(mine), blocks, len(out), out[:3]))

# q4: what has no shape in the 3D is said on its row, and once how many
paths = {"n%d" % int(p.rsplit("-", 1)[1]): p for p in re.findall(r'"([a-z]+(?:-[a-z]+)*-\d{4,})"', open(T + "/h.json", encoding="utf-8").read())}
NOT_THINGS = ("job", "level", "storey", "system", "type", "condition", "material", "drawing", "prior", "bid", "room line")
for who in ("h-architect", "h-owner", "h-subcontractor", "h-pm"):
    text = source(who); d, _ = model(text)
    have = {n["extras"]["path"] for n in d.get("nodes", []) if n.get("extras", {}).get("path")}
    r = Rows(text); missing, wrong = set(), []
    # A page handed out has each thing under its number (482P): back to the job's path, by which its kind is told.
    for row in r.rows:
        row["at"] = [paths.get(a, a) for a in row["at"]]
    have = {paths.get(a, a) for a in have}
    for row in r.rows:
        things = [a for a in row["at"] if a.rsplit("-", 1)[0] not in NOT_THINGS]
        lacks = bool(things) and not any(a in have for a in row["at"])
        if lacks: missing.update(things)
        if lacks != (row["cells"].get("no3d") == "Not in 3D"): wrong.append((row["at"], lacks))
    said = re.findall(r"(\d[\d,]*) things? listed (?:is|are) not in the 3D\.", r.text())
    check("q4", bool(r.rows) and not wrong and said == ([str(len(missing))] if missing else []), "%s: %d things with no shape (%s), %d rows that say it wrongly %s, said once: %s" % (who, len(missing), sorted(missing)[:4], len(wrong), wrong[:2], said))

# q7: an empty list says so
for who in ("empty-supplier", "empty-subcontractor"):
    check("q7", "Nothing yet." in Rows(source(who)).text(), "%s says Nothing yet." % who)
sys.exit(1 if fails else 0)
