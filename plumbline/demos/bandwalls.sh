#!/usr/bin/env bash
# Walls drawn as solid bands are found as the walls they are (DECISIONS.md call 358). Run from plumbline/:  demos/bandwalls.sh
#
# Written before the mend, from demos/bandwalls.md, where every figure is worked by hand. The sheet is made up by
# demos/bandwalls.py (every size invented): a building 30 ft by 14 ft outside whose new walls are solid grey bands, cut at
# every door and window, mitred at one corner and run through at the others, with a bay; a shelf and a counter's back as
# pairs of thin lines, the standing house hatched, a wall to come down dashed, dimension lines and room names. An empty
# job, the sheet brought in, the scale set from the north wall's outside line (23 ft from the door to the north-east
# corner), and its walls asked for. Each line b1 to b8 says PASS or FAIL with what it read; b5 compares the standing
# house with what the program said before the mend (demos/bandwalls-before.txt). BANDWALLS_KEEP=<file> keeps the
# finder's reply there (that is how the before file was made, on the programs frozen before the mend). b8 writes
# demos/captured/bandwalls/found.png. Python 3, standard library only.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet -p plumbline || exit 1; fi
P="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source "made-up sheet")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
OUT=demos/captured/bandwalls; mkdir -p "$OUT"

python3 demos/bandwalls.py "$T/sheet.pdf" || { echo "FAIL: the sheet was not drawn"; exit 1; }
J="$T/job.json"
"$P" new "$J" "A made-up building (not a real job)" >/dev/null || { echo "FAIL: no job"; exit 1; }
L=$(made "$("$P" level "$J" "First floor" --elevation "0 ft" --height "9 ft" "${A[@]}")")
D=$(made "$("$P" drawing "$J" "$L" "Made-up plan" --file "$T/sheet.pdf" "${A[@]}")")
# The north wall's outside line from the door's east side to the north-east corner, 7 to 30 ft along it: 306,402 to 720,402.
"$P" calibrate "$J" "$D" --from "306,402" --to "720,402" --distance "23 ft" "${A[@]}" >/dev/null || { echo "FAIL: the scale was not set"; exit 1; }
"$P" find-walls "$J" "$D" > "$T/found.txt" 2>&1 || { echo "FAIL: find-walls"; cat "$T/found.txt"; exit 1; }
echo "=== what the finder said"; cat "$T/found.txt"
if [ -n "${BANDWALLS_KEEP:-}" ]; then
    { echo "# What the program said of demos/bandwalls.py's made-up sheet before call 358's mend (the programs frozen before it): every figure invented. demos/bandwalls.sh b5 compares against it."; cat "$T/found.txt"; } > "$BANDWALLS_KEEP"
    echo "(the reply is kept in $BANDWALLS_KEEP)"
fi
BEFORE=demos/bandwalls-before.txt; [ -f "$BEFORE" ] || BEFORE="${BANDWALLS_KEEP:-$BEFORE}"
# b7: a sheet with no bands is found as before (the same program).
B7=""
for d in wallruns findwalls planwalls; do
    if PLUMBLINE_BIN="$(dirname "$P")" demos/$d.sh > "$T/$d.txt" 2>&1; then B7="$B7 $d:PASS"; else B7="$B7 $d:FAIL"; fi
done
echo "=== the checks"

python3 - "$T/sheet.pdf" "$T/found.txt" "$BEFORE" "$OUT/found.png" "$B7" <<'PY'
import math, re, sys, zlib, struct
pdf, found_f, before_f, png_f, b7 = sys.argv[1:6]
K = 1 / 18.0                          # feet a point: 1/4" = 1'-0"
X0, Y0 = 180 * K, 150 * K             # the building's south-west outside corner, in feet on the plan (the page's corner is 0, 0)
INCH = 1 / 12
data = open(pdf, "rb").read().decode("latin-1")
# The bands, as drawn: each filled shape's corners, in feet east and north of the building's corner.
BANDS = []
for body in re.findall(r"0\.5 g 0 G 0\.5 w\n(.*?)\nh B", data, re.S):
    pts = [(float(a) * K - X0, float(b) * K - Y0) for a, b in re.findall(r"([\d.]+) ([\d.]+) [ml]", body)]
    BANDS.append(pts)
