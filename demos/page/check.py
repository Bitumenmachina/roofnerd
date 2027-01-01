"""The written pages read back against each party's own sheet (demos/page.md, p1 to p7 and s1 to s4). Run by demos/page.sh."""
import base64, csv, html, json, re, struct, sys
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

class Page(HTMLParser):
    """Rows (`data-row="<which list>"`) with the words of each named cell; the words of the page; the tags it opens."""
    VOID = {"meta", "br", "input", "img", "link", "hr"}
    def __init__(self, text):
        super().__init__(); self.rows, self.words, self.tags, self.stack, self.attrs = [], [], [], [], []
        self.feed(text)
    def handle_starttag(self, tag, attrs):
        a = dict(attrs); self.tags.append(tag); self.attrs += attrs
        if tag in self.VOID: return
        row = self.stack[-1][1] if self.stack else None
        if "data-row" in a:
            row = {"list": a["data-row"], "sure": a.get("data-sure", ""), "at": a.get("data-at", ""), "ref": a.get("data-ref", "")}
            self.rows.append(row)
        cell = a.get("data-cell") or (self.stack[-1][2] if self.stack else None)
        self.stack.append((tag, row, cell))
    def handle_endtag(self, tag):
        while self.stack and self.stack.pop()[0] != tag: pass
    def handle_data(self, d):
        if self.stack and self.stack[-1][0] in ("script", "style"): return
        self.words.append(d)
        if self.stack and self.stack[-1][1] is not None and self.stack[-1][2]:
            _, row, cell = self.stack[-1]; row[cell] = (row.get(cell, "") + d).strip()
    def of(self, which): return [r for r in self.rows if r["list"] == which]
    def text(self): return re.sub(r"\s+", " ", " ".join(self.words))

def glb(text):
    m = re.search(r'<script type="text/plain" id="house">([A-Za-z0-9+/=\s]*)</script>', text)
    return base64.b64decode(m.group(1)) if m and m.group(1).strip() else b""

def unpacked(b):
    """The 3D file's own words: every name, path and note in it. Its places and bounds are the house's shape, not a figure."""
    if not b: return ""
    j = json.loads(b[20:20 + struct.unpack("<I", b[12:16])[0]])
    return json.dumps({"asset": j["asset"], "nodes": j["nodes"], "materials": [m["name"] for m in j["materials"]], "meshes": [m["name"] for m in j["meshes"]]})

OURS = [open("crates/world/src/page/" + n, encoding="utf-8").read() for n in ("page.css", "view.js")]
def everything(text):
    """All that a reader of the source can read: the source less the packed 3D file, and that file unpacked. The page's own
    style and viewer are the same letters on every page of every job (4.5 is a rate of easing there): each is taken out only
    where it stands whole, letter for letter as it is in the repository; one letter of a job's in it and it is searched."""
    bare = re.sub(r'(id="house">)[^<]*', r"\1", text)
    for own in OURS: bare = bare.replace(own, "\n")
    return bare + "\n" + unpacked(glb(text))

def ways(x):
    """A figure as anybody might have written it: 1624.95, 1,624.95, 61.1, 61.10."""
    two, short = "%.2f" % x, ("%.4f" % x).rstrip("0").rstrip(".")
    out = {two, short, "{:,.2f}".format(x)}
    if "." in short: out.add("{:,}".format(int(x)) + "." + short.split(".")[1])
    return out

NUMBER = re.compile(r"(?<![\w.,#-])\d[\d,]*(?:\.\d+)?(?![\w]*\.?\d)")
def numbers(text): return {n.rstrip(",") for n in NUMBER.findall(text)}

