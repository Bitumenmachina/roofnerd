"""The yard's and the subs' rows by size (contract 469Y): reads what demos/yard.sh wrote into one folder and says PASS or
FAIL of each point. The figures looked for are worked by hand in demos/yard.md. Ends non-zero if any point fails."""
import csv, html, re, sys
from html.parser import HTMLParser

T = sys.argv[1]
fails = 0


def check(point, ok, said):
    global fails
    fails += not ok
    print("%s %s: %s" % ("PASS" if ok else "FAIL", point, said))


def table(name, first):
    """The rows under the headings, up to the first empty row, and the sentences under them."""
    rows = list(csv.reader(open("%s/%s.csv" % (T, name), encoding="utf-8-sig")))
    head = next(i for i, r in enumerate(rows) if r and r[0] == first)
    end = next((i for i in range(head + 1, len(rows)) if not any(rows[i])), len(rows))
    return [dict(zip(rows[head], r)) for r in rows[head + 1:end]], [r[0] for r in rows[end:] if r and r[0]]


def book(name, first):
    import openpyxl
    cell = lambda c: "" if c is None else ("%.6f" % c).rstrip("0").rstrip(".") if isinstance(c, float) else str(c)
    rows = [[cell(c) for c in r] for r in openpyxl.load_workbook("%s/%s.xlsx" % (T, name)).worksheets[0].iter_rows(values_only=True)]
    head = next(i for i, r in enumerate(rows) if r[0] == first)
    end = next((i for i in range(head + 1, len(rows)) if not any(rows[i])), len(rows))
    return [dict(zip(rows[head], r)) for r in rows[head + 1:end]]


class Page(HTMLParser):
    def __init__(self, name):
        super().__init__()
        self.rows, self.folds, self.heads, self.cell, self.words, self.tag = [], [], [], None, [], ""
        self.feed(open("%s/%s.html" % (T, name)).read())
        self.text = re.sub(r"\s+", " ", " ".join(self.words))

    def handle_starttag(self, tag, attrs):
        a = dict(attrs)
        self.tag = tag
        if "data-row" in a:
            self.rows.append({"list": a["data-row"], "sure": a.get("data-sure", ""), "head": self.heads[-1] if self.heads else "", "fold": self.folds[-1] if self.folds else ""})
        if tag == "summary":
            self.folds.append("")
        if tag in ("h2", "h3", "h4"):
            self.heads.append("")
        self.cell = a.get("data-cell")
        self.inside = "fold" if tag in ("summary", "b", "span", "i") and self.cell is None else ""

    def handle_endtag(self, tag):
        self.cell = None
        self.tag = "" if tag == self.tag else self.tag

    def handle_data(self, d):
        if self.tag not in ("script", "style"):
            self.words.append(d)
        if self.cell and self.rows:
            self.rows[-1][self.cell] = self.rows[-1].get(self.cell, "") + d
        elif self.tag in ("h2", "h3", "h4") and self.heads:
            self.heads[-1] += d
        elif self.tag in ("summary", "b", "span") and self.folds:
            self.folds[-1] += d + " "


num = lambda s: float(s) if re.fullmatch(r"-?[0-9.]+", s or "") else None
worked = lambda r: next((float(p.split()[0]) for p in r["Note"].split("; ") if p.endswith(" worked out")), num(r["Quantity"]))
size = lambda r: r["Note"].split("; ")[0]


def of(rows, what):
    return [(r["Quantity"], r["Unit"], size(r), r["How sure"]) for r in rows if r["What to quote"] == what]


yard, yard_under = table("small-yard", "What to quote")
note = lambda what, begins: next((r["Note"] for r in yard if r["What to quote"] == what and r["Note"].startswith(begins)), "no such row")

# ---- y24. Windows ----
got = of(yard, "Window unit")
check("y24", got == [("3", "EA", "3'-0\" x 5'-0\", Casement", "Assumed"), ("1", "EA", "8'-0\" x 4'-0\", Picture", "Assumed")], "the windows: %s" % got)
got = [note("Window unit", "3'-0\" x 5'-0\""), note("Window unit", "8'-0\" x 4'-0\"")]
check("y24", got[0].endswith("; 1 of 3 to verify on site") and got[1].endswith("; 1 of 1 to verify on site"), "their notes: %s" % got)

