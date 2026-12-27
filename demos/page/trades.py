"""Contract 499P (demos/page.md, "The plumber's and the architect's page"): the points read off the pages and the requests as written."""
import csv, html, os, re, sys

T = sys.argv[1]
FAILS = 0


def check(point, ok, said):
    global FAILS
    FAILS += not ok
    print("%s %s: %s" % ("PASS" if ok else "FAIL", point, said))


class Page:
    """The rows of a page in order, each with the head and the fold it stands under, and what is said beside them."""

    def __init__(self, name):
        path = "%s/%s" % (T, name)
        text = open(path, encoding="utf-8").read() if os.path.exists(path) else ""
        at = text.find('<section class="')
        self.html = text[at if at >= 0 else 0:]
        self.rows, self.heads, self.said = [], [], []
        head = fold = ""
        for h3, title, said, attrs, inner in re.findall(r'<h3>(.*?)</h3>|<summary><b>(.*?)</b>|<p class="said">(.*?)</p>|<div class="row([^>]*)>(.*?)</div>', self.html, re.S):
            if h3:
                head = html.unescape(h3)
                self.heads.append(head)
            elif title:
                fold = html.unescape(title)
            elif said:
                self.said.append(html.unescape(said))
            elif attrs:
                row = {k: html.unescape(v) for k, v in re.findall(r'data-cell="(\w+)">(.*?)</span>', inner, re.S)}
                row.update(head=head, fold=fold)
                self.rows.append(row)
        self.words = " ".join(" ".join(r.values()) for r in self.rows) + " " + " ".join(self.said)

    def of(self, name):
        return next((r for r in self.rows if name in (r.get("what"), r.get("where", "").split(",")[0])), {})


def request(name):
    path = "%s/%s" % (T, name)
    rows = list(csv.reader(open(path, encoding="utf-8-sig"))) if os.path.exists(path) else []
    at = next((i for i, r in enumerate(rows) if r and r[0] == "Ref"), None)
    return [] if at is None else [dict(zip(rows[at], r)) for r in rows[at + 1:] if len(r) == len(rows[at])]
def elsewhere(name, first):
    """What the request names as priced on another system's (contract 501F): the lines under that head, one cell each."""
    rows = [r + [""] for r in csv.reader(open("%s/%s" % (T, name), encoding="utf-8-sig"))]
    at = next((i for i, r in enumerate(rows) if r[0] == "Priced on the request for %s, not here:" % first), None)
    out = []
    for r in rows[at + 1:] if at is not None else []:
        if not r[0]: break
        out.append(r[0])
    return out


# t1
plumbing, both, sample = Page("c-plumbing.html"), Page("c-15.html"), Page("h-15.html")
check("t1", len(plumbing.rows) == 5 and not re.search(r"duct|conduit", plumbing.words, re.I), "the cabin's Plumbing: %d rows, 5 by hand" % len(plumbing.rows))
check("t1", both.heads == ["15 Mechanical: Plumbing", "15 Mechanical: HVAC"], "the cabin's division 15, plumbing's $370.20 before HVAC's $10: %s" % both.heads)
check("t1", len(both.rows) == 6 and any("1 electrical line" in s for s in both.said), "the cabin's conduit is on neither part and is said: %d rows, %s" % (len(both.rows), [s for s in both.said if "electrical" in s]))
check("t1", sample.heads == ["15 Mechanical: HVAC", "15 Mechanical: Plumbing"], "the sample's division 15, HVAC having more: %s" % sample.heads)
check("t1", len(sample.rows) == 147 and "service entrance" not in sample.words, "the sample's service entrance elbow is off it: %d rows, 148 less 1" % len(sample.rows))
h = Page("h-plumbing.html")
check("t1", bool(h.rows) and not re.search(r"duct|conduit|air handler|heat pump|register", h.words, re.I) and "water heater" in h.words, "the sample's Plumbing: %d rows, no duct, conduit or air handler" % len(h.rows))
air = Page("h-hvac.html")
check("t1", bool(h.rows) and len(h.rows) + len(air.rows) == 147, "Plumbing and HVAC together are division 15's: %d and %d" % (len(h.rows), len(air.rows)))

# t2
rows = request("c-15.csv")
on = {r["Where"]: r["System"] for r in rows}
check("t2", on.get("Kitchen sink") == "Cold water, Sanitary" and on.get("Laundry sink") == "Unknown", "the cabin's sinks: %r and %r" % (on.get("Kitchen sink"), on.get("Laundry sink")))
san = [r["Where"] for r in request("c-sanitary.csv")]
also = elsewhere("c-sanitary.csv", "Cold water")
check("t2", san == ["pipe 3"] and len(also) == 1 and also[0].startswith("Kitchen sink"), "the cabin's request for Sanitary: %s; priced on Cold water's: %s" % (san, also))
page = [r.get("where", "").split(",")[0] for r in Page("c-sanitary.html").rows]
check("t2", sorted(page) == ["Kitchen sink", "pipe 3"], "the cabin's page for Sanitary: %s" % page)
on = {r["Where"]: r["System"] for r in request("h-15.csv")}
check("t2", on.get("tub 1") == "Cold water, Hot water, Sanitary" and on.get("water heater") == "Cold water, Hot water", "the sample's tub 1 and water heater: %r and %r" % (on.get("tub 1"), on.get("water heater")))
hot = [r["Where"] for r in request("h-hot.csv")]
also = elsewhere("h-hot.csv", "Cold water")
check("t2", all(any(x in a for a in also) and x not in hot for x in ("tub 1", "lavatory 1", "kitchen sink", "water heater")) and not any("water closet 1" in a for a in also + hot), "the sample's request for Hot water names its %d fixtures, priced on Cold water's, and no water closet: %d rows" % (len(also), len(hot)))