def own(P):
    """482P (demos/page.md, "A party's page says its own work, in its own words"): read off the pages as written."""
    import subprocess
    jobs = {"h": T + "/h.json", "a": T + "/a.json", "s": T + "/studio.json"}
    paths = {n: set(re.findall(r'"([a-z]+(?:-[a-z]+)*-\d{4,})"', open(j, encoding="utf-8").read())) for n, j in jobs.items()}
    by_number = {n: {int(p.rsplit("-", 1)[1]): p for p in ps} for n, ps in paths.items()}
    def thing(n, token):
        """A row's thing: its key on a party's page ("n17"), or its path on the builder's."""
        return by_number[n].get(int(re.sub(r"\D", "", token.rsplit("-", 1)[-1]) or 0), "")
    shown = {}
    def show(n, path):
        # Read a row at a time: a name longer than its column has one space before its figure, and a reader that let the
        # gap run over the line's end took the next row with it (a wall's plan length, after outside net length came in).
        if (n, path) not in shown:
            out = subprocess.run([P, "show", jobs[n], path], capture_output=True, text=True).stdout
            shown[n, path] = {m[3].strip(): (m[2] or "", m[4].split("  (")[0].strip()) for m in re.finditer(r"^[ \t]*(=)?[ \t]*([~?])?[ \t]+(\S(?:.*?\S)?)[ \t]{2,}(.*)$", out, re.M)}
        return shown[n, path]
    def near(said, figure):
        """The page's figure is the program's, to the places the page shows."""
        a, b = re.match(r"(-?[\d,.]+) *(.*)$", said or ""), re.match(r"(-?[\d,.]+) *(.*)$", figure or "")
        if not a or not b or a.group(2) != b.group(2): return False
        places = len(a.group(1).partition(".")[2])
        return abs(float(a.group(1).replace(",", "")) - float(b.group(1).replace(",", ""))) <= 0.5 * 10 ** -places + 1e-9
    def in_feet(text):
        """`20'-0"` as a drawing writes it, `9' 6"` or `9 ft` as the program shows it: feet."""
        m = re.match(r"""(-?)(\d+)'[- ](\d+)(?: (\d+)/(\d+))?"$""", text or "")
        if m: return (-1 if m[1] else 1) * (int(m[2]) + (int(m[3]) + (int(m[4]) / int(m[5]) if m[4] else 0)) / 12)
        m = re.match(r"(-?[\d,.]+) (?:ft|LF)$", text or "")
        return float(m[1].replace(",", "")) if m else None
    def near_length(said, figure):
        """A length on the architect's page is the program's to the nearest quarter inch (contract 499P)."""
        a, b = in_feet(said), in_feet(figure)
        return "'" in (said or "") and a is not None and b is not None and abs(a - b) <= 0.125 / 12 + 5e-5
    def page(name): return source("own-" + name)

    # 5. The architect's page gives each thing its size.
    wants = {"wall": [("length", "plan length"), ("height", "height")], "floor": [("area", "plan area")], "room": [("area", "floor area")],
             "plane": [("area", "surface area"), ("pitch", "pitch")], "pipe": [("length", "true length")], "duct": [("length", "true length")],
             "cable": [("length", "true length")], "beam": [("length", "length")], "door": [("width", "width"), ("height", "height")],
             "window": [("width", "width"), ("height", "height")], "opening": [("width", "width"), ("height", "height")]}
    for n in jobs:
        seen, wrong = {}, []
        for r in Page(page(n + "-architect")).of("drawn"):
            path = thing(n, r["at"].split(" ")[0])
            kind = path.rsplit("-", 1)[0]
            if kind not in wants: continue
            seen[kind] = seen.get(kind, 0) + 1
            size, facts = r.get("size", ""), show(n, path)
            for word, label in wants[kind]:
                # A wall is read at its outside face, or, a partition, by its length on its center line (call 505).
                if kind == "wall" and word == "length" and "outside length " in size: label = "outside length"
                flag, figure = facts.get(label, ("", ""))
                figure = figure.replace(" (on its center line)", "")
                m = re.search(r"""\b%s (-?\d+'-\d+(?: \d+/\d+)?"|-?[\d,.]+ [A-Za-z0-9/]+)""" % word, size)
                ok = bool(m) and (m.group(1) == figure if label == "pitch" else near(m.group(1).rstrip(","), figure) if word == "area" else near_length(m.group(1), figure))
                if not ok or r["sure"] not in ("Known", "Assumed", "Unknown") or (flag and r["sure"] == "Known"):
                    wrong.append((path, word, figure, size, r["sure"]))
        if n == "h":
            # By hand: the sample's first wall, 40 ft on its center line, 6 in walls at both ends: 40'-6" to the outside corners.
            first = next((r.get("size", "") for r in Page(page("h-architect")).of("drawn") if thing("h", r["at"].split(" ")[0]) == "wall-0010"), "")
            if "outside length 40'-6\"" not in first: wrong.append(("wall-0010", "outside length", "40'-6\"", first, ""))
        need = set(wants) if n == "s" else {"wall", "floor", "room", "plane", "pipe", "door", "window"}
        check("482P-5", not wrong and need <= set(seen), "%s, the architect: %s things with their sizes, %d sizes wrong %s" % (n, sum(seen.values()), len(wrong), wrong[:2]) + ("" if need <= set(seen) else "; none of %s" % sorted(need - set(seen))))

    # 6. No page for the owner, the architect, the supplier or a subcontractor holds a tag of the program, or the builder's working notes.
    def chunk(text):
        b = glb(text)
        return b[20:20 + struct.unpack("<I", b[12:16])[0]].decode("utf-8") if b else ""
    in_3d = {}
    for n, j in jobs.items():
        subprocess.run([P, "export", "gltf", j, T + "/own-%s.glb" % n], capture_output=True)
        b = open(T + "/own-%s.glb" % n, "rb").read()
        in_3d[n] = {x["extras"]["path"] for x in json.loads(b[20:20 + struct.unpack("<I", b[12:16])[0]])["nodes"] if "path" in x.get("extras", {})}
    for n in jobs:
        for who in ("owner", "architect", "supplier", "subcontractor", "15", "16"):
            text = page(n + "-" + who)
            if who in ("15", "16") and not text: continue
            all_of = re.sub(r'(id="house">)[^<]*', r"\1", text) + chunk(text)
            found = sorted(p for p in paths[n] if re.search(re.escape(p) + r"(?!\d)", all_of))
            check("482P-6", bool(text) and not found, "%s, %s: %d tags of the program in the file and its 3D %s" % (n, who, len(found), found[:4]))
            # A tap still finds its thing: every thing a row is on that the 3D has is there under the row's own word for it.
            keys = {str(x["extras"]["path"]) for x in json.loads(chunk(text) or '{"nodes":[]}')["nodes"] if "path" in x.get("extras", {})}
            rows_at = {t for r in Page(text).rows for t in r["at"].split()}
            lost = sorted(t for t in rows_at if thing(n, t) in in_3d[n] and t not in keys)
            check("482P-6", not lost, "%s, %s: %d things on rows that the 3D file has are not under their row's key %s" % (n, who, len(lost), lost[:4]))
        levels = re.findall(r"^\s+level-\d{4}\s+(.*?)\s+\[level\]", subprocess.run([P, "show", jobs[n]], capture_output=True, text=True).stdout, re.M)
        rows_ = [r for r in Page(page(n + "-subcontractor")).of("scope") if thing(n, r["at"] or "-0").rsplit("-", 1)[0] in ("wall", "floor", "room", "door", "window", "pipe")]
        bare = [r.get("where", "") for r in rows_ if not any(r.get("where", "").endswith(", " + l) for l in levels)]
        check("482P-6", bool(rows_) and not bare, "%s, a sub's rows are named with their level: %d rows, %d without %s" % (n, len(rows_), len(bare), bare[:3]))
        for who, which, sheet, first in (("supplier", "quote", "supplier", "What to quote"), ("subcontractor", "scope", "subcontractor", "Ref")):
            text = Page(page(n + "-" + who)).text()
            r = list(csv.reader(open("%s/own-%s-%s.csv" % (T, n, sheet), newline="")))
            i = next(k for k, x in enumerate(r) if x and x[0] == first)
            notes = [dict(zip(r[i], x)).get("Note", "") for x in r[i + 1:] if len(x) == len(r[i])]
            parts = [p for note in notes for p in note.split("; ") if p]
            why = [p for p in parts if p.startswith("its quantity: ") or "of its lines" in p]
            held = [p for p in why if p.replace("its quantity: ", "") in text or p in text]
            waste = [p for p in parts if "waste" in p.lower()]
            lost = [p for p in waste if p not in text]
            named = re.findall(r"its quantity:|of its lines|no quantity:|Not in this list: [^.]*cost type", text)
            check("482P-6", not held and not lost and not named, "%s, %s: %d working notes on the sheet, on the page %s %s; %d wastes, lost %s" % (n, who, len(why), held[:2], named[:3], len(waste), lost[:2]))
    pm = page("s-pm")
    out_of_fold = re.sub(r"<details(?! open)[^>]*>.*?</details>", "", pm, flags=re.S)
    folds = [m for m in re.findall(r"<details(?! open)[^>]*><summary>(.*?)</summary>(.*?)</details>", pm, re.S) if "leaves out" in m[1]]
    check("482P-6", "leaves out" not in out_of_fold and len(folds) == 1 and re.search(r"<span>\d+", folds[0][0]) is not None, "the PM's working notes are under a shut fold with a count: %d fold, %s out of it" % (len(folds), "something" if "leaves out" in out_of_fold else "nothing"))

    # The keys hide no loss: each stands for one thing of the job, and no two things share one.
    for n in jobs:
        shared = len(paths[n]) - len(by_number[n])
        check("482P-6", shared == 0, "%s: %d things, %d that share a key with another" % (n, len(paths[n]), shared))
        for who in ("owner", "architect", "supplier", "subcontractor", "15", "16"):
            text = page(n + "-" + who)
            if not text: continue
            rows_ = Page(text).rows
            keys = [t for r in rows_ for t in r["at"].split()] + [re.sub(r"^No\. (\d+): .*$", r"\1", r["ref"], flags=re.S) for r in rows_ if r["ref"]]  # "No. 12: Paint, two coats" since contract 501F
            keys += [x["extras"]["path"] for x in json.loads(chunk(text) or '{"nodes":[]}')["nodes"] if "path" in x.get("extras", {})]
            told_ = re.search(r'<script type="application/json" id="told">(.*?)</script>', text, re.S) or re.search(r'id="trades">(.*?)</script>', text, re.S)
            if told_:
                told_ = json.loads(told_.group(1))
                keys += [k for part in ("of", "carries", "shapes", "runs") for k in told_[part]] + told_["work"]
            lost = sorted({k for k in keys if not re.fullmatch(r"n?\d+", k) or int(k.lstrip("n")) not in by_number[n]})
            check("482P-6", not lost and (bool(keys) or not rows_) and bool(told_), "%s, %s: %d keys, %d that are no thing of the job %s" % (n, who, len(keys), len(lost), lost[:4]))

    read = Page(page("s-pm")).text()
    tags = [p for p in paths["s"] if re.search(re.escape(p) + r"(?!\d)", read)]
    check("482P-6", not tags and 'wall 2 on Ground floor' in read, "the PM reads no tag of the program, a thing by its name and level: %s" % tags[:4])

    # 7. A sub's page for 15 or 16 says what of its trade is drawn and not priced: a row each since contract 538F, as the request has it.
    def unpriced(text):
        rows_ = re.findall(r'<div class="row.*?(?=<div class="row|</section>|<h[1-6]|$)', text, re.S)
        return " | ".join(re.sub(r"\s+", " ", re.sub(r"<[^>]+>", " ", r)).strip() for r in rows_ if "no price of ours" in r)
    words = unpriced(page("s-15"))
    # Its name is what is read: a row under a list's scope (class "placed") hides what it is, and these name themselves.
    check("482P-7", not re.search(r'class="row [^"]*placed[^"]*" data-row="unlisted"', page("s-15")), "the unlisted rows show their names")
    check("482P-7", "Kitchen sink" in words and "Water heater" in words and "Ceiling light" not in words, "the studio's division 15: %s" % (words[:260] or "says nothing"))
    check("482P-7", bool(page("h-15")) and "no price of ours" not in page("h-15"), "the sample, all of it priced, does not say it")
    words = unpriced(source("b-15"))
    check("482P-7", "duct 1" in words and "Kitchen sink" not in words and "Water heater" not in words, "with no fixture drawn it names the duct alone: %s" % words[:160])

    # 8. The homeowner's count is of things with dollars.
    for n in jobs:
        r = list(csv.reader(open("%s/own-%s-vif.csv" % (T, n), newline="")))
        rows_ = [x for x in r[1:] if len(x) > 3 and x[0] == "[  ]"]
        dollars = sum(1 for x in rows_ if x[1].startswith("$"))
        rest = len(rows_) - dollars
        for who, text in (("page", Page(page(n + "-owner")).text()), ("proposal", open("%s/own-%s-proposal.txt" % (T, n)).read())):
            ok = (not dollars or re.search(r"\b%d things?\b" % dollars, text)) and (not rest or re.search(r"\b%d%s to check; no cost is tied to (it|them)" % (rest, " more" if dollars else ""), text) and "not priced yet" not in text.replace("Not priced yet", ""))
            got = re.findall(r"rests on \d+ things?|\d+ more [a-z ]+yet|\d+(?: more)? to check; no cost is tied to \w+|^\s*\d+ things?\s*$", text, re.M)
            check("482P-8", bool(ok), "%s, the %s: %d with dollars, %d without; it says %s" % (n, who, dollars, rest, got))
    text = open(T + "/own-s-proposal.txt").read()
    part = re.search(r"Yours to decide\n(.*?)(?:\n\n|$)", text, re.S)
    part = part.group(1) if part else ""
    wrong = re.findall(r"opening|pipe|duct|wiring|beam|footing", part)
    check("482P-8", bool(part) and not wrong and "beam" in text, "under Yours to decide nothing with nothing to decide: %s; said elsewhere: %s" % (wrong, "beam" in text))

    # 9. An empty job's PM page says "Nothing yet".
    text = Page(source("empty-pm")).text()
    check("482P-9", "Nothing yet" in text and "Nothing in these" not in text and "Nothing to verify" not in text, "the empty PM's page: %s" % text[:200])