# ---- y25. Doors ----
got = of(yard, "Interior door, prehung")
want = [("1", "EA", "3'-0\" x 6'-8\", LH (hardware), left hand (yard), hinges left from the push side, swings away", "Assumed"), ("1", "EA", "2'-8\" x 6'-8\", hand not said", "Assumed"), ("1", "EA", "2'-8\" x 6'-8\", a pocket door", "Known")]
check("y25", got == want, "the doors: %s" % got)

# ---- y26. Framing lumber ----
FOOT = "by the foot: the job has its length, not its pieces"
for what, want in {
    "Stud, 2x6": [("11", "EA", "8'-0\" wall", "Assumed"), ("18", "EA", "9'-0\" wall", "Assumed")],
    "Plate, 2x6": [("8", "EA", "16 ft", "Assumed")],
    "Headers, two 2x10": [("37.67", "LF", "8 ft", "Assumed"), ("16.5", "LF", "10 ft", "Assumed")],
    "Joist, 2x10": [("1", "EA", "8 ft", "Assumed"), ("9", "EA", "12 ft", "Assumed"), ("7", "EA", "18 ft", "Assumed"), ("24", "EA", "over 20 ft: ask the yard", "Assumed")],
    "Rafter, 2x8": [("24", "EA", "8 ft", "Known"), ("12", "EA", "10 ft", "Known")],
    "Hip rafter, 2x10": [("48", "LF", "12 ft", "Known")],
    "Sill plate, treated, 2x6": [("20", "LF", FOOT, "Known")],
    "Rim joist": [("100", "LF", "2x10", "Assumed")],
}.items():
    got = of(yard, what)
    check("y26", got == want, "%s: %s" % (what, got))
got = [note("Headers, two 2x10", "8 ft"), note("Headers, two 2x10", "10 ft"), note("Hip rafter, 2x10", "12 ft")]
check("y26", got == ["8 ft; 12 cuts from 8 ft, the longest 3'-3\"", "10 ft; 2 pieces", "12 ft; 4 pieces"], "priced by the foot, their pieces said: %s" % got)
check("y26", FOOT in note("Rim joist", "2x10") and sum(FOOT in r["Note"] for r in yard if r["What to quote"] == "Rim joist") == 1, "the rim: %s" % note("Rim joist", ""))
check("y26", "longest 22'-0\"" in note("Joist, 2x10", "over 20 ft"), "the long joists: %s" % note("Joist, 2x10", "over 20 ft"))

# ---- y27. Sheets ----
got = {w: of(yard, w) for w in ("Wall sheathing", "Subfloor", "Plywood underlayment, 23/32 in")}
check("y27", got["Wall sheathing"] == [("10", "sheet", "4x8, 7/16 in", "Assumed")] and got["Subfloor"] == [("32", "sheet", "4x8, 23/32 in", "Assumed")] and got["Plywood underlayment, 23/32 in"] == [("10", "sheet", "4x8", "Known")], "the sheets: %s" % got)

# ---- y28. The subs' rows ----
sub, under = table("small-sub15", "Ref")
got = [("%s, %s" % (r["Where"], r.get("Level")), r["Quantity"], r.get("Size")) for r in sub]
# As the trade writes them since contract 499P: "Copper, type L, 3/4 in", "PVC drain, 3 in", "Round duct, 6 in" and "Trunk, 12 x 8 in" before.
C, D, R, K = '3/4" pipe, copper, type L', '3" pipe, PVC drain', '6" round duct, material not said', '12" x 8" duct, Trunk, material not said'
want = [("pipe 1, First floor", "10", C), ("pipe 2, First floor", "8", C), ("pipe 1, Second floor", "12", C), ("pipe 3, First floor", "6", D), ("duct 1, First floor", "10", R), ("duct 1, Second floor", "14", R), ("duct 2, First floor", "20", K)]
check("y28", got == want, "a sub's rows: %s" % got)
want = ["By size: Piping, installed: %s: First floor 18 LF, Second floor 12 LF; 30 LF in all" % C, "By size: Piping, installed: %s: First floor 6 LF; 6 LF in all" % D, "By size: Ductwork, installed: %s: First floor 10 LF, Second floor 14 LF; 24 LF in all" % R, "By size: Ductwork, installed: %s: First floor 20 LF; 20 LF in all" % K]
got = [u for u in under if u.startswith("By size: ")]
check("y28", got == want, "each size's feet under them: %s" % got)
page = Page("small-sub15")
got = {}
for r in page.rows:
    got.setdefault(r["head"].strip(), []).append(r.get("where", ""))
