#!/usr/bin/env python3
# What a map (BUILDOS_MAP) says a picked thing's panel and its label hold (contract 472F).
#   picked.py MAP figure "Width" "1' 8\""       the figure stands right under its label
#   picked.py MAP reads "$ per SF"              a line on the model window begins with these words
#   picked.py MAP clear "Tag Wall 6" X0 Y0 X1 Y1  the label lies on no part of the box, in dots
#   picked.py MAP numbered "Tag Wall 6"         the label is on the screen
#   picked.py MAP key "Unit cost"               the pointer on a control: its key's label says "Key ..." and crosses no control
#   picked.py MAP sizes "41' 3\"" "23' 11\""      the plan's walls wear these sizes, each at least once, and no other (contract 495L)
#   picked.py MAP outside X0 Y0 X1 Y1 FEET "41' 3\"" ...  these sizes stand outside the house, whose outside corners are these dots and
#                                               which is FEET wide, their middles 2 ft or more off it: 1/2 in on a 1/4 in plan
#   picked.py MAP apart                         no two of the plan's sizes and room names lie on each other
import re
import sys

rows = [line.rstrip("\n").split("\t") for line in open(sys.argv[1], encoding="utf-8")]
types = [([float(v) for v in r[4:8]], r[8], float(r[2])) for r in rows if r[0] == "type" and r[1] == "model"]
rects = {}
for r in rows:
    if r[0] == "rect" and r[1] == "model":
        rects.setdefault(r[2], [float(v) for v in r[3:7]])

def fail(words):
    sys.exit(f"FAIL: {words}")

def cross(a, b):
    w, h = min(a[0] + a[2], b[0] + b[2]) - max(a[0], b[0]), min(a[1] + a[3], b[1] + b[3]) - max(a[1], b[1])
    return w > 1 and h > 1

what, args = sys.argv[2], sys.argv[3:]
if what == "figure":
    label, wanted = args
    under = []
    for box, words, _ in types:
        if words == label:
            below = [(b[1], w) for b, w, _ in types if 0 < b[1] - box[1] < 34 and -2 <= b[0] - box[0] < 22]
            if below:
                under.append(min(below)[1])
    if not under:
        fail(f"no figure under \"{label}\" on the panel")
    if wanted not in under:
        fail(f"{label} reads {under}, not \"{wanted}\"")
    print(f"    {label}: {wanted}")
elif what == "reads":
    got = [w for _, w, _ in types if w.lower().startswith(args[0].lower())]
    if not got:
        fail(f"not on screen: {args[0]}")
    print(f"    {got[0]}")
elif what in ("clear", "numbered"):
    if args[0] not in rects:
        # A label with no name of its own on the map is found by its words, off every panel.
        floats = [[float(v) for v in r[2:6]] for r in rows if r[0] == "float" and r[1] == "model"]
        for box, words, _ in types:
            if words.lower() == args[0].removeprefix("Tag ").lower() and not any(cross(box, f) for f in floats):
                rects[args[0]] = [box[0] - 6, box[1] - 3, box[2] + 12, box[3] + 6]
    if args[0] not in rects:
        fail(f"no label \"{args[0]}\" on the model; there are {[n for n in rects if n.startswith('Tag ')]}")
    b = rects[args[0]]
    if what == "clear":
        x0, y0, x1, y1 = (float(v) for v in args[1:5])
        thing = [min(x0, x1), min(y0, y1), abs(x1 - x0), abs(y1 - y0)]
        if cross(b, thing):
            fail(f"{args[0]} at {b} lies on what it names, at {thing}")
    print(f"    {args[0]}: {'clear of what it names' if what == 'clear' else 'on the plan'}")
elif what == "key":
    tips = [(b, w) for b, w, size in types if re.fullmatch(r"Key \S+", w)]
    if not tips:
        fail(f"the pointer on {args[0]}: no label says \"Key ...\"")
    (x, y, w, h), words = tips[0]
    tip = [x - 6, y - 3, w + 12, h + 6]
    own = rects.get(args[0])
    over = [n for n, b in rects.items() if not n.startswith("Tag ") and cross(tip, b) and not (own and b[0] <= own[0] and b[1] <= own[1] and b[0] + b[2] >= own[0] + own[2] and b[1] + b[3] >= own[1] + own[3] and n != args[0])]
    if over:
        fail(f"the pointer on {args[0]}: \"{words}\" at {tip} lies on {over}")
    print(f"    {args[0]}: \"{words}\", clear of every control")
elif what == "apart":
    # A size reads 40' 0", 12' 6 1/2"; a room's name is given.
    names = set(args)
    # A panel's figures are not the plan's: only what lies off every floating thing is asked after.
    floats = [[float(v) for v in r[2:6]] for r in rows if r[0] == "float" and r[1] == "model"]
    on = [(b, w) for b, w, _ in types if (w in names or re.fullmatch(r"\d+' \d+( \d+/\d+)?\"", w)) and not any(cross(b, f) for f in floats)]
    missing = names - {w for _, w in on}
    if missing:
        fail(f"a room has lost its name: {sorted(missing)}")
    for i, (a, x) in enumerate(on):
        for b, y in on[i + 1:]:
            if cross(a, b):
                fail(f"\"{x}\" at {a} lies on \"{y}\" at {b}")
    print(f"    {len(on)} names and sizes on the plan, none on another; the rooms: {', '.join(sorted(names)) or 'none'}")
elif what in ("sizes", "outside"):
    floats = [[float(v) for v in r[2:6]] for r in rows if r[0] == "float" and r[1] == "model"]
    on = [(b, w) for b, w, _ in types if re.fullmatch(r"\d+' \d+( \d+/\d+)?\"", w) and not any(cross(b, f) for f in floats)]
    wanted = args if what == "sizes" else args[5:]
    missing = [w for w in wanted if w not in {x for _, x in on}]
    if missing:
        fail(f"no wall wears {missing}; the plan's sizes are {sorted({w for _, w in on})}")
    if what == "sizes":
        other = sorted({w for _, w in on} - set(wanted))
        if other:
            fail(f"a wall wears {other}, not one of {wanted}")
        print(f"    the walls wear {', '.join(wanted)}, and nothing else")
    else:
        x0, y0, x1, y1, feet = (float(v) for v in args[:5])
        (x0, x1), (y0, y1) = sorted((x0, x1)), sorted((y0, y1))
        foot = (x1 - x0) / feet
        for b, w in on:
            if w in wanted:
                x, y = b[0] + b[2] / 2, b[1] + b[3] / 2
                off = max(x0 - x, x - x1, y0 - y, y - y1) / foot
                # A dot either way in the box and the corners.
                if off < 2.0 - 2.0 / foot:
                    fail(f"{w} stands {off:.2f} ft off the house, not 2 ft")
                print(f"    {w} stands {off:.2f} ft outside the house")
else:
    fail(f"picked.py does not know {what}")
