"""What was printed, read back against demos/linesure.md. Run by demos/linesure.sh."""
import csv, glob, hashlib, html, os, re, sys
import openpyxl

T, fails = sys.argv[1], 0
def check(point, ok, said):
    global fails
    print(("PASS " if ok else "FAIL ") + point + ": " + said)
    fails += not ok
def read(n):
    p = f"{T}/{n}"
    return open(p, encoding="utf-8").read() if os.path.exists(p) else ""
def words(s): return re.sub(r"\s+", " ", html.unescape(re.sub(r"<(script|style)\b.*?</\1>|<[^>]+>", " ", s, flags=re.S)))
MARK = {"~": "Assumed", "?": "Unknown", "": "Known"}

def rows_of(n, first):
    """The rows under the headings, each by its heading, and the one-cell rows under them."""
    if n.endswith(".xlsx"):
        rows = [["" if c is None else str(c) for c in r] for r in openpyxl.load_workbook(f"{T}/{n}").worksheets[0].iter_rows(values_only=True)]
    else:
        rows = list(csv.reader(read(n).splitlines()))
    head = next((i for i, r in enumerate(rows) if r and r[0] == first), None)
    if head is None: return [], []
    body = []
    for r in rows[head + 1:]:
        if not any(r): break
        body.append(dict(zip(rows[head], r)))
    return body, [r[0] for r in rows[head + 1 + len(body):] if r and r[0] and not any(r[1:])]

def estimate(n):
    """Each line of the printed estimate: the thing's path, its words, the mark on what it comes to."""
    out, path = [], None
    for l in read(n).split("\nTHE RECAP")[0].splitlines():
        m = re.match(r"^\S.*\]  \(([a-z]+-\d{4})\)$", l)
        if m: path = m.group(1); continue
        if path is None or not re.match(r"^  \S", l) or l.startswith("  column totals") or l.startswith("  from "): continue
        if len(re.findall(r"(?:[~?]?\$[\d,.]+/|no price|Unknown)", l)) == 0: continue
        money = re.findall(r"([~?]?)\$[\d,]+\.\d\d(?=\s|\)|$)", l)
        out.append((path, l.strip(), MARK[money[-1]] if money else "Unknown"))
    return out
def thing_marks(n):
    """Each drawn thing of the architect's page and how sure it is, by the thing's path. Since contract 482P a party's page
    names a thing by a key ("n17") in place of the program's tag; the key's number is the path's, as demos/page/check.py reads it."""
    job = read(n.replace("-arch.html", ".json"))
    numbered = {int(p.rsplit("-", 1)[1]): p for p in set(re.findall(r'"([a-z]+(?:-[a-z]+)*-\d{4,})"', job))}
    def path(at):
        m = re.fullmatch(r"n(\d+)", at or "")
        return numbered.get(int(m.group(1)), at) if m else at
    return {path(at): sure or "Known" for sure, at in re.findall(r'data-row="drawn"(?: data-sure="(\w+)")?(?: data-at="([^"]*)")?', read(n))}

check("run", not read("refused").strip(), "every verb was taken" if not read("refused").strip() else read("refused")[:300])

# 1
LINES = ["Access panel", "Heat pump, set", "Window unit"]
def marks_of(name):
    e = [(w, m) for _, w, m in estimate(f"{name}.txt")]
    yield "estimate", [next((m for w, m in e if w.startswith(l)), None) for l in LINES]
    for said, file, first, col in (("estimate CSV", f"{name}.csv", "Element", "Line"), ("workbook", f"{name}.xlsx", "Element", "Line"), ("PM's sheet", f"{name}-pm.csv", "Element", "Line"), ("yard's list", f"{name}-yard.csv", "What to quote", "What to quote")):
        b, _ = rows_of(file, first)
        yield said, [next((r["How sure"] for r in b if r[col] == l), None) for l in LINES]
    b = [r for d in (9, 15, 8) for r in rows_of(f"{name}-sub{d}.csv", "Ref")[0]]
    yield "bid requests", [next((r["How sure"] for r in b if r["Scope"] == l), None) for l in LINES]
for said, got in marks_of("three"):
    check("1a", got == ["Known", "Assumed", "Assumed"], f"the {said}: {dict(zip(LINES, got))}")
def cost(name): return (re.search(r"Job cost +(\S+)", read(f"{name}.txt")) or ["", "none"])[1]
check("1b", cost("three") == "~$4,902.00", f"the job cost {cost('three')} (by hand 90 + 4,200 + 612, Assumed)")
# Call 565: a total says its Assumed and its Unknown dollars apart. Together they are what it said rested on something assumed.
said_of = lambda n, what: sum(round(float(x.replace(",", "")) * 100) for x in re.findall(rf"^\s+\$([\d,.]+)   of it {what}$", read(n), re.M)) / 100
rests = lambda n: round(said_of(n, "Assumed") + said_of(n, "Unknown"), 2)


