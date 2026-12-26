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

shed = {who: source("shed-" + who) for who in ("owner", "architect", "supplier", "subcontractor", "pm")}
page = {who: Page(t) for who, t in shed.items()}
def rows(who, which, *cells): return [tuple(r.get(c, "") for c in cells) for r in page[who].of(which)]

got = rows("supplier", "quote", "what", "figure", "sure")
check("p1", got == [("Lap siding", "180 SF", "Assumed")], "the yard's rows: %s" % got)
got = rows("subcontractor", "scope", "what", "where", "figure", "sure")
check("p2", got == [("Paint", "wall 1", "180 SF", "Assumed")], "the subcontractor's rows in division 9: %s" % got)
got = {r[0]: r[1:] for r in rows("pm", "budget", "what", "figure", "hours")}
want = {"Material": ("$1,103.40", ""), "Labor": ("$274.95", "4.5 hr"), "Subcontract": ("$246.60", ""), "Job cost": ("$1,624.95", "")}
check("p3", all(got.get(k) == v for k, v in want.items()), "the PM's budget: %s" % {k: got.get(k) for k in want})
got = rows("pm", "verify", "what", "figure")
check("p3", got == [("wall 1", "$1,624.95")], "the PM's list to verify: %s" % got)
got = [r for r in rows("architect", "drawn", "what", "sure") if r[0].startswith("wall")]
check("p4", got == [("wall 1", "Assumed"), ("wall 2", "Known")], "the architect's list: %s" % got)
for who in ("architect", "owner"):
    got = rows(who, "verify", "what", "figure", "where")
    # Call 469 point 3: the list to verify is the builder's; the homeowner is given how many things and the dollars on them.
    check("p4" if who == "architect" else "p5", got == ([("wall 1", "", "Main")] if who == "architect" else []), "to verify, the %s: %s" % (who, got))
got = rows("owner", "price", "what", "figure", "sure")
check("p5", got == [("Price", "$1,966.02", "Assumed")], "the owner's price: %s" % got)
check("p5", "1 wall" in page["owner"].text(), "it says nothing is priced on 1 wall")

BUILDERS = [6.13, 61.10, 1.37, 1103.40, 274.95, 246.60, 4.5, 1624.95, 178.74, 162.33, 1803.69]
for who in ("supplier", "subcontractor", "architect", "owner"):
    all_of, seen = numbers(everything(shed[who])), []
    for x in BUILDERS + ([] if who == "owner" else [1966.02]):
        seen += [w for w in ways(x) if w in all_of]
    check("p6", bool(shed[who]) and not seen, "the %s's file holds none of the builder's figures%s" % (who, ": but %s" % seen if seen else ""))
found = [x for x in BUILDERS if ways(x) & numbers(everything(shed["pm"]))]
check("p6", len(found) == 5 and not ways(1966.02) & numbers(everything(shed["pm"])), "the same search over the PM's file finds %s, and no price" % found)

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

row_for_row("supplier", "quote", table("supplier", "What to quote"), lambda r, s: r.get("what") == s["What to quote"] and same(r.get("figure", ""), s["Quantity"], s["Unit"]) and r["sure"] == s["How sure"] and r.get("note", "") == s["Note"])
row_for_row("subcontractor", "scope", table("subcontractor", "Ref"), lambda r, s: r["ref"] == s["Ref"] and r.get("what") == s["Scope"] and r.get("where") == s["Where"] and same(r.get("figure", ""), s["Quantity"], s["Unit"]) and r["sure"] == s["How sure"] and r.get("note", "") == s["Note"])
row_for_row("pm", "line", table("pm", "Element"), lambda r, s: r.get("where") == s["Element"] and r.get("what") == s["Line"] and same(r.get("figure", ""), s["Amount"]) and (not s["Hours"] or same(r.get("hours", ""), s["Hours"], "hr")) and r["sure"] == s["How sure"])
budget = [dict(zip(("n", "a"), (x[0], x[1]))) for x in csv.reader(open(T + "/h-pm.csv", newline="")) if len(x) == 5 and re.match(r"^\d+\.\d\d$", x[1] or "") and x[4] in ("Known", "Assumed")]
row_for_row("pm", "budget", budget, lambda r, s: r.get("what") == s["n"] and same(r.get("figure", ""), s["a"]))
# The sheet's foot is two sentences, not rows of something to check (call 479): what rides on the questions, counted once, and
# what sits on the findings. They are told from rows by having no What; the PM's page says the findings' sentence as a note,
# and the architect's page, which shows no dollars (s2), says neither.
whole = table("vif", "Done")
verify = [s for s in whole if s["What"]]
foot = [s["What to do"] for s in whole if not s["What"]]
check("s1", len(foot) == 2 and foot[0].startswith("Rows share lines of the estimate") and foot[1].startswith("Findings, clashes with all of it Known"), "the sheet's foot is its two sentences: %s" % [f[:40] for f in foot])
check("s1", len(foot) == 2 and foot[1] in html.unescape(hp["pm"].text()), "the PM's page says the findings' sentence as the sheet does")
row_for_row("pm", "verify", verify, lambda r, s: r.get("what") == s["What"] and r.get("where", "") == s["Where"] and r.get("note") == s["What to do"] and r.get("figure") == s["Riding on it"])
order = [r.get("what") for r in hp["pm"].of("verify")]
check("s1", order == [s["What"] for s in verify], "the PM's list to verify is in the order of its dollars")
check("s1", not hp["owner"].of("verify"), "the owner's page has no row of the builder's list to verify")
for who in ("architect",):
    row_for_row(who, "verify", verify, lambda r, s: r.get("what") == s["What"] and r.get("where", "") == s["Where"] and r.get("note") == s["What to do"] and not r.get("figure"))
price = re.search(r"^\s*PRICE\s+(\S+)", open(T + "/h-estimate.txt").read(), re.M).group(1)
got = [r.get("figure") for r in hp["owner"].of("price")]
# The estimate's price is marked since contract 482E; the owner's page says in words that it is not firm.
check("s1", ["~" + g for g in got] == [price] == ["~$468,084.30"], "the owner's price %s, the estimate's %s" % (got, price))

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

real = open(T + "/h.glb", "rb").read()
for who, text in house.items():
    bare = re.sub(r'(id="house">)[^<]*', r"\1", text)
    hits = re.findall(r"(?i)\b(?:https?|wss?|ftp):|//[a-z0-9-]+\.[a-z]{2,}|www\.|\b[a-z0-9-]+\.(?:com|org|net|io|dev)\b|url\(|@import|fetch\(|XMLHttpRequest|WebSocket|EventSource|sendBeacon|import\(", bare)
    tags = [a for a in Page(text).attrs if a[0] in ("src", "href", "action", "srcset", "poster", "data")]
    shut = "default-src 'none'" in text
    check("s3", bool(text) and not hits and not tags and shut, "the %s's file names no address and fetches nothing (%d KB)%s" % (who, len(text) // 1024, " but %s %s" % (hits[:3], tags[:3]) if hits or tags else ""))
    check("s4", glb(text) == real, "the %s's file carries the 3D file `export gltf` writes, byte for byte" % who)
sys.exit(1 if fails else 0)