check("y28", [len(got.get(h, [])) for h in ("15 Mechanical: Plumbing", "15 Mechanical: HVAC")] == [4, 3], "the page keeps plumbing apart from HVAC: %s" % got)
folds = [re.sub(r"\s+", " ", f).strip() for f in page.folds]
want = ["Piping, installed, %s, First floor 2 places, 18 LF" % C, "Piping, installed, %s, Second floor 1 place, 12 LF" % C, "Ductwork, installed, %s, First floor 1 place, 20 LF" % K]
check("y28", all(w in folds for w in want), "its folds, a size a level: %s" % folds)
check("y28", all(w in page.text for w in ["30 LF in all", "24 LF in all"]), "and each size's feet under them")
page = Page("small-sub6")
got = {}
for r in page.rows:
    got.setdefault(r["head"].strip(), []).append(r.get("what", ""))
rough, finish = got.get("6 Wood and Plastics: Rough carpentry", []), got.get("6 Wood and Plastics: Finish carpentry", [])
check("y28", finish == ["Base and trim"] and "Wall framing, 2x6 at 16 in" in rough and "Base and trim" not in rough, "rough carpentry %s; finish %s" % (rough, finish))

for job in ("small", "sample", "assembled"):
    yard, _ = table(job + "-yard", "What to quote")
    # ---- y29. No row of 0 ----
    got = [r["What to quote"] for r in yard if num(r["Quantity"]) == 0]
    check("y29", yard and not got, "%s: %d rows, of 0: %s" % (job, len(yard), got))
    # ---- y30. The rows of a group add up to the estimate's lines, and the CSV, the workbook and the page have the same rows ----
    lines = {}
    est = list(csv.reader(open("%s/%s-est.csv" % (T, job), encoding="utf-8-sig")))
    head = next(i for i, r in enumerate(est) if r and r[0] == "Element")
    for r in est[head + 1:]:
        r = dict(zip(est[head], r))
        if r.get("Cost type") != "Material" or "switched off" in r["Note"] or num(r["Quantity"]) is None:
            continue
        made = re.search(r'made of "((?:[^"\\]|\\.)*)"', r["Note"])
        # A counted thing has one word on the yard's sheet, the EA (call 533); the estimate has the job's own.
        key = (made[1].replace('\\"', '"') if made else r["Line"], "EA" if r["Unit"] == "piece" else r["Unit"])
        lines[key] = lines.get(key, 0) + num(r["Quantity"])
    sums, many = {}, {}
    for r in yard:
        if num(r["Quantity"]) is not None:
            key = (r["What to quote"], r["Unit"])
            sums[key] = sums.get(key, 0) + worked(r)
            many[key] = many.get(key, 0) + 1
    lines = {k: x for k, x in lines.items() if round(x, 4)}
    # A row is written to two places, as a counter writes it (contract 469Y2): it is within half a hundredth of its lines, and no more.
    wrong = [(k, round(lines.get(k, 0), 4), round(sums.get(k, 0), 4)) for k in sorted(set(lines) | set(sums)) if abs(lines.get(k, 0) - sums.get(k, 0)) > 0.0005 + (0.005 + 0.0001) * many.get(k, 0)]
    check("y30", len(sums) > 8 and not wrong, "%s: %d groups, %d of them in more than one row, each adding up to the estimate's lines; that do not: %s" % (job, len(sums), sum(n > 1 for n in many.values()), wrong[:4]))
    sheet = [(r["What to quote"], num(r["Quantity"]), r["Unit"], r["Note"], r["How sure"]) for r in yard]
    lens = [(r["What to quote"], num(r["Quantity"]), r["Unit"], r["Note"], r["How sure"]) for r in book(job + "-yard", "What to quote")]
    near = lambda a, b: len(a) == len(b) and all(x[0] == y[0] and x[2:] == y[2:] and (x[1] == y[1] or None not in (x[1], y[1]) and abs(x[1] - y[1]) < 1e-4) for x, y in zip(a, b))
    check("y30", near(sheet, lens), "%s: the yard's workbook has the CSV's %d rows" % (job, len(sheet)))
    page = [r for r in Page(job + "-yard").rows if r["list"] == "quote"]
    off = [(p.get("what"), s[0], s[3]) for p, s in zip(page, sheet) if p.get("what") not in (s[0], "%s, %s" % (s[0], s[3].split("; ")[0]))]
    sized = sum(p.get("what") != s[0] for p, s in zip(page, sheet))
    check("y30", len(page) == len(sheet) and not off and sized > 4, "%s: the yard's page has them too, %d with the size in the name; that differ: %s" % (job, sized, off[:3]))
    for d in ("6", "15"):
        rows, _ = table("%s-sub%s" % (job, d), "Ref")
        wrong = 0
        its = {}
        for r in est[head + 1:]:
            r = dict(zip(est[head], r))
            if r.get("Division", "").startswith(d + " ") and "switched off" not in r["Note"] and num(r["Quantity"]) and r["Unit"] != "hr":
                its[r["Line"], r["Unit"]] = its.get((r["Line"], r["Unit"]), 0) + num(r["Quantity"])
        n_of = {}
        for r in rows:
            if (r["Scope"], r["Unit"]) in its:
                its[r["Scope"], r["Unit"]] -= num(r["Quantity"]) or 0
                n_of[r["Scope"], r["Unit"]] = n_of.get((r["Scope"], r["Unit"]), 0) + 1
        # Contract 501F: a sub's row too is to two places, or whole and rounded up once: within half a hundredth of its line, or
        # over it by less than one whole unit and never under.
        def holds(k, x):
            n = n_of.get(k, 0)
            if k[1] in ("EA", "piece", "sheet", "roll", "gal", "box", "bag", "bundle", "tube", "pail"):
                return -n < x <= 0.0005 and all(num(r["Quantity"]) == int(num(r["Quantity"])) for r in rows if (r["Scope"], r["Unit"]) == k)
            return abs(x) <= 0.0005 + (0.005 + 0.0001) * n
        wrong = {k: round(x, 4) for k, x in its.items() if not holds(k, x)}
        check("y30", rows and not wrong, "%s, division %s: %d rows, each scope the estimate's; that are not: %s" % (job, d, len(rows), wrong))
        lens = book("%s-sub%s" % (job, d), "Ref")
        page = Page("%s-sub%s" % (job, d))
        on = sorted((r.get("what", ""), r.get("where", ""), r["sure"]) for r in page.rows if r["list"] == "scope")
        cells = ("Ref", "Where", "Note", "Level", "Size")
        same = [[r.get(c) for c in cells] for r in rows] == [[r.get(c) for c in cells] for r in lens] and "Level" in (rows or [{}])[0]
        whose = lambda r: r["Where"] if r["Where"].endswith(r.get("Level") or "") else "%s, %s" % (r["Where"], r["Level"])
        # Contract 499P: nothing electrical is on the page of division 15. The samples' service entrance had one elbow
        # priced there until contract 488F2 put it under Electrical; demos/firm.sh (h3) puts it back and holds that it is off the page.
        off = [r["Where"] for r in rows if d == "15" and r["System"] == "Power"]
        check("y30", off == [], "%s, division %s: off the page, being electrical: %s" % (job, d, off))
        check("y30", same and on == sorted((r["Scope"], whose(r), r["How sure"]) for r in rows if r["Where"] not in off), "%s, division %s: the same %d rows in the workbook and on the page (%d)" % (job, d, len(rows), len(on)))
sys.exit(1 if fails else 0)
