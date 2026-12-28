# What the homeowner is buying, on the page and on the printed proposal, against the figures worked by hand in demos/page.md
# (contract 499O): the small house, then the made-up whole house. Usage: python3 -I demos/page/bought.py <folder>
import html, re, sys

T = sys.argv[1]
FAILS = 0


def check(point, ok, said):
    global FAILS
    FAILS += not ok
    print("%s %s: %s" % ("PASS" if ok else "FAIL", point, said))


def plain(markup):
    return re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", markup))).strip()


def bought(page):
    """The rows of the page under "What you are buying": what, what it is, and its mark."""
    return [(plain(w), plain(s), "Assumed" if "class=\"assumed\"" in rest else "") for w, s, rest in re.findall(r'data-row="buying"[^>]*><span class="what"[^>]*>(.*?)</span><span class="size"[^>]*>(.*?)</span>(.*?)</div>', page)]


def printed(text):
    m = re.search(r"\nWhat you are buying\n(.*?)\n\n", text, re.S)
    return re.sub(r"\s+", " ", m.group(1)).strip() if m else ""


def of(name):
    return open("%s/%s" % (T, name), encoding="utf-8").read()


SMALL = [
    ("Outside walls", "lap siding, white; brick veneer, red; part not chosen yet"),
    ("3 windows", "2 casement, white; 1 not chosen yet"),
    ("1 exterior door", "panel, mahogany"),
    ("1 interior door", "flush"),
    ("Oak flooring, 3/4 in", "Kitchen 109 SF"),
    ("Floor not chosen yet", "Pantry 71 SF"),
]
page, text = of("buys-owner.html"), of("buys-proposal.txt")
rows = bought(page)
check("o1", [r[:2] for r in rows] == SMALL, "the page: %s" % rows)
check("o1", printed(text) == " ".join("%s %s" % r for r in SMALL), "the proposal: %s" % printed(text))
at = [text.find(x) for x in ("\nPrice ", "\nWhat you are buying", "\nThe work, by part")]
check("o1", -1 not in at and at == sorted(at), "it stands under the price and before the work, by part")

rows = bought(of("own-h-owner.html"))
# Each row with its mark, and the line that says what the mark is, as both have them.
whole = " ".join(" ".join(x for x in r if x) for r in rows) + (" Assumed: not yet measured" if any(r[2] for r in rows) else "")
check("o2", ("Assumed: not yet measured" in plain(of("own-h-owner.html"))) == any(r[2] for r in rows), "the page says what its mark is where it has one")
for want in ("Roofing standing seam", "Outside walls lap siding, cedar; stone veneer wainscot", "17 windows double-hung, divided lites, bronze", "1 exterior door panel, mahogany", "Hardwood flooring living room 615 SF, kitchen 157 SF", "Tile flooring bath (first floor) 54 SF, bath (second floor) 54 SF"):
    check("o2", want in whole, want if want in whole else "it does not say %r: %s" % (want, whole))
check("o2", bool(whole) and printed(of("own-h-proposal.txt")) == whole, "the page and the proposal say the same")

for name, said in (("page", plain(page)), ("proposal", text)):
    check("o3", not re.search(r"Price from|Prepared by|good until|Builder:", said), "the %s leaves no empty place for a name or a date" % name)

pm = of("buys-pm.html")
titles = [plain(t) for t in re.findall(r"<summary><b>(.*?)</b>", pm[pm.index("<h2>Every line</h2>"):])]
check("o4", titles == ["4 Masonry", "7 Thermal and Moisture Protection", "8 Doors and Windows", "9 Finishes"], "Every line stands under %s" % titles)
kinds, divisions = (re.search("Nothing in these %s: ([^<]*)" % x, pm) for x in ("cost types", "divisions"))
check("o4", bool(kinds and divisions) and "Metals" not in kinds.group(1) and "Fabrication" in kinds.group(1) and "5 Metals" in divisions.group(1), "kinds of cost with nothing in them: %s; divisions: %s" % (kinds and kinds.group(1), divisions and divisions.group(1)[:60]))
sys.exit(1 if FAILS else 0)
