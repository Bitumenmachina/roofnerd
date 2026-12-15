#!/usr/bin/env bash
# A wall whose line runs on as something else's is still found, and nothing is dropped without a
# word (DECISIONS.md call 346). Run from plumbline/:  demos/wallruns.sh
#
# Written before the mend, from demos/wallruns.md, where every figure is worked by hand. The sheet
# is made up by demos/wallruns.py (every size invented): one room 16 ft by 12 ft outside, walls 6 in
# thick, at 1/8" = 1'-0"; its west outside line runs on north as a 4 in wall's line, a bay's mouth
# has the inside line drawn across it, and a sliding door's leaf is drawn on the east wall's
# outside line. An empty job, the sheet brought in, the scale set from the north wall's outside
# line (16 ft), and its walls asked for on the whole sheet and in a box round the room. Each line
# w1 to w9 says PASS or FAIL with what it read; w10 compares the walls with what the program said before the mend
# (demos/wallruns-before.txt): none lost, none sound then in doubt now. Python 3, standard library only.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet -p plumbline || exit 1; fi
P="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source "made-up sheet")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }

python3 demos/wallruns.py "$T/sheet.pdf" || { echo "FAIL: the sheet was not drawn"; exit 1; }
J="$T/job.json"
"$P" new "$J" "A made-up room (not a real job)" >/dev/null || { echo "FAIL: no job"; exit 1; }
L=$(made "$("$P" level "$J" "First floor" --elevation "0 ft" --height "9 ft" "${A[@]}")")
D=$(made "$("$P" drawing "$J" "$L" "Made-up plan" --file "$T/sheet.pdf" "${A[@]}")")
# The north wall's outside line, 0 to 16 ft along it: page points 120,248 to 264,248.
"$P" calibrate "$J" "$D" --from "120,248" --to "264,248" --distance "16 ft" "${A[@]}" >/dev/null || { echo "FAIL: the scale was not set"; exit 1; }
"$P" find-walls "$J" "$D" > "$T/whole.txt" 2>&1 || { echo "FAIL: find-walls on the whole sheet"; cat "$T/whole.txt"; exit 1; }
"$P" find-walls "$J" "$D" --within "13,14" "33,30" > "$T/box.txt" 2>&1 || { echo "FAIL: find-walls in the box"; cat "$T/box.txt"; exit 1; }
echo "=== the whole sheet"; cat "$T/whole.txt"
echo "=== in the box from 13' 0\" east, 14' 0\" north to 33' 0\" east, 30' 0\" north"; cat "$T/box.txt"
echo "=== the checks"

python3 - "$T/sheet.pdf" "$T/whole.txt" "$T/box.txt" demos/wallruns-before.txt <<'PY'
import math, re, sys
pdf, whole_f, box_f, before_f = sys.argv[1:5]
K = 16.0 / 144.0                      # feet a point: the north wall's outside line is 144 pt and 16 ft
X0, Y0 = 120 * K, 140 * K             # the room's south-west outside corner, in feet on the plan
TOL = 1.0 / 12                         # places are said to the inch: 1 in either way
data = open(pdf, "rb").read().decode("latin-1")
LINES = [((float(a) * K, float(b) * K), (float(c) * K, float(d) * K)) for a, b, c, d in re.findall(r"([\d.]+) ([\d.]+) m ([\d.]+) ([\d.]+) l S", data)]

def inches(t):
    m = re.fullmatch(r"(-?)(\d+)' (\d+)(?: (\d+)/(\d+))?\"", t.strip())
    n = int(m[2]) * 12 + int(m[3]) + (int(m[4]) / int(m[5]) if m[4] else 0)
    return -n if m[1] else n
LEN = r"(-?\d+' \d+(?: \d+/\d+)?\")"
def ft(t): return inches(t) / 12.0
def said(t): return "%d' %d\"" % divmod(round(t * 12), 12)

