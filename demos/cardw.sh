#!/usr/bin/env bash
# The card of the tool in hand, whole at every window (call 283, piece C; demos/cardw.md, which is the standard and has the figures by hand).
# Four sessions, each on a screen of its own size: f (1024 by 768, the fourth step), t (1024 by 768, the third step), s (720 by 520, the first
# step) and w (2560 by 1440, the window 1600 by 960, the first step). In each, on the plan with the job's menu shut, Wall, Door and Fixture are
# taken in hand in turn and put down with Esc; the map is kept before and after each. Every line of the check is printed (LINE f-Wall-K1 PASS
# ...); the script fails at its end if any line is red, so that the red proof on the programs of before reads line by line.
# Run from the root through tools/window-run.sh:  [BUILDOS_BIN=<folder>] demos/cardw.sh [pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/card}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/house.json"; "$P" sixteen "$J" >/dev/null
# The same house with the items the program ships with, so that the Cabinets tool has its lists (contract 498S, P1 to P4).
JC="$T/cabinets.json"; cp "$J" "$JC"; "$P" import items "$JC" starter >/dev/null

# What every session has beside the kit (as demos/lettersw.sh has it).
cat > "$T/kit.sh" <<'KIT'
win() { xdotool search --name 'BuildOS: model' | head -1; }
row() { grep $'^lettering\t' "$BUILDOS_MAP" 2>/dev/null | head -1 | cut -f2- | tr '\t' ' '; }
window_size() { awk -F'\t' '$1=="window" && $2=="model" {print $5, $6}' "$BUILDOS_MAP"; }
keep_map() { cp "$BUILDOS_MAP" "$OUT/m-$1.txt"; }
wait_row() { local n=0; while [ "$n" -lt 60 ] && [ "$(row | cut -d' ' -f1)" != "$1" ]; do sleep 3; n=$((n + 1)); done; drawn_for 4 6; }
press() { xdotool windowraise "$(win)"; drawn_for 2 1; on "$1"; }
larger_to() { press "Larger text"; wait_row "$1"; }
shut_menu() { local n=0; while [ -n "$(where model 'Smaller text')" ] && [ "$n" -lt 3 ]; do esc; n=$((n + 1)); done; }
# The tool in hand, read from the card's own lettering: its name at 13 in the accent colour.
held() { awk -F'\t' -v t="$1" '$1=="type" && $2=="model" && $3=="13" && $4=="1A44C2" && $NF==t {print $NF}' "$BUILDOS_MAP" | head -1; }
# Each tool taken in hand from the dock as a person does (the model window raised first: on a small screen the estimate window stands over it), the map kept before and after, a picture, and put down with Esc.
in_hand() {   # $1 the session's letter, capital; $2 the tool
  park; drawn_for 2 2; keep_map "$1-$2-0"
  press "$2"; drawn_for 4 4; park; drawn_for 2 2
  echo "$1 IN HAND $2: $(held "$2")"
  keep_map "$1-$2"; shot
  local n=0; while [ -n "$(held "$2")" ] && [ "$n" -lt 3 ]; do esc; n=$((n + 1)); done
  park
}
session_steps() {   # $1 the letter, capital; $2 how many presses of Larger
  export BUILDOS_SETTINGS="$T/settings-$1.txt"; rm -f "$BUILDOS_SETTINGS"
  open_window "$JOB"
  park
  echo "$1 WINDOW: $(window_size)"
  local i; for i in $(seq 1 "$2"); do larger_to "$i"; done
  echo "$1 ROW: $(row)"
  shut_menu
  focus; strike t 4; view_rest; park; drawn_for 4 4
  echo "$1 PLAN: $(awk -F'\t' '$1=="plan" {print "at rest"}' "$BUILDOS_MAP" | head -1)"
  in_hand "$1" Wall
  in_hand "$1" Door
  in_hand "$1" Fixture
  close_window
}
# Contract 498S: the panel of the Cabinets tool on a small window, as it is taken in hand, with its "More" pressed, and with it pressed again.
fold_steps() {   # $1 the letter, capital
  export BUILDOS_SETTINGS="$T/settings-$1.txt"; rm -f "$BUILDOS_SETTINGS"
  open_window "$JOB"; park
  echo "$1 WINDOW: $(window_size)"
  focus; strike t 4; view_rest; park; drawn_for 4 4; keep_map "$1-0"
  press "Cabinets"; drawn_for 4 4; park; drawn_for 2 2; keep_map "$1-1"; shot
  if [ -n "$(where model 'Tool more')" ]; then
    on "Tool more"; drawn_for 4 4; park; drawn_for 2 2; keep_map "$1-2"; shot
    on "Tool more"; drawn_for 4 4; park; drawn_for 2 2; keep_map "$1-3"
  fi
  close_window
}
KIT