if len(sys.argv) > 2:
    own(sys.argv[2]); sys.exit(1 if fails else 0)

shed = {who: source("shed-" + who) for who in ("owner", "architect", "supplier", "subcontractor", "pm")}
page = {who: Page(t) for who, t in shed.items()}
def rows(who, which, *cells): return [tuple(r.get(c, "") for c in cells) for r in page[who].of(which)]

got = rows("supplier", "quote", "what", "figure", "sure")
check("p1", got == [("Lap siding", "182.25 SF", "Assumed")], "the yard's rows: %s" % got)
got = rows("subcontractor", "scope", "what", "where", "figure", "sure")
check("p2", got == [("Paint", "wall 1, Main", "182.25 SF", "Assumed")], "the subcontractor's rows in division 9: %s" % got)
got = {r[0]: r[1:] for r in rows("pm", "budget", "what", "figure", "hours")}
want = {"Material": ("$1,117.19", ""), "Labor": ("$278.39", "4.56 hr"), "Subcontract": ("$249.68", ""), "Job cost": ("$1,645.26", "")}
check("p3", all(got.get(k) == v for k, v in want.items()), "the PM's budget: %s" % {k: got.get(k) for k in want})
got = rows("pm", "verify", "what", "figure")
check("p3", got == [("wall 1", "$1,645.26")], "the PM's list to verify: %s" % got)
got = [r for r in rows("architect", "drawn", "what", "sure") if r[0].startswith("wall")]
check("p4", got == [("wall 1", "Assumed"), ("wall 2", "Known")], "the architect's list: %s" % got)
for who in ("architect", "owner"):
    got = rows(who, "verify", "what", "figure", "where")
    # Call 469 point 3: the list to verify is the builder's; the homeowner is given how many things and the dollars on them.
    check("p4" if who == "architect" else "p5", got == ([("wall 1", "", "Main")] if who == "architect" else []), "to verify, the %s: %s" % (who, got))