def as_it_was(text):
    """The printed estimate with call 565's two lines put back as the one they were: "of it Unknown" added into the "of it Assumed" over it."""
    out = []
    for l in text.splitlines():
        m = re.match(r"^\s+\$([\d,.]+)   of it Unknown$", l)
        if not m:
            out.append(l)
            continue
        cents = round(float(m.group(1).replace(",", "")) * 100)
        over = re.match(r"^\s+\$([\d,.]+)   of it Assumed$", out[-1]) if out else None
        if over:
            cents += round(float(over.group(1).replace(",", "")) * 100)
            out.pop()
        out.append("  " + " " * 20 + f"{'$' + format(cents / 100, ',.2f'):>14}" + "   of it Assumed")
    return "\n".join(out)
check("1e", rests("three.txt") == 4812.00 and rests("known.txt") == 0, f"the recap says ${rests('three.txt'):,.2f} rests on something assumed (by hand 4,200 + 612), and all measured ${rests('known.txt'):,.2f}")
arch = thing_marks("three-arch.html")
check("1c", [v for k, v in arch.items() if k.startswith("window")] == ["Assumed"], f"the architect's page: {arch}")
for said, got in marks_of("known"):
    check("1d", got == ["Known"] * 3, f"all measured, the {said}: {dict(zip(LINES, got))}")
check("1d", cost("known") == "$4,902.00", f"all measured, the job cost {cost('known')}")