THIN = [((float(a) * K - X0, float(b) * K - Y0), (float(c) * K - X0, float(d) * K - Y0)) for a, b, c, d in re.findall(r"\[\] 0 d ([\d.]+) ([\d.]+) m ([\d.]+) ([\d.]+) l S", data)]

def inches(t):
    m = re.fullmatch(r"(-?)(\d+)' (\d+)(?: (\d+)/(\d+))?\"", t.strip())
    n = int(m[2]) * 12 + int(m[3]) + (int(m[4]) / int(m[5]) if m[4] else 0)
    return -n if m[1] else n
LEN = r"(-?\d+' \d+(?: \d+/\d+)?\")"
def ft(t): return inches(t) / 12.0
def said(t): return ("-" if t < 0 else "") + "%d' %d\"" % divmod(round(abs(t) * 12), 12)

def read(text):
    walls, notes = [], []
    for line in text.splitlines():
        w = re.match(r"\s+wall (\d+): from " + LEN + " east, " + LEN + " north to " + LEN + " east, " + LEN + " north, " + LEN + " long, " + LEN + " thick", line)
        if w:
            g = w.groups()
            walls.append({"n": int(g[0]), "a": (ft(g[1]) - X0, ft(g[2]) - Y0), "b": (ft(g[3]) - X0, ft(g[4]) - Y0), "long": ft(g[5]), "thick": ft(g[6]), "ops": [], "doubt": None, "band": None})
            continue
        o = re.match(r"\s+(door or open doorway|window): " + LEN + " to " + LEN + r" from its \w+ end, " + LEN + " wide", line)
        if o and walls:
            walls[-1]["ops"].append((o[1], ft(o[2]), ft(o[3])))
        dz = re.match(r"\s+in doubt, at [^:]*: (.*)", line)
        if dz and walls:
            walls[-1]["doubt"] = dz[1]
        if walls and re.match(r"\s{6}from a filled band", line):
            walls[-1]["band"] = line.strip()
        g = re.search(r"the bands of a wall stop for " + LEN + " at " + LEN + " east, " + LEN + " north, with a wall turning off at each side", line)
        if g:
            notes.append((ft(g[1]), (ft(g[2]) - X0, ft(g[3]) - Y0)))
    return walls, notes

def sub(p, q): return (p[0] - q[0], p[1] - q[1])
def dot(p, q): return p[0] * q[0] + p[1] * q[1]
def norm(p): return math.hypot(*p)
def unit(p): n = norm(p); return (p[0] / n, p[1] / n) if n else (1.0, 0.0)

def in_poly(pt, poly):
    x, y = pt; inside = False
    for i in range(len(poly)):
        (x1, y1), (x2, y2) = poly[i], poly[(i + 1) % len(poly)]
        if (y1 > y) != (y2 > y) and x < x1 + (y - y1) * (x2 - x1) / (y2 - y1):
            inside = not inside
    return inside
def on_band(pt): return any(in_poly(pt, b) for b in BANDS)
def in_body(pt, w):
    """In the wall's body: within half its thickness of its centre line, between its ends, and not in one of its openings."""
    u = unit(sub(w["b"], w["a"])); n = (-u[1], u[0]); L = norm(sub(w["b"], w["a"]))
    t, o = dot(u, sub(pt, w["a"])), dot(n, sub(pt, w["a"]))
    if not (0 <= t <= L and abs(o) <= w["thick"] / 2): return False
    return not any(a <= t <= b for _, a, b in w["ops"])

results = []
def line(name, ok, what):
    results.append(ok)
    print("%s %s: %s" % (name, "PASS" if ok else "FAIL", what))

walls, notes = read(open(found_f).read())
sound = [w for w in walls if not w["doubt"]]