got = rows("owner", "price", "what", "figure", "sure")
check("p5", got == [("Price", "$1,990.60", "Assumed")], "the owner's price: %s" % got)
check("p5", "1 wall" in page["owner"].text(), "it says nothing is priced on 1 wall")

BUILDERS = [6.13, 61.10, 1.37, 1117.19, 278.39, 249.68, 4.56, 1645.26, 180.98, 164.36, 1826.24]
for who in ("supplier", "subcontractor", "architect", "owner"):
    all_of, seen = numbers(everything(shed[who])), []
    for x in BUILDERS + ([] if who == "owner" else [1990.60]):
        seen += [w for w in ways(x) if w in all_of]
    check("p6", bool(shed[who]) and not seen, "the %s's file holds none of the builder's figures%s" % (who, ": but %s" % seen if seen else ""))
found = [x for x in BUILDERS if ways(x) & numbers(everything(shed["pm"]))]
check("p6", len(found) == 5 and not ways(1990.60) & numbers(everything(shed["pm"])), "the same search over the PM's file finds %s, and no price" % found)

words = source("words"); p = Page(words)
check("p7", "Shed </script><img src=x onerror=alert(1)> & Co" in p.text() and "img" not in p.tags, "the title reads as it was typed and opens no tag")

# ---- The sample
house = {who: source("h-" + who) for who in ("owner", "architect", "supplier", "subcontractor", "pm")}
hp = {who: Page(t) for who, t in house.items()}
def table(name, first):
    r = list(csv.reader(open("%s/h-%s.csv" % (T, name), newline="")))
    i = next(k for k, x in enumerate(r) if x and x[0] == first); out = []
    for x in r[i + 1:]:
        if not any(x) or len(x) < 3 : break
        out.append(dict(zip(r[i], x)))
    return out