# 2
# Joined with the starter's later waste (call 464 and after): h2's job cost went $358,570.88 > $354,031.94 before contract 482E
# was applied, so its two figures are retaken from the program without 482E: ab795b3cd8f6ec7a and 345513.13 on 482E's own base.
# Joined over 464F and 452B2: they were 96f21a0f2fec9b9f and 0d292a8c5fbb4ec6, $340,974.19; the program without 482E gives these.
# Contract 490E (call 490 point 7): h2 prints "49 sheets" for "49 sheet" and "Rounding up" over Bought whole, and nothing else moved
# (the two printed estimates compared line by line): it was 117df238df8f1265.
# Contract 465W3 (the replies in the trade's words): 82f1897630c70cc4 and 0f82a7c4ba42f2d9 before it. Of the 719 and the 3,182 lines, every
# figure is as it was and in its order; what moved is words, a unit's plural and noughts after the point.
# Contract 488F2a (call 511, ruling 1): the framing and batts of the 8 outside walls over the ground are of their outside faces:
# c3807bbe8d578506 and 04636f63ff17db43 before it. Of h's lines 16 moved, +220.40; of h2's, those of the same walls, +103.39, all
# Assumed: 349,541.77 + 103.39 = 349,645.16 (demos/samplejob.md, round 11).
# Contract 488F2 (demos/samplejob.md): 3f53c21c13d720e1 and 90933049a6485c6e before it. h rests on 112.50 less, the attic's ducts, all Assumed:
# 20,146.70 - 112.50 = 20,034.20. h2: the job cost moves +249.97 and its Known lines -0.04 (headers -0.10, base +0.08, casing -0.02):
# 349,645.16 + 250.01 = 349,895.17.
# Contract 538C: h2 was c13a87f34f24c5f5. In the side by side alone: the column of ours is headed "ours", each yard's total is what it would
# bill on the whole quantities its sheet asks (+40.81, +41.97, +43.12), with its row and one line that say so. Every figure of the job as it was.
# Contract 543K: e57798e7d1507cad and c10c79ac433ae3b8 before it. The headings of 44 things whose name both floors have say their level, and
# h2 has one line more, on its second floor's joists: "over 20 ft: ask the yard; longest 28'-6"".
# Call 558 (the sample says Drywall): 8c8ad8342091a929 and 99aeb72a04ec2c17 before it. Every file this demonstration writes was compared, the
# program before against this one: with the old names put back each is the same but for the spaces of a printed line and the order of rows
# kept by name. No figure moved.
WAS = {"h": "6882f90c435e8ffe", "h2": "8a2fbb76b91f0d2c"}
RESTS = {"h": 20034.20, "h2": 349895.17}
for h in ("h", "h2"):
    things = {k: v for k, v in thing_marks(f"{h}-arch.html").items() if v != "Known"}
    lines = estimate(f"{h}.txt")
    on = [l[0] for l in lines]
    bare = [l[1][:40] for l in lines if l[0] in things and l[2] == "Known"]
    n = sum(p in things for p in on)
    check("2a", n > 50 and not bare, f"{h}: the estimate, {len(lines)} lines, {n} on {len(things)} things not Known; {len(bare)} of those unmarked {bare[:2]}")
    pm = rows_of(f"{h}-pm.csv", "Element")[0]
    for said, file in (("CSV", f"{h}.csv"), ("workbook", f"{h}.xlsx"), ("PM's sheet", f"{h}-pm.csv")):
        b = rows_of(file, "Element")[0]
        same = len(b) >= len(on) and all(l[1].startswith(r["Line"][:30]) for l, r in zip(lines, b))
        bare = [r["Line"] for p, r in zip(on, b) if p in things and r["How sure"] == "Known"]
        check("2a", same and not bare, f"{h}: the {said}, {len(b)} rows, line for line the estimate's: {same}; {len(bare)} unmarked on such a thing {bare[:2]}")
    bare, n = [], 0
    for d in range(1, 17):
        for r in rows_of(f"{h}-sub{d}.csv", "Ref")[0]:
            n += 1
            # Contract 501F: the Ref is "No. 11: Paint, two coats", the thing's number and not its path, so the number is what is matched.
            if int(re.match(r"No\. (\d+)", r["Ref"])[1]) in {int(p.rsplit("-", 1)[1]) for p in things if "-" in p} and r["How sure"] == "Known": bare.append(r["Ref"])
    check("2a", n > 100 and not bare, f"{h}: the bid requests, {n} rows; {len(bare)} unmarked {bare[:2]}")
    yard = {(r["What to quote"], r["Unit"]): r["How sure"] for r in rows_of(f"{h}-yard.csv", "What to quote")[0]}
    bare, met = set(), set()
    for p, r in zip(on, pm):
        if r["Cost type"] != "Material" or not r["Quantity"] or float(r["Quantity"]) == 0: continue
        m = re.search(r'made of "((?:[^"\\]|\\.)*)"', r["Note"])
        # A counted thing has one word on the yard's sheet, the EA (call 533).
        key = (m.group(1).replace('\\"', '"') if m else r["Line"], "EA" if r["Unit"] == "piece" else r["Unit"])
        met.add(key in yard)
        if p in things and yard.get(key) == "Known": bare.add(key)
    check("2a", met == {True} and not bare, f"{h}: the yard's list, {len(yard)} rows; {len(bare)} unmarked over a line on such a thing {sorted(bare)[:2]}")
    # What a total says rests on something assumed is a statement of the marks (ruled): it moves with them, so it is held to them.
    marked = sum(round(float(r["Amount"]) * 100) for r in rows_of(f"{h}.csv", "Element")[0] if r["How sure"] != "Known" and r["Amount"]) / 100
    check("2c", rests(f"{h}.txt") == marked == RESTS[h], f"{h}: ${rests(f'{h}.txt'):,.2f} rests on something assumed or unknown; its marked lines come to ${marked:,.2f}")
    # Call 565: and each by its own mark.
    of_mark = lambda sure: sum(round(float(r["Amount"]) * 100) for r in rows_of(f"{h}.csv", "Element")[0] if r["How sure"] == sure and r["Amount"]) / 100
    check("2c", (said_of(f"{h}.txt", "Assumed"), said_of(f"{h}.txt", "Unknown")) == (of_mark("Assumed"), of_mark("Unknown")) and of_mark("Unknown") == 165.30, f"{h}: ${said_of(f'{h}.txt', 'Assumed'):,.2f} of it Assumed and ${said_of(f'{h}.txt', 'Unknown'):,.2f} of it Unknown; the lines so marked come to ${of_mark('Assumed'):,.2f} and ${of_mark('Unknown'):,.2f}")
    kept = "\n".join(l for l in as_it_was(read(f"{h}.txt")).splitlines() if not (h == "h" and "of it Assumed" in l) and not re.match(r"^\s+\d+ lines? with a quantity of 0$", l))
    noughts = len(re.findall(r"the line's quantity is 0", read(f"{h}.txt")))
    check("2d", re.findall(r"^\s+(\d+) lines? with a quantity of 0$", read(f"{h}.txt"), re.M) == ([str(noughts)] if noughts else []) and noughts == {"h": 0, "h2": 4}[h], f"{h}: {noughts} lines of 0, and the recap counts them")
    # Contract 538F: the estimate gained this one line; with it out, every other word is as it was, and 2b's sums stand.
    gained = "  Receptacles: 2 drawn and priced; the rooms' rule counts 50"
    check("2e", kept.split("\n").count(gained) == 1, f"{h}: the rooms' rule beside the receptacles drawn, once")
    kept = "\n".join(l for l in kept.split("\n") if l != gained)
    plain = " ".join(re.sub(r"[~?]", " ", kept).split())
    now = hashlib.sha256(plain.encode()).hexdigest()[:16]
    check("2b", now == WAS[h], f"{h}: the printed estimate less its marks {now} (it was {WAS[h]})")