session_at() {   # $1 name, $2 screen WxH, $3 presses of Larger
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="${5:-$J}"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png "\$OUT"/m-*.txt "\$OUT"/said.txt
. "$PWD/demos/window.sh"
. "$T/kit.sh"
${4:-session_steps} ${1^^} $3
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 1500 xvfb-run -a -s "-screen 0 ${2}x24" "$T/session-$1.sh" || true
  cp "$T/map.txt.said" "$OUT/$1/said.txt" 2>/dev/null || true
  [ ! -s "$T/missing.txt" ] || { echo "MISSING ($1):"; head -8 "$T/missing.txt"; }
  if grep -q "panicked" "$T/app.log" 2>/dev/null; then echo "PANIC ($1):"; grep -A3 panicked "$T/app.log" | head; fi
  [ -e "$T/end-$1" ] && echo "END: session $1 reached its end" || echo "END: session $1 did not reach its end"
}

echo "---- session f (1024 by 768, the fourth step)"; session_at f 1024x768 3 | tee "$T/f.log"
echo "---- session t (1024 by 768, the third step)"; session_at t 1024x768 2 | tee "$T/t.log"
echo "---- session s (720 by 520, the first step)"; session_at s 720x520 0 | tee "$T/s.log"
echo "---- session w (2560 by 1440, the window 1600 by 960, the first step)"; session_at w 2560x1440 0 | tee "$T/w.log"
echo "---- session c (1024 by 792, the window 1024 by 720, the first step: Cabinets)"; session_at c 1024x792 0 fold_steps "$JC" | tee "$T/c.log"
echo "---- session d (720 by 520, the least window, the first step: Cabinets)"; session_at d 720x520 0 fold_steps "$JC" | tee "$T/d.log"
cat "$T/f.log" "$T/t.log" "$T/s.log" "$T/w.log" "$T/c.log" "$T/d.log" > "$OUT/sessions.log"

# What is asserted, line by line of demos/cardw.md (the lines above are the evidence).
python3 -I - "$OUT" <<'PY'
import os, sys
out = sys.argv[1]
log = open(os.path.join(out, "sessions.log")).read().splitlines()
def got(key):
    for l in log:
        if l.startswith(key + ": "): return l[len(key) + 2:].strip()
    return None
def load(path):
    m = {"win": None, "floats": [], "rect": {}, "types": [], "step": None}
    if not os.path.exists(path): return None
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        if f[0] == "window" and f[1] == "model": m["win"] = tuple(float(v) for v in f[2:6])
        elif f[0] == "float": m["floats"].append(tuple(float(v) for v in f[2:6]))
        elif f[0] == "rect" and f[1] == "model": m["rect"].setdefault(f[2], tuple(float(v) for v in f[3:7]))
        elif f[0] == "type" and f[1] == "model": m["types"].append((float(f[2]), f[3], tuple(float(v) for v in f[4:8]), f[8] if len(f) > 8 else ""))
        elif f[0] == "lettering": m["step"] = float(f[2])
    return m
def holds(b, r):   # the box b holds the middle of the box r
    return b[0] - 0.5 <= r[0] + r[2] / 2 <= b[0] + b[2] + 0.5 and b[1] - 0.5 <= r[1] + r[3] / 2 <= b[1] + b[3] + 0.5
def inside(b, r, slack=0.5):   # the box r is whole inside the box b
    return r[0] >= b[0] - slack and r[1] >= b[1] - slack and r[0] + r[2] <= b[0] + b[2] + slack and r[1] + r[3] <= b[1] + b[3] + slack
def smallest(boxes): return min(boxes, key=lambda b: b[2] * b[3]) if boxes else None
def dock_of(m):
    for n in ("Move", "Delete", "More tools", "Cabinets and items", "Systems"):
        r = m["rect"].get(n)
        if r:
            f = smallest([f for f in m["floats"] if holds(f, r)])
            if f: return f
    return None
def crossed(m):
    fs, bad = m["floats"], []
    for i in range(len(fs)):
        for j in range(i + 1, len(fs)):
            a, b = fs[i], fs[j]
            w = min(a[0] + a[2], b[0] + b[2]) - max(a[0], b[0]); h = min(a[1] + a[3], b[1] + b[3]) - max(a[1], b[1])
            if w > 0.005 and h > 0.005: bad.append(f"{a[0]:.0f},{a[1]:.0f} {a[2]:.0f}x{a[3]:.0f} and {b[0]:.0f},{b[1]:.0f} {b[2]:.0f}x{b[3]:.0f} by {w:.0f}x{h:.0f}")
    return bad