def same(said, x, unit=""):
    """The page's figure is the sheet's, to the places the page shows."""
    m = re.match(r"^\$?(-?[\d,]+(?:\.(\d+))?)\s*(.*)$", said)
    return bool(m) and abs(float(m.group(1).replace(",", "")) - float(x)) <= 0.5 * 10 ** -len(m.group(2) or "") + 1e-9 and m.group(3) == unit and (len(m.group(2) or "") >= 2 or float(m.group(1).replace(",", "")) == float(x))
def row_for_row(who, which, sheet, fits):
    mine = hp[who].of(which); left = list(mine); wrong = []
    for s in sheet:
        k = next((k for k, r in enumerate(left) if fits(r, s)), None)
        if k is None: wrong.append(s)
        else: left.pop(k)
    check("s1", len(mine) == len(sheet) and not wrong and not left, "%s, %s: %d rows on the page, %d on the sheet, %d that differ%s" % (who, which, len(mine), len(sheet), len(wrong), ": %s" % wrong[:2] if wrong else ""))

def quoted(note):
    """What of the sheet's Note is the yard's or a sub's (482P): the waste, work not new, what was rounded from,
    and on a sub's (contract 501F) how high a thing is set and that it is to verify on site."""
    head, mark, to_verify = note.partition("to verify on site: ")
    said = [p for p in head.split("; ") if p.startswith(("includes ", "all of it on ", "longest ", "by the foot: ")) or p.endswith((" worked out", " to verify on site", " in AFF")) or p == "verify on site" or re.match(r"\d+ pieces?$", p)]
    return "; ".join(said + ([mark + to_verify] if mark else []))