def read(text):
    walls, left, cut, inside = [], {}, [], None
    m = re.search(r"(\d+) straight lines read", text); read_n = int(m[1]) if m else None
    m = re.search(r": (\d+) lines? outside it", text); outside = int(m[1]) if m else 0
    m = re.search(r"the box cuts \d+ walls?: (.*?)\. A line", text)
    if m:
        for g in re.findall(LEN + " east, " + LEN + " north to " + LEN + " east, " + LEN + " north", m[1]):
            cut.append(((ft(g[0]), ft(g[1])), (ft(g[2]), ft(g[3]))))
    for line in text.splitlines():
        w = re.match(r"\s+wall (\d+): from " + LEN + " east, " + LEN + " north to " + LEN + " east, " + LEN + " north, " + LEN + " long, " + LEN + " thick", line)
        if w:
            g = w.groups()
            walls.append({"n": int(g[0]), "a": (ft(g[1]), ft(g[2])), "b": (ft(g[3]), ft(g[4])), "long": ft(g[5]), "thick": ft(g[6]), "ops": [], "doubt": False})
            continue
        o = re.match(r"\s+(door or open doorway|window): " + LEN + " to " + LEN + r" from its \w+ end, " + LEN + " wide", line)
        if o and walls:
            walls[-1]["ops"].append((ft(o[2]), ft(o[3])))
        if re.match(r"\s+in doubt, at ", line) and walls:
            walls[-1]["doubt"] = True
        if line.strip() == "not taken as walls:":
            inside = True; continue
        if inside:
            if not line.startswith("    "):
                inside = False; continue
            item = line.strip()
            s = re.match(r"1 set of (\d+) evenly spaced lines", item)
            n = re.match(r"(\d+) (?:dashed )?lines? ", item)
            if s:
                left[item] = int(s[1])
            elif n and "across a wall too near" not in item:
                left[item] = int(n[1])
    return {"walls": walls, "left": left, "read": read_n, "outside": outside, "cut": cut}

def sub(p, q): return (p[0] - q[0], p[1] - q[1])
def dot(p, q): return p[0] * q[0] + p[1] * q[1]
def norm(p): return math.hypot(*p)
def unit(p): n = norm(p); return (p[0] / n, p[1] / n)

def in_a_wall(l, walls):
    """The finder's own reading of a line that is a wall's: its middle inside a wall found, or half its length along one."""
    m = ((l[0][0] + l[1][0]) / 2, (l[0][1] + l[1][1]) / 2)
    run, lu = 0.0, unit(sub(l[1], l[0]))
    for w in walls:
        u = unit(sub(w["b"], w["a"])); nn = (-u[1], u[0]); L = norm(sub(w["b"], w["a"]))
        t, o = dot(u, sub(m, w["a"])), dot(nn, sub(m, w["a"]))
        if -w["thick"] <= t <= L + w["thick"] and abs(o) <= w["thick"] / 2 + TOL:
            return True
        if abs(lu[0] * u[1] - lu[1] * u[0]) < 0.01 and all(abs(dot(nn, sub(p, w["a"]))) <= w["thick"] / 2 + TOL for p in l):
            t0, t1 = sorted(dot(u, sub(p, w["a"])) for p in l)
            run += max(0.0, min(t1, L) - max(t0, 0.0))
    return run >= norm(sub(l[1], l[0])) / 2 - 1e-9

def beside_in_part(l, others):
    """Another line square with it, 3 in to 14 in off, alongside it for 2 ft or more."""
    lu = unit(sub(l[1], l[0])); nn = (-lu[1], lu[0]); t0, t1 = sorted(dot(lu, p) for p in l)
    if t1 - t0 < 2 - 1e-6:
        return False
    for m in others:
        if m is l: continue
        mu = unit(sub(m[1], m[0]))
        if abs(lu[0] * mu[1] - lu[1] * mu[0]) > 0.005: continue
        off = abs(dot(nn, sub(m[0], l[0])))
        s0, s1 = sorted(dot(lu, p) for p in m)
        if 0.25 - 1e-6 <= off <= 14 / 12 + 1e-6 and s1 - s0 >= 2 - 1e-6 and min(t1, s1) - max(t0, s0) >= 2 - 1e-6:
            return True
    return False

results = []
def line(name, ok, what):
    results.append(ok)
    print("%s %s: %s" % (name, "PASS" if ok else "FAIL", what))

whole, box = read(open(whole_f).read()), read(open(box_f).read())
lo_b, hi_b = (13.0, 14.0), (33.0, 30.0)
def in_box(p): return lo_b[0] - 1e-3 <= p[0] <= hi_b[0] + 1e-3 and lo_b[1] - 1e-3 <= p[1] <= hi_b[1] + 1e-3
box_lines = [l for l in LINES if in_box(l[0]) and in_box(l[1])]

# w1: every line is a wall's or is under "not taken as walls", and the counts add.
oks, says = [], []
for name, r, lines in (("whole sheet", whole, LINES), ("box", box, box_lines)):
    walls_lines = sum(1 for l in lines if in_a_wall(l, r["walls"]))
    left = sum(r["left"].values())
    oks.append(len(LINES) == 23 and r["read"] == len(lines) and walls_lines + left == len(lines) and (name != "box" or r["read"] + r["outside"] == 23))
    says.append("%s: %d lines read (%d drawn), %d in the walls found + %d under \"not taken as walls\" = %d%s" % (name, r["read"] or 0, len(lines), walls_lines, left, walls_lines + left, ", %d outside the box" % r["outside"] if name == "box" else ""))
line("w1", all(oks), "; ".join(says))