def box(b): return "none" if b is None else f"{b[0]:.1f},{b[1]:.1f} {b[2]:.1f}x{b[3]:.1f}"
ACCENT = "1A44C2"
LABELS = {"Wall": ["Thickness", "Height", "Set by", "Centerline", "Face"],
          "Door": ["Width", "Height", "Sill height"],
          "Fixture": ["What it is", "Size L x W x H, ft", "Height AFF"]}
HINTS = ["Tab to the next. Enter, then click on the plan. Esc cancels.",
         "Click the start, then each corner. Type a length to go that far. Shift keeps it square. Esc ends.",
         "Click the place on a wall.", "Click where it stands."]
# K7: the card's box at 2560 by 1440 (the window 1600 by 960, the first step) on the programs of before (built from 1fdd332), taken in the
# red run of 2026-12-07 (x, y, w, h in dots; kept outside the repository with its maps). Fixture's is 862 wide (call 290, point 4: its size field
# 120 units, 24 more than the 838 of before). Wall's and Door's are the mended card's with "Priced as" (call 406: the card is wider by the part
# call 378 put on it; before it they were 794 by 56 and 785 by 54).
BEFORE = {"Wall": (16.0, 816.0, 980.0, 56.0), "Door": (16.0, 816.0, 980.0, 56.0), "Fixture": (16.0, 818.0, 862.0, 54.0)}
# The tools whose card says "Priced as" (call 378), of the three taken in hand here.
PRICED = ("Wall", "Door")
lines = []
def line(name, what, ok, seen): lines.append((name, ok)); print(f"LINE {name} {'PASS' if ok else 'FAIL'}: {what}: {seen}")
def nearest(m, words, near, size=None, colour=None):
    rows = [t for t in m["types"] if t[3] == words and (size is None or t[0] == size) and (colour is None or (t[1] == colour) == (colour == ACCENT))]
    if not rows: return None
    cx, cy = near[0] + near[2] / 2, near[1] + near[3] / 2
    return min(rows, key=lambda t: (t[2][0] + t[2][2] / 2 - cx) ** 2 + (t[2][1] + t[2][3] / 2 - cy) ** 2)