# The runs of band as drawn: centre line ends (feet from the building's corner), thickness, owed length.
p = 4 / 12
RUNS = [("west", (0.25, 0), (0.25, 14), 0.5, 14, (5, 9)), ("north", (0, 13.75), (30, 13.75), 0.5, 30, (4, 7)),
        ("east", (29.75, 0), (29.75, 14), 0.5, 14, None), ("south-west", (0, 0.25), (7, 0.25), 0.5, 7, None),
        ("south-east", (13, 0.25), (30, 0.25), 0.5, 17, None), ("bay front", (7, -1.75), (13, -1.75), 0.5, 6, (8.5, 11.5)),
        ("bay's west return", (7.25, -2), (7.25, 0), 0.5, 2, None), ("bay's east return", (12.75, -2), (12.75, 0), 0.5, 2, None),
        ("partition N-S", (20 + p / 2, 0.5), (20 + p / 2, 13.5), p, 13, (3, 5.5)), ("partition E-W", (20 + p, 8 + p / 2), (29.5, 8 + p / 2), p, 9 + 2 / 12, None)]

def on_run(w, run):
    _, a, b, th, _, _ = run
    u = unit(sub(b, a)); n = (-u[1], u[0])
    if abs(dot(n, unit(sub(w["b"], w["a"])))) > 0.01: return False
    oa, ob = dot(n, sub(w["a"], a)), dot(n, sub(w["b"], a))
    faces_ok = all(abs(o + s * w["thick"] / 2 - s * th / 2) <= INCH + 1e-6 for o in (oa, ob) for s in (1, -1))
    t0, t1 = sorted((dot(u, sub(w["a"], a)), dot(u, sub(w["b"], a))))
    return faces_ok and min(t1, norm(sub(b, a))) - max(t0, 0) > INCH
def desc(ws): return "; ".join("wall %d %s long, %s thick%s%s" % (w["n"], said(w["long"]), said(w["thick"]), "".join(", %s %s to %s" % ("window" if k == "window" else "door", said(x), said(y)) for k, x, y in w["ops"]), ", in doubt" if w["doubt"] else "") for w in ws) or "none"

# b1: the bands are the walls: one sound wall on each run, its thickness within 1 in, its faces within 1 in of the band's long
# sides, its length within a wall's thickness of the run; no other sound wall on the bands.
oks, says, matched = [], [], {}
for run in RUNS:
    ws = [w for w in sound if on_run(w, run)]
    ok = len(ws) == 1 and abs(ws[0]["thick"] - run[3]) <= INCH + 1e-6 and abs(ws[0]["long"] - run[4]) <= run[3] + 1e-6
    if ws: matched[run[0]] = ws
    oks.append(ok)
    says.append("%s (%s by %s owed): %s%s" % (run[0], said(run[4]), said(run[3]), desc(ws), "" if ok else " <- not so"))
others = [w for w in sound if not any(w in v for v in matched.values()) and sum(on_band(((w["a"][0] + w["b"][0]) / 2 + f * (w["b"][0] - w["a"][0]) / 2, (w["a"][1] + w["b"][1]) / 2 + f * (w["b"][1] - w["a"][1]) / 2)) for f in (-0.8, -0.4, 0, 0.4, 0.8)) >= 2]
line("b1", all(oks) and not others, "%d sound walls found, %d of them on the ten runs; " % (len(sound), sum(len(v) for v in matched.values())) + "; ".join(says) + "; other sound walls on a band: %s" % desc(others))

# b2: an opening is in one wall, where it is drawn and as wide, within 1 in; the bay's mouth is no opening.
oks, says = [], []
for run in RUNS:
    ws = matched.get(run[0], [])
    if len(ws) != 1:
        oks.append(False); says.append("%s: not one wall" % run[0]); continue
    w = ws[0]; u = unit(sub(w["b"], w["a"])); ru = unit(sub(run[2], run[1]))
    ops = [(k, dot(ru, (w["a"][0] + u[0] * x, w["a"][1] + u[1] * x)), dot(ru, (w["a"][0] + u[0] * y, w["a"][1] + u[1] * y))) for k, x, y in w["ops"]]
    ops = [(k, min(a, b), max(a, b)) for k, a, b in ops]
    if run[5] is None:
        ok = not ops
    else:
        lo, hi = run[5]
        ok = len(ops) == 1 and abs(ops[0][1] - lo) <= INCH + 1e-6 and abs(ops[0][2] - hi) <= INCH + 1e-6
    oks.append(ok)
    says.append("%s: %s%s" % (run[0], ", ".join("%s %s to %s along it (%s wide)" % ("window" if k == "window" else "door", said(a), said(b), said(b - a)) for k, a, b in ops) or "no opening", "" if ok else " <- owed " + ("%s to %s" % (said(run[5][0]), said(run[5][1])) if run[5] else "none")))