row_for_row("supplier", "quote", table("supplier", "What to quote"), lambda r, s: r.get("what") in (s["What to quote"], "%s, %s" % (s["What to quote"], s["Note"].split("; ")[0])) and same(r.get("figure", ""), s["Quantity"], s["Unit"]) and r["sure"] == s["How sure"] and r.get("note", "") == quoted(s["Note"]))
def to_the_hundredth(said, x):
    """A sub's length is the sheet's to the hundredth of a foot (contract 499P): 1.6971 reads 1.7 LF, where it read 1.6971 LF."""
    m = re.match(r"^(-?[\d,]+(?:\.\d{1,2})?) LF$", said)
    return bool(m) and abs(float(m.group(1).replace(",", "")) - round(float(x), 2)) < 1e-9
row_for_row("subcontractor", "scope", table("subcontractor", "Ref"), lambda r, s: r["ref"] == s["Ref"] and r.get("what") == s["Scope"] and (r.get("where") == s["Where"] or r.get("where", "").startswith(s["Where"] + ", ")) and (to_the_hundredth(r.get("figure", ""), s["Quantity"]) if s["Unit"] == "LF" else same(r.get("figure", ""), s["Quantity"], s["Unit"])) and r["sure"] == s["How sure"] and r.get("note", "") == quoted(s["Note"]))
row_for_row("pm", "line", table("pm", "Element"), lambda r, s: r.get("where") == s["Element"] and r.get("what") == s["Line"] and same(r.get("figure", ""), s["Amount"]) and (not s["Hours"] or same(r.get("hours", ""), s["Hours"], "hr")) and r["sure"] == s["How sure"])
budget = [dict(zip(("n", "a"), (x[0], x[1]))) for x in csv.reader(open(T + "/h-pm.csv", newline="")) if len(x) == 5 and re.match(r"^\d+\.\d\d$", x[1] or "") and x[4] in ("Known", "Assumed")]
row_for_row("pm", "budget", budget, lambda r, s: r.get("what") == s["n"] and same(r.get("figure", ""), s["a"]))
# The sheet's foot is two sentences, not rows of something to check (call 479): what rides on the questions, counted once, and
# what sits on the findings. They are told from rows by having no What; the PM's page says the findings' sentence as a note,
# and the architect's page, which shows no dollars (s2), says neither.
whole = table("vif", "Done")
verify = [s for s in whole if s["Item"]]
foot = [s["To do"] for s in whole if not s["Item"]]
check("s1", len(foot) == 2 and foot[0].startswith("Rows share line items: do not add them up. Each counted once, ") and foot[1].startswith("Findings, clashes with all of it Known"), "the sheet's foot is its two sentences: %s" % [f[:40] for f in foot])
check("s1", len(foot) == 2 and foot[1] in html.unescape(hp["pm"].text()), "the PM's page says the findings' sentence as the sheet does")
row_for_row("pm", "verify", verify, lambda r, s: r.get("what") == s["Item"] and r.get("where", "") == s["Location"] and r.get("note") == s["To do"] and r.get("figure") == s["Cost impact"])
order = [r.get("what") for r in hp["pm"].of("verify")]
check("s1", order == [s["Item"] for s in verify], "the PM's list to verify is in the order of its dollars")
check("s1", not hp["owner"].of("verify"), "the owner's page has no row of the builder's list to verify")
for who in ("architect",):
    # A run's type is said as its trade writes it (contract 499P): "Duct 16 in × 8 in, assumed" and "Duct 6 in round, assumed" on the builder's list.
    def drawn_as(what):
        m = re.match(r"^Duct (\S+) in × (\S+) in, assumed$", what)
        if m: return '%s" x %s" duct' % m.groups()
        return {"Duct 6 in round, assumed": '6" round duct', "Cable 0.4 in round, assumed": "cable"}.get(what, what)
    row_for_row(who, "verify", verify, lambda r, s: r.get("what") == drawn_as(s["Item"]) and r.get("where", "") == s["Location"] and r.get("note") == s["To do"] and not r.get("figure"))