cards = {}
for S, s, size, step_row in (("F", "f", "1024 696", "3 1.50 3"), ("T", "t", "1024 696", "2 1.30 2"), ("S", "s", "720 520", "0 1.00 0"), ("W", "w", "1600 960", "0 1.00 0")):
    line(f"{s}0", f"the window is {size}, the lettering {step_row}, the plan at rest", got(f"{S} WINDOW") == size and got(f"{S} ROW") == step_row and got(f"{S} PLAN") == "at rest",
         f"window {got(S + ' WINDOW')}; row {got(S + ' ROW')}; plan {got(S + ' PLAN')}")
    for tool in ("Wall", "Door", "Fixture"):
        n = f"{s}-{tool}"
        m0 = load(os.path.join(out, s, f"m-{S}-{tool}-0.txt")); m = load(os.path.join(out, s, f"m-{S}-{tool}.txt"))
        if not m or not m0 or not m["win"] or got(f"{S} IN HAND {tool}") != tool:
            line(n, f"{tool} in hand", False, f"in hand: {got(S + ' IN HAND ' + tool)}; maps kept: {bool(m0)} {bool(m)}"); continue
        k = m["step"] or 1.0; w = m["win"]
        name = nearest(m, tool, (w[0] + w[2] / 2, w[1] + w[3], 0, 0), 13.0, ACCENT)
        card = smallest([f for f in m["floats"] if name and holds(f, name[2])])
        if s == "w": cards[tool] = card
        if tool == "Fixture":
            # K8 (call 290): the example in the field "Size L x W x H, ft" is whole: its lettering no wider than the field's room, 106 units (the
            # field's box less 6 units of padding and 1 of edge a side). On the programs of before the room is 82.
            field = m["rect"].get("Size L x W x H, ft field")
            ex = [t for t in m["types"] if t[3] == "like 2 x 1.5 x 3"]
            ex = min(ex, key=lambda t: (t[2][0] - field[0]) ** 2 + (t[2][1] - field[1]) ** 2) if ex and field else None
            room = None if field is None else field[2] / k - 14.0
            wide = None if ex is None else ex[2][2] / k
            line(f"{n}-K8", "the example in Size L x W x H, ft whole: its lettering no wider than the field's room, 106 units",
                 room is not None and wide is not None and abs(room - 106.0) <= 0.5 and wide <= room + 0.05,
                 f"the example {'not on the map' if wide is None else f'{wide:.1f}'} units; the field's room {'not on the map' if room is None else f'{room:.1f}'} units")
        if s == "w":
            b = BEFORE.get(tool)
            if b is None:
                line(f"{n}-K7", "the card's box within 2 dots of the programs of before", False, f"no box of before written in the script; this card {box(card)}")
            else:
                # Call 288: left, top and height as before; the width as before, or narrower with the card ending 14 units and its edge after its last lettering.
                last = max((t[2][0] + t[2][2] for t in m["types"] if card and inside(card, t[2])), default=None)
                after = None if last is None or card is None else card[0] + card[2] - last
                ok = card is not None and all(abs(card[i] - b[i]) <= 2.0 for i in (0, 1, 3)) and (abs(card[2] - b[2]) <= 2.0 or (card[2] < b[2] and after is not None and abs(after - (14.0 * k + 1.0)) <= 2.0))
                line(f"{n}-K7", "the card's left, top and height within 2 dots of the programs of before; its width as before, or narrower and ending 15 dots after its last lettering", ok, f"now {box(card)}; before {box(b)}; after its last lettering {after}")
            continue
        inner = (w[0] + 16 * k, w[1] + 16 * k, w[2] - 32 * k, w[3] - 32 * k)
        line(f"{n}-K1", "the card's box whole inside the window less 16 units a side", card is not None and inside(inner, card), f"card {box(card)}; room {box(inner)}")
        if card is None:
            continue
        want = [(tool, 13.0, ACCENT)] + [(l, None, None) for l in LABELS[tool]]
        bad = []
        for words, sz, col in want:
            t = nearest(m, words, card, sz, col)
            if t is None: bad.append(f"{words}: not on the window")
            elif not inside(card, t[2]): bad.append(f"{words}: {box(t[2])}")
        hint = None
        for h in HINTS:
            t = nearest(m, h, card, 13.0)
            if t and t[1] != ACCENT: hint = t; break
        if hint is None: bad.append("the hint: not on the window")
        elif not inside(card, hint[2]): bad.append(f"the hint: {box(hint[2])}")
        line(f"{n}-K2", "the name, every label, Wall's buttons and the hint whole inside the card", not bad, "; ".join(bad) or "all whole")
        if hint is None:
            line(f"{n}-K3", "the hint there, at least 240 units wide or on one line", False, "no hint")
        else:
            hb = hint[2]; one = hb[3] / k < 16.2 * 1.5
            line(f"{n}-K3", "the hint there, at least 240 units wide or on one line", hb[2] / k >= 240 - 0.05 or one,
                 f"{hb[2] / k:.1f} by {hb[3] / k:.1f} units ({'one line' if one else 'more than one line'}): {hint[3]}")
        # K4: a card that says "Priced as" is no taller than 140 units (call 406: a line of parts, a line for "Priced as", two lines of hint).
        tall = 140 if tool in PRICED else 100
        line(f"{n}-K4", f"the card no taller than {tall} units", card[3] / k <= tall + 0.05, f"{card[3]:.1f} dots, {card[3] / k:.1f} units")
        if tool in PRICED:
            # K9 (call 406): "Priced as" whole, as a part is: its label and its box whole inside the card, the box 230 units wide, what it reads in it.
            bad = []
            pb = m["rect"].get("Priced as")
            pl = nearest(m, "Priced as", card, 11.0)
            if pl is None: bad.append("its label: not on the window")
            elif not inside(card, pl[2]): bad.append(f"its label: {box(pl[2])}")
            if pb is None: bad.append("its box: not on the map")
            else:
                if not inside(card, pb): bad.append(f"its box: {box(pb)}")
                if abs(pb[2] / k - 230.0) > 0.5: bad.append(f"its box {pb[2] / k:.1f} units wide, not 230")
                reads = [t for t in m["types"] if t[3] and t[3] != "Priced as" and holds(pb, t[2])]
                if not reads: bad.append("what it reads: nothing in its box")
            line(f"{n}-K9", "Priced as whole: its label and its box inside the card, the box 230 units wide, what it reads in it", not bad,
                 "; ".join(bad) or f"box {box(pb)}; reads {', '.join(t[3] for t in reads)}")
        d0, d = dock_of(m0), dock_of(m)
        ok = d0 is not None and d is not None and abs(d0[0] - d[0]) <= 0.5 and abs(d0[1] - d[1]) <= 0.5 and abs(d0[3] - d[3]) <= 0.5
        line(f"{n}-K5", "the dock's left, top and height as before the tool was taken", ok, f"before {box(d0)}; in hand {box(d)}")
        bad = crossed(m)
        line(f"{n}-K6", "no box over another", not bad, f"{len(m['floats'])} boxes; " + ("; ".join(bad) or "none over another"))