mouth = [n for n in notes if abs(n[0] - 6) <= INCH + 1e-6 and 7 - 0.5 <= n[1][0] <= 13 + 0.5 and abs(n[1][1] - 0.25) <= 0.5]
oks.append(bool(mouth))
says.append("the bay's mouth said as no opening: %s" % ("yes, %s wide" % said(mouth[0][0]) if mouth else "no"))
line("b2", all(oks), "; ".join(says))

# b3: the two shares, on a 1 in grid.
drawn = covered = 0; found_area = off_band = 0
lo_x, hi_x, lo_y, hi_y = -1, 31, -3, 15
for i in range(int((hi_x - lo_x) * 12)):
    for j in range(int((hi_y - lo_y) * 12)):
        pt = (lo_x + (i + 0.5) / 12, lo_y + (j + 0.5) / 12)
        b = on_band(pt); f = any(in_body(pt, w) for w in sound)
        drawn += b; covered += b and f
        if f and pt[0] < 30: found_area += 1; off_band += not b
cover = covered / drawn if drawn else 0; off = off_band / found_area if found_area else 1
line("b3", cover >= 0.95 and off <= 0.05, "drawn as new wall %.2f SF (46.06 owed); the found sound walls cover %.2f SF of it, %.1f %% (95 %% owed); of their %.2f SF west of x 30, %.2f SF lies on no band, %.1f %% (5 %% at most)" % (drawn / 144, covered / 144, 100 * cover, found_area / 144, off_band / 144, 100 * off))

# b4: the shelf and the counter's back are not sound walls, and a doubt says why; the dashed pair is not found.
def overlap(w, x0, y0, x1, y1):
    n = 0
    for i in range(int((x1 - x0) * 12)):
        for j in range(int((y1 - y0) * 12)):
            n += in_body((x0 + (i + 0.5) / 12, y0 + (j + 0.5) / 12), w)
    return n / 144
shelf = [w for w in walls if overlap(w, 9, 12.4, 17, 13.5) >= 0.5]
counter = [w for w in walls if overlap(w, 28.9, 2, 29.5, 7) >= 0.5]
dashed = [w for w in walls if overlap(w, 8, 6, 16, 6.5) >= 0.5]
ok = all(w["doubt"] for w in shelf + counter) and not dashed
line("b4", ok, "on the shelf: %s%s; on the counter's back: %s%s; on the dashed pair: %s" % (desc(shelf), "".join(" (why: %s)" % w["doubt"][:110] for w in shelf if w["doubt"]), desc(counter), "".join(" (why: %s)" % w["doubt"][:110] for w in counter if w["doubt"]), desc(dashed)))

# b5: the standing house as it was found before the mend: the same places and thicknesses, and none less sure (call 359).
try:
    before, _ = read(open(before_f).read())
except OSError:
    before = None
def standing(ws): return [w for w in ws if (w["a"][0] + w["b"][0]) / 2 > 30.3]
now_s = standing(walls)
if before is None:
    line("b5", False, "no reply from before the mend to compare with (%s)" % before_f)
else:
    was = standing(before)
    def same(w, v): return abs(w["thick"] - v["thick"]) <= INCH / 8 + 1e-6 and (bool(w["doubt"]) or not v["doubt"]) and ((norm(sub(w["a"], v["a"])) <= INCH and norm(sub(w["b"], v["b"])) <= INCH) or (norm(sub(w["a"], v["b"])) <= INCH and norm(sub(w["b"], v["a"])) <= INCH))
    ok = len(was) == len(now_s) and all(any(same(w, v) for v in now_s) for w in was)
    line("b5", ok, "before: %s; now: %s" % (desc(was), desc(now_s)))