# w2: a line beside another for part of its length, not a wall's, is under a reason of its own.
oks, says = [], []
for name, r, lines in (("whole sheet", whole, LINES), ("box", box, box_lines)):
    free = [l for l in lines if not in_a_wall(l, r["walls"])]
    part = [l for l in free if beside_in_part(l, lines)]
    own = sum(v for k, v in r["left"].items() if k.split(" ", 2)[-1].startswith("beside another"))
    lone = sum(v for k, v in r["left"].items() if "with no line beside them" in k or "too short to be a wall's" in k)
    oks.append(own == len(part) and lone == len(free) - len(part))
    west_in = any(abs(l[0][0] - (X0 + 0.5)) < 1e-6 and abs(l[1][0] - (X0 + 0.5)) < 1e-6 for l in part)
    says.append("%s: %d lines not a wall's beside another for part of its length (the west wall's inside line %s), %d said so; %d alone or short, %d said so" % (name, len(part), "among them" if west_in else "not among them", own, len(free) - len(part), lone))
line("w2", all(oks), "; ".join(says))

def on(w, a, b):
    """The wall lies on the centre line from a to b (within an inch) and overlaps it."""
    u = unit(sub(b, a)); nn = (-u[1], u[0]); L = norm(sub(b, a))
    if any(abs(dot(nn, sub(p, a))) > TOL for p in (w["a"], w["b"])): return False
    t0, t1 = sorted(dot(u, sub(p, a)) for p in (w["a"], w["b"]))
    return min(t1, L) - max(t0, 0) > TOL
def ends_at(w, a, b):
    E = 0.75 / 12                     # an end said to the inch is within half an inch of the hand figure
    return (norm(sub(w["a"], a)) <= E and norm(sub(w["b"], b)) <= E) or (norm(sub(w["a"], b)) <= E and norm(sub(w["b"], a)) <= E)
def desc(ws): return "; ".join("wall %d %s long, %s thick%s%s" % (w["n"], said(w["long"]), said(w["thick"]), "".join(", opening %s to %s" % (said(o[0]), said(o[1])) for o in w["ops"]), ", in doubt" if w["doubt"] else "") for w in ws) or "none found"

c = 0.25
WEST = ((X0 + c, Y0 + c), (X0 + c, Y0 + 12 - c))
NORTH = ((X0 + c, Y0 + 12 - c), (X0 + 16 - c, Y0 + 12 - c))
EAST = ((X0 + 16 - c, Y0 + c), (X0 + 16 - c, Y0 + 12 - c))
SOUTH = ((X0 + c, Y0 + c), (X0 + 16 - c, Y0 + c))
FOUR = ((X0 + 1 / 6, Y0 + 11.5), (X0 + 1 / 6, Y0 + 32))

def plain(r, ab, thick):
    ws = [w for w in r["walls"] if on(w, *ab)]
    return ws, len(ws) == 1 and ends_at(ws[0], *ab) and abs(ws[0]["thick"] - thick) <= 1 / 96 and not ws[0]["doubt"] and not ws[0]["ops"]
def east(r):
    ws = sorted([w for w in r["walls"] if on(w, *EAST)], key=lambda w: min(w["a"][1], w["b"][1]))
    one = len(ws) == 1 and ends_at(ws[0], *EAST) and len(ws[0]["ops"]) == 1 and abs(ws[0]["ops"][0][0] - 3.75) <= TOL and abs(ws[0]["ops"][0][1] - 7.75) <= TOL
    two = len(ws) == 2 and ends_at(ws[0], EAST[0], (X0 + 16 - c, Y0 + 4)) and ends_at(ws[1], (X0 + 16 - c, Y0 + 8), EAST[1])
    return ws, (one or two) and all(not w["doubt"] and abs(w["thick"] - 0.5) <= 1 / 96 for w in ws)
def south(r):
    ws = sorted([w for w in r["walls"] if on(w, *SOUTH)], key=lambda w: min(w["a"][0], w["b"][0]))
    one = len(ws) == 1 and ends_at(ws[0], *SOUTH) and len(ws[0]["ops"]) == 1 and abs(ws[0]["ops"][0][0] - 4.75) <= TOL and abs(ws[0]["ops"][0][1] - 10.75) <= TOL
    two = len(ws) == 2 and ends_at(ws[0], SOUTH[0], (X0 + 5, Y0 + c)) and ends_at(ws[1], (X0 + 11, Y0 + c), SOUTH[1])
    return ws, (one or two) and all(not w["doubt"] and abs(w["thick"] - 0.5) <= 1 / 96 for w in ws)