# t3
size = {r["Where"]: r["Size"] for r in rows}
want = {"pipe 1": '1/2" pipe, copper, type L', "pipe 3": '3" pipe, material not said', "duct 1": '6" round duct, material not said'}
check("t3", all(size.get(k) == v for k, v in want.items()), "the cabin's runs: %s" % {k: size.get(k) for k in want})
size = {r["Where"]: r["Size"] for r in request("c-16.csv")}
want = {"cable 1": "12/2 NM-B cable", "cable 2": "cable, gauge, conductors and kind not said"}
check("t3", all(size.get(k) == v for k, v in want.items()), "the cabin's cables: %s" % {k: size.get(k) for k in want})
size = {r["Where"]: r["Size"] for r in request("h-15.csv")}
check("t3", size.get("cold to tub 1, elbow 1") == '1/2" elbow' and size.get("riser to the attic, elbow 1") == '12" x 8" elbow', "the sample's elbows: %r and %r" % (size.get("cold to tub 1, elbow 1"), size.get("riser to the attic, elbow 1")))
short = plumbing.of("pipe 2").get("figure")
check("t3", short == "1.02 LF", "the cabin's short piece: %r" % short)
long = [r["figure"] for p in (plumbing, both, sample) for r in p.rows if re.search(r"\.\d{3,} LF", r.get("figure", ""))]
check("t3", bool(sample.rows) and not long and "in round" not in sample.words + both.words, "no length of more than two places, nothing \"in round\": %s" % long[:3])
receptacle = [r["Size"] for r in request("h-16.csv") if r["Where"] == "receptacle, kitchen"]
check("t3", receptacle == ["Duplex receptacle, amperage and GFCI not said"], "the sample's receptacle: %s" % receptacle)

# t4
arch, h = Page("c-arch.html"), Page("h-arch.html")
sizes = lambda p: {r.get("what"): r.get("size", "") for r in p.rows if r.get("size")}
by = sizes(arch)
want = {
    "window 1": "W1, Casement, width 3'-0\", height 4'-0\", sill 3'-0\", head 7'-0\"",
    "window 3": "W2, Picture, width 6'-0\", height 4'-0\", sill 3'-0\", head 7'-0\"",
    "window 2": "W3, Casement, width 3'-0\", height 4'-0\", sill 3'-0\", head 7'-0\"",
    "door 1": "D1, Entry, width 3'-0\", height 6'-8\", sill 0'-0\", head 6'-8\", hand not said",
    "wall 1": "Outside, 6 in, outside length 30'-0\", height 8'-0\"",
    "pipe 2": "1/2\" pipe, copper, type L, length 1'-0 1/4\"",
}
for name, size in want.items():
    check("t4", by.get(name) == size, "%s: %s" % (name, by.get(name)))
check("t4", arch.heads[:1] == ["Main, elevation 1'-6\""], "the cabin's level: %s" % arch.heads[:1])
check("t4", any("1/4 in" in s and "SF" in s for s in arch.said), "the rule is said: %s" % [s for s in arch.said if "1/4" in s])
first = [r for r in h.rows if r["head"].startswith("First floor")]
marks = [r["size"].split(",")[0] for r in h.rows if r["fold"] == "Windows"]
check("t4", len(marks) > 4 and sorted(marks) == sorted("W%d" % (i + 1) for i in range(len(marks))), "the sample's windows each have a mark of their own: %s" % marks[:6])
twins = [r["size"] for r in first if r.get("what") == "west window"]
check("t4", len(twins) == 2 and twins[0] != twins[1] and "width 5'-0\"" in twins[0] and "width 4'-0\", height 3'-6\"" in twins[1], "the two west windows of the first floor: %s" % twins)
by = sizes(h)
check("t4", by.get("hot to the kitchen sink, piece 1 of 3", "").startswith("pipe, size unknown, length "), "a pipe of no type: %r" % by.get("hot to the kitchen sink, piece 1 of 3"))
check("t4", "area 614.7 SF" in by.get("living room", ""), "the living room, 614.7188 SF: %r" % by.get("living room"))
drawn = " ".join(by.values())
check("t4", bool(h.rows) and not re.search(r"\d ft|\d LF|\.\d\d+ SF|in round|, assumed", drawn), "nothing left in decimal feet: %s" % re.findall(r"\S+ \S*\d ft|\S+ LF|in round", drawn)[:4])

sys.exit(1 if FAILS else 0)