price = re.search(r"^\s*PRICE\s+(\S+)", open(T + "/h-estimate.txt").read(), re.M).group(1)
got = [r.get("figure") for r in hp["owner"].of("price")]
# The estimate's price is marked since contract 482E; the owner's page says in words that it is not firm.
check("s1", ["~" + g for g in got] == [price] == ["~$468,909.98"], "the owner's price %s, the estimate's %s" % (got, price))

est = open(T + "/h-estimate.txt").read() + "\n" + open(T + "/h-pm.csv").read() + "\n" + open(T + "/h-estimate.csv").read()
money = {float(m.replace(",", "")) for m in re.findall(r"\$(-?[\d,]+\.\d+)", est)}
for name, first in (("pm", "Element"), ("estimate", None)):
    rows_ = list(csv.reader(open("%s/h-%s.csv" % (T, name), newline="")))
    head = next(r for r in rows_ if "Amount" in r)
    take = [i for i, h in enumerate(head) if h in ("Amount", "Hours", "Unit cost", "Unit price", "Price")]
    for r in rows_:
        for i in take:
            if i < len(r) and re.fullmatch(r"\d+(\.\d+)?", r[i]): money.add(float(r[i]))
for m in re.findall(r"([\d,]+\.\d+) hr", est): money.add(float(m.replace(",", "")))
money.discard(0.0)
for who in ("supplier", "subcontractor", "architect", "owner"):
    own = set()
    if who in ("supplier", "subcontractor"):
        own = {float(s["Quantity"]) for s in table(who, "What to quote" if who == "supplier" else "Ref") if re.fullmatch(r"[\d.]+", s["Quantity"])}
    drawn = {float(n.replace(",", "")) for r in hp[who].of("drawn") for n in numbers(r.get("size", ""))}
    listed = {float(n.replace(",", "")) for r in hp[who].of("verify") for n in numbers(r.get("note", "") + " " + r.get("what", ""))}
    # The homeowner's dollars are the proposal's own, and no others: the price, the parts, the allowances, what rests on the checks.
    proposal = re.findall(r"\$\s?\d[\d,.]*", open(T + "/h-proposal.txt").read())
    if who == "owner": own |= {float(d[1:].strip().replace(",", "")) for d in proposal}
    look = {x for x in money if x != int(x)}
    both = {x for x in look if any(abs(round(o, 2) - round(x, 2)) < 1e-9 for o in own | drawn | listed)}
    all_of = numbers(everything(house[who]))
    seen = sorted(x for x in look - both if ways(x) & all_of)
    check("s2", bool(house[who]) and len(look - both) > 100 and not seen, "the %s's file: %d of the builder's figures looked for, none found%s (%d more are also a quantity or a size on that sheet: %s)" % (who, len(look - both), ", but %s" % seen[:8] if seen else "", len(both), sorted(both)[:6]))
    dollars = re.findall(r"\$\s?\d[\d,.]*", hp[who].text())
    check("s2", dollars == (proposal if who == "owner" else []), "dollars read on the %s's page: %s" % (who, dollars))