# b6: every value Assumed and sourced; each wall read from a band says so.
on_runs = [w for v in matched.values() for w in v]
bad = [w for w in on_runs if not (w["band"] and "Assumed" in w["band"] and "from the sheet" in w["band"])]
everything = "everything found is Assumed" in open(found_f).read()
line("b6", bool(on_runs) and not bad and everything, "%d walls on the runs, %d of them say they were read from a filled band, Assumed, from the sheet%s; the reply says everything found is Assumed: %s" % (len(on_runs), len(on_runs) - len(bad), (" (as: %s)" % on_runs[0]["band"]) if on_runs and on_runs[0]["band"] else "", "yes" if everything else "no"))

# b7: a sheet with no bands is found as before.
parts = b7.split()
line("b7", bool(parts) and all(x.endswith(":PASS") for x in parts), "with the same program: " + ", ".join(parts) + " (the plans' tests are run by cargo test -p plumbline-plans and tools/check.sh)")

# b8: the picture. Bands grey, thin lines black, sound walls blue, walls in doubt orange, openings red across the wall.
S = 36                                     # dots a foot
VX0, VY0, VX1, VY1 = -4, -6, 44, 16
WD, HT = (VX1 - VX0) * S, (VY1 - VY0) * S
img = bytearray(b"\xff" * (WD * HT * 3))
def put(x, y, c):
    if 0 <= x < WD and 0 <= y < HT:
        i = (y * WD + x) * 3; img[i:i + 3] = bytes(c)
def to_px(pt): return (int((pt[0] - VX0) * S), int((VY1 - pt[1]) * S))
def fill_poly(poly, c):
    pp = [to_px(q) for q in poly]
    ys = [q[1] for q in pp]
    for y in range(max(min(ys), 0), min(max(ys) + 1, HT)):
        xs = []
        for i in range(len(pp)):
            (x1, y1), (x2, y2) = pp[i], pp[(i + 1) % len(pp)]
            if (y1 > y) != (y2 > y): xs.append(x1 + (y - y1) * (x2 - x1) / (y2 - y1))
        xs.sort()
        for a, b in zip(xs[::2], xs[1::2]):
            for x in range(int(a), int(b) + 1): put(x, y, c)
def seg(a, b, c, wpx=1):
    (x0, y0), (x1, y1) = to_px(a), to_px(b)
    n = max(abs(x1 - x0), abs(y1 - y0), 1)
    for k in range(n + 1):
        x, y = x0 + (x1 - x0) * k / n, y0 + (y1 - y0) * k / n
        for dx in range(-(wpx // 2), wpx - wpx // 2):
            for dy in range(-(wpx // 2), wpx - wpx // 2): put(int(x) + dx, int(y) + dy, c)
for b in BANDS: fill_poly(b, (170, 170, 170))
for a, b in THIN: seg(a, b, (90, 90, 90))
for w in walls:
    u = unit(sub(w["b"], w["a"])); n = (-u[1], u[0]); h = w["thick"] / 2
    col = (230, 120, 0) if w["doubt"] else (20, 70, 220)
    c = [(w["a"][0] + n[0] * s * h, w["a"][1] + n[1] * s * h) for s in (1, -1)] + [(w["b"][0] + n[0] * s * h, w["b"][1] + n[1] * s * h) for s in (-1, 1)]
    for i in range(4): seg(c[i], c[(i + 1) % 4], col, 3)
    seg(w["a"], w["b"], col, 1)
    for _, x, y in w["ops"]:
        for t in (x, y):
            m = (w["a"][0] + u[0] * t, w["a"][1] + u[1] * t)
            seg((m[0] + n[0] * (h + 0.4), m[1] + n[1] * (h + 0.4)), (m[0] - n[0] * (h + 0.4), m[1] - n[1] * (h + 0.4)), (220, 0, 0), 3)
raw = b"".join(b"\x00" + bytes(img[y * WD * 3:(y + 1) * WD * 3]) for y in range(HT))
def chunk(t, d): return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
open(png_f, "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", WD, HT, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(bytes(raw), 6)) + chunk(b"IEND", b""))
line("b8", True, "the picture is %s (%d by %d dots): bands grey, sound walls blue, walls in doubt orange, openings red across the wall; it is read by a person" % (png_f, WD, HT))

print("%d of %d lines pass" % (sum(results), len(results)))
sys.exit(0 if all(results) else 1)
PY