ws, ok = plain(whole, WEST, 0.5); line("w3", ok, "west, 11' 6\" by 6\" owed: " + desc(ws))
ws, ok = plain(whole, NORTH, 0.5); line("w4", ok, "north, 15' 6\" by 6\" owed: " + desc(ws))
ws, ok = east(whole); line("w5", ok, "east, 11' 6\" with a doorway 3' 9\" to 7' 9\" (4' 0\" wide), or 3' 9\" and 3' 9\", owed: " + desc(ws))
ws, ok = south(whole); line("w6", ok, "south, 15' 6\" open 4' 9\" to 10' 9\", or 4' 9\" and 4' 9\", owed: " + desc(ws))
ws = [w for w in whole["walls"] if on(w, *FOUR)]
ok = len(ws) == 1 and 20 - TOL <= ws[0]["long"] <= 20.25 + TOL and abs(ws[0]["thick"] - 1 / 3) <= 1 / 96 and not ws[0]["doubt"] and abs(max(ws[0]["a"][1], ws[0]["b"][1]) - (Y0 + 32)) <= TOL
line("w7", ok, "the 4 in wall, 20' 0\" to 20' 3\" by 4\" owed: " + desc(ws))

# w8: nothing twice on one stretch; nothing found that is not in the table (the bay's front and sides aside).
BAY = [((X0 + 5, Y0 - 1.75), (X0 + 11, Y0 - 1.75)), ((X0 + 5.25, Y0 - 2), (X0 + 5.25, Y0)), ((X0 + 10.75, Y0 - 2), (X0 + 10.75, Y0))]
table = [WEST, NORTH, EAST, SOUTH, FOUR]
stray = [w for w in whole["walls"] if not any(on(w, *ab) for ab in table + BAY)]
twice = []
for i, w in enumerate(whole["walls"]):
    for v in whole["walls"][i + 1:]:
        u = unit(sub(w["b"], w["a"])); nn = (-u[1], u[0])
        if abs(dot(nn, unit(sub(v["b"], v["a"])))) < 0.01 and all(abs(dot(nn, sub(p, w["a"]))) <= max(w["thick"], v["thick"]) for p in (v["a"], v["b"])):
            t0, t1 = sorted(dot(u, sub(p, w["a"])) for p in (v["a"], v["b"]))
            if min(t1, norm(sub(w["b"], w["a"]))) - max(t0, 0) > 2 * TOL:
                twice.append((w["n"], v["n"]))
line("w8", not stray and not twice, "%d walls found; not in the table: %s; found twice on one stretch: %s" % (len(whole["walls"]), desc(stray) if stray else "none", ", ".join("walls %d and %d" % p for p in twice) or "none"))

# w9: the box does not change the room, and says what it cuts.
w_ws, w_ok = plain(box, WEST, 0.5); n_ws, n_ok = plain(box, NORTH, 0.5); e_ws, e_ok = east(box)
cut4 = any(abs(a[0] - FOUR[0][0]) <= TOL and abs(b[0] - FOUR[0][0]) <= TOL for a, b in box["cut"])
line("w9", w_ok and n_ok and e_ok and cut4, "in the box: west %s; north %s; east %s; the box says it cuts the 4 in wall: %s" % (desc(w_ws), desc(n_ws), desc(e_ws), "yes" if cut4 else "no"))

# w10: against what the program said before the second look (demos/wallruns-before.txt): no wall found then is lost, and none
# sound then is in doubt now. Two walls are one where one's centre line lies within 0.6 ft of the other's and they overlap for half
# the shorter (the rule the lead compared the two replies by, call 346).
before_text = open(before_f).read()
b_whole = read(before_text.split("=== in the box")[0])
b_box = read("=== in the box" + before_text.split("=== in the box")[1])
def same(w, v, tol=0.6):
    L = norm(sub(w["b"], w["a"])); Lv = norm(sub(v["b"], v["a"]))
    if L < 1e-6: return False
    u = unit(sub(w["b"], w["a"])); nn = (-u[1], u[0])
    if max(abs(dot(nn, sub(p, w["a"]))) for p in (v["a"], v["b"])) > tol: return False
    t0, t1 = sorted(dot(u, sub(p, w["a"])) for p in (v["a"], v["b"]))
    return min(L, t1) - max(0, t0) >= 0.5 * min(L, Lv)
oks, says = [], []
for name, b, a in (("whole sheet", b_whole, whole), ("box", b_box, box)):
    lost = [w for w in b["walls"] if not any(same(w, v) for v in a["walls"])]
    doubted = [w for w in b["walls"] if not w["doubt"] and any(same(w, v) for v in a["walls"]) and all(v["doubt"] for v in a["walls"] if same(w, v))]
    new = [v for v in a["walls"] if not any(same(w, v) for w in b["walls"])]
    oks.append(not lost and not doubted)
    says.append("%s: before %d walls, now %d; lost %d; sound before and in doubt now %d; new %d (%d in doubt)" % (name, len(b["walls"]), len(a["walls"]), len(lost), len(doubted), len(new), sum(v["doubt"] for v in new)))
line("w10", all(oks), "; ".join(says))

print("%d of %d lines pass" % (sum(results), len(results)))
sys.exit(0 if all(results) else 1)
PY