def keyed(b):
    """The 3D file with each path written as the key the page has it under (482P): the job's numbers, on a page handed out."""
    n = struct.unpack("<I", b[12:16])[0]
    words = re.sub(r'(?<![a-z0-9-])[a-z]+(?:-[a-z]+)*-0*(\d+)(?![a-z0-9-])', r"n\1", b[20:20 + n].decode("utf-8")).rstrip().encode()
    words += b" " * (-len(words) % 4)
    return b[:8] + struct.pack("<II", 20 + len(words) + len(b) - 20 - n, len(words)) + b[16:20] + words + b[20 + n:]
real = open(T + "/h.glb", "rb").read()
for who, text in house.items():
    bare = re.sub(r'(id="house">)[^<]*', r"\1", text)
    hits = re.findall(r"(?i)\b(?:https?|wss?|ftp):|//[a-z0-9-]+\.[a-z]{2,}|www\.|\b[a-z0-9-]+\.(?:com|org|net|io|dev)\b|url\(|@import|fetch\(|XMLHttpRequest|WebSocket|EventSource|sendBeacon|import\(", bare)
    tags = [a for a in Page(text).attrs if a[0] in ("src", "href", "action", "srcset", "poster", "data")]
    shut = "default-src 'none'" in text
    check("s3", bool(text) and not hits and not tags and shut, "the %s's file names no address and fetches nothing (%d KB)%s" % (who, len(text) // 1024, " but %s %s" % (hits[:3], tags[:3]) if hits or tags else ""))
    check("s4", glb(text) == (real if who == "pm" else keyed(real)), "the %s's file carries the 3D file `export gltf` writes, byte for byte" % who)
sys.exit(1 if fails else 0)