# 3
def request(n): return rows_of(n, "Ref")
b, under = request("head-sub9.csv")
count = lambda n: (re.search(r'<p class="count">([^<]*)</p>', read(n)) or ["", ""])[1]
check("3a", [r["How sure"] for r in b] == ["Known"] * 2 and not any("still to verify" in u for u in under) and count("head-9.html") == "All Known", f"nothing to verify: {[r['How sure'] for r in b]}; the page's head {count('head-9.html')!r}")
b, under = request("hole-sub9.csv")
said = "2 rows are on things still to verify on site"
check("3b", len(b) == 2 and all(r["How sure"] == "Known" for r in b), f"a pipe through the wall: {[r['How sure'] for r in b]}")
check("3c", len(b) == 2 and all(r["Note"] == "verify on site" for r in b) and "a hole to cut" not in read("hole-sub9.csv"), f"the row says to verify, and not our own list of what: {b[0]['Note'] if b else None!r}")
check("3d", said in under and "All Known" not in words(read("hole-9.html")) and count("hole-9.html") == "2 Known, 2 to verify on site", f"{said in under}; the page's head {count('hole-9.html')!r}")
check("3e", [m for _, _, m in estimate("hole.txt")] == ["Known"] * 2, "the estimate leaves the wall's own lines unmarked: %s" % [m for _, _, m in estimate("hole.txt")])
check("3f", "$" not in read("hole-sub9.csv") and "$" not in words(read("hole-9.html")), "no dollar of ours on either")

# 4
b, under = rows_of("nothing-yard.csv", "What to quote")
# Joined with call 464 part D, whose words stand: the rows of 0 are named under the list, not counted.
named = lambda under, rows: [u for u in under if u.startswith("Not in this list: none on the job: ")] == ["Not in this list: none on the job: " + rows]
check("4a", [r["What to quote"] for r in b] == ["Primer"] and named(under, "Corner bead; Touch up"), f"the yard's list: {[r['What to quote'] for r in b]}; under it {under}")
b, under = request("nothing-sub9.csv")
# Contract 501F point 6: a line at 0 is said to him as a sentence. The yard's list, above, keeps its own words.
NONE = "There is none of these on the job, so they have no row to price: "
check("4b", [r["Scope"] for r in b] == ["Primer"] and [u for u in under if NONE in u] == [NONE + "Corner bead on wall 1; Touch up on wall 1."] and words(read("nothing-9.html")).count(NONE + "Corner bead on wall 1; Touch up on wall 1.") == 1, f"the bid request: {[r['Scope'] for r in b]}; under it {under}")
check("4c", len(estimate("nothing.txt")) == 3 and read("nothing.txt").count("the line's quantity is 0") == 2, f"the estimate keeps {len(estimate('nothing.txt'))} lines")
check("4d", "not read" not in read("bids.txt") + read("back.txt") and "differs" not in read("bids.txt") and "$500.00" in read("bids.txt"), "sent back filled in: " + " ".join(read("bids.txt").split())[:200])

# 5
for n in ("vif.txt", "vif.csv", "vif-pm.csv"):
    t = " ".join(read(n).replace("~", "").split())
    want = "where it is, which way it faces"
    check("5", want in t and "its turned" not in t and ", turned" not in t, f"{n}: {(re.search(r'[Cc]heck[^.]{0,90}', t) or ['nothing'])[0]!r}")

# 6
t = read("unpriced.txt"); b, under = rows_of("unpriced-yard.csv", "What to quote")
check("6a", cost("unpriced") == "~$4.00" and len(re.findall(r"^\s+2 lines with a quantity of 0$", t, re.M)) == 1, f"the job cost {cost('unpriced')}; lines of 0: {re.findall(r'[0-9]+ lines? with a quantity of 0', t)}")
left = re.findall(r"leaves out (\d+) line", t)
check("6b", left and set(left) == {"1"}, f"left out for no price: {left} (by hand 1)")
check("6c", [r["What to quote"] for r in b] == ["Primer", "Paint"], f"the yard is asked for {[r['What to quote'] for r in b]}")

# 7
said = {b: " ".join(read(f"bid-{b}.txt").split()) for b in ("was", "his", "in-ours", "known", "now")}
like = lambda b: "+$305.00" in said[b] and "not like for like" not in said[b] and "differs" not in said[b] and "not read" not in said[b]
check("7a", like("was") and "less sure" not in said["was"], said["was"])
check("7b", all("not like for like" in said[b] and w in said[b] for b, w in (("his", "Note: their sheet by others"), ("in-ours", "Cutting by others."))), f"{said['his']} | {said['in-ours']}")
check("7c", like("known") and said["known"].count("1 row is marked less sure now than on their sheet") == 1, said["known"])
check("7d", like("now") and "less sure" not in said["now"], said["now"])
sys.exit(1 if fails else 0)