# Contract 498S, point 2 (cardw.md, P1 to P4): the panel in hand folds before it covers the model.
def panel(m):   # the cards of the tool in hand: the Cabinets card and the card its name stands in; from the top of the first to the foot of the last
    w = m["win"]; name = nearest(m, "Cabinets", (w[0] + w[2] / 2, w[1] + w[3], 0, 0), 13.0, ACCENT)
    card = smallest([f for f in m["floats"] if name and holds(f, name[2])])
    if card is None: return None, None
    lists = [f for f in m["floats"] if f[1] + f[3] <= card[1] and card[1] - f[1] - f[3] <= 9 * (m["step"] or 1.0) and any(t[3] == "Boxes" and holds(f, t[2]) for t in m["types"])]
    top = min([card[1]] + [f[1] for f in lists])
    return card, (card[1] + card[3] - top, bool(lists))
for s, size in (("c", "1024 720"), ("d", "720 520")):
    S = s.upper(); ms = [load(os.path.join(out, s, f"m-{S}-{i}.txt")) for i in range(4)]
    ways = []
    p1 = os.path.join(out, s, f"m-{S}-1.txt")
    if os.path.exists(p1): ways = [tuple(l.rstrip("\n").split("\t")[1:3]) for l in open(p1) if l.startswith("way\t")]
    if got(f"{S} WINDOW") != size or not ms[0] or not ms[1]: line(f"{s}-Cabinets", f"Cabinets in hand at {size}", False, f"window {got(S + ' WINDOW')}"); continue
    card, tall = panel(ms[1]); third = ms[1]["win"][3] / 3
    line(f"{s}-Cabinets-P1", f"the panel in hand no taller than a third of the window ({third:.0f})", card is not None and tall[0] <= third, f"{'none' if tall is None else f'{tall[0]:.0f}'} tall, {'with' if tall and tall[1] else 'without'} its lists; card {box(card)}")
    folds = "Tool more" in ms[1]["rect"]
    hint = card and next((t for t in ms[1]["types"] if t[0] == 13.0 and t[1] != ACCENT and len(t[3]) > 40 and holds(card, t[2])), None)
    line(f"{s}-Cabinets-P2", "its name and its hint whole in its card", bool(card and hint and inside(card, hint[2])), "none" if not hint else hint[3])
    d0, d1 = dock_of(ms[0]), dock_of(ms[1])
    line(f"{s}-Cabinets-P4", "the dock's left, top and height as before", d0 is not None and d1 is not None and all(abs(d0[i] - d1[i]) <= 0.5 for i in (0, 1, 3)), f"before {box(d0)}; in hand {box(d1)}")
    if folds:
        way = ("Countertop", "Tool more") in ways
        opened = ms[2] and panel(ms[2]); again = ms[3] and panel(ms[3])
        ok = way and "Countertop" not in ms[1]["rect"] and opened and opened[1] and opened[1][1] and opened[1][0] > third and "Countertop" in ms[2]["rect"] and again and again[1] and abs(again[1][0] - tall[0]) <= 1
        line(f"{s}-Cabinets-P3", "folded, what it folds has its way through More; More opens it, over a third; pressed again it folds", bool(ok), f"way {way}; opened {opened and opened[1]}; again {again and again[1]}")
    else:
        line(f"{s}-Cabinets-P3", "there is room for all it has: it stands open, with no More", bool(tall and tall[1] and tall[0] <= third and "Countertop" in ms[1]["rect"]), f"{tall}")
print("K7 BOXES: " + "; ".join(f"{t} {box(cards.get(t))}" for t in ("Wall", "Door", "Fixture")))
for s in "ftswcd":
    if f"END: session {s} reached its end" not in log: line(f"{s}-end", f"session {s} reached its end", False, "it did not")
red = [n for n, ok in lines if not ok]
print(f"lines: {len(lines)}, red: {', '.join(red) or 'none'}")
sys.exit(1 if red else 0)
PY
# (Call 473 point 3, contract 472S: the tool's card does not stand on the house on the plan, where the person would draw. The sample house is 40 ft
# by 28 ft from the job's zero; 0.4 ft over for the walls' faces.)
for s in f s t w; do
  for tool in Wall Door Fixture; do python3 demos/onscreen.py "$OUT/$s/m-${s^^}-$tool.txt" --off-plan -0.4 -0.4 40.4 28.4 "Tab to the next"; done
done
echo "PASS: the card of the tool in hand is whole at every window (demos/cardw.md, every line)"
