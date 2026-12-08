#!/usr/bin/env bash
# Lettering no larger than the window has room for (call 283, piece L; demos/lettersw.md, which is the standard and has the figures by hand).
# Four sessions, each on a screen of its own size: a (720 by 520), b (1020 by 708), c (1019 by 708), d (1366 by 768, the window then made
# 900 by 600 and back). Every line of the check is printed (LINE a1 PASS ...); the script fails at its end if any line is red, so that the
# red proof on the programs of before reads line by line.
# Run from plumbline/ through tools/window-run.sh:  [PLUMBLINE_BIN=<folder>] demos/lettersw.sh [pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet; fi
P="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline"; APP="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline-app"
OUT="${1:-$PWD/demos/captured/letters}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/house.json"; "$P" sixteen "$J" >/dev/null

# What every session has beside the kit: the map's lettering row, what was said, a press waited for.
cat > "$T/kit.sh" <<'KIT'
NOROOM="No room for larger lettering in a window this size. Make the window larger first."
SHOWN="Lettering shown smaller to fit this window. It comes back when the window is larger."
win() { xdotool search --name 'BuildOS: model' | head -1; }
row() { grep $'^lettering\t' "$PLUMBLINE_MAP" 2>/dev/null | head -1 | cut -f2- | tr '\t' ' '; }
lines() { if [ -f "$PLUMBLINE_MAP.said" ]; then wc -l < "$PLUMBLINE_MAP.said"; else echo 0; fi; }
said_count() { grep -cxF -- "$1" "$PLUMBLINE_MAP.said" 2>/dev/null || true; }
last_said() { tail -1 "$PLUMBLINE_MAP.said" 2>/dev/null || true; }
window_size() { awk -F'\t' '$1=="window" && $2=="model" {print $5, $6}' "$PLUMBLINE_MAP"; }
keep_map() { cp "$PLUMBLINE_MAP" "$OUT/m-$1.txt"; }
# Until the map's row reads the step shown wanted (a step is a redraw of everything, and slow).
wait_row() { local n=0; while [ "$n" -lt 60 ] && [ "$(row | cut -d' ' -f1)" != "$1" ]; do sleep 3; n=$((n + 1)); done; drawn_for 4 6; }
# Until something more has been said than the count given (a press that changes nothing still says so).
wait_said() { local n=0; while [ "$n" -lt 30 ] && [ "$(lines)" -le "$1" ]; do sleep 2; n=$((n + 1)); done; drawn_for 4 6; }
# A control of the lettering pressed as a person presses it, the model window raised first.
press() { xdotool windowraise "$(win)"; drawn_for 2 1; on "$1"; }
larger_to() { press "Larger lettering"; wait_row "$1"; }
# The job's menu shut (Escape, while its lettering controls are in view).
shut_menu() { local n=0; while [ -n "$(where model 'Smaller lettering')" ] && [ "$n" -lt 3 ]; do esc; n=$((n + 1)); done; }
# The model window made a size, and waited for until the program says it is that size.
resize_to() {
  xdotool windowsize "$(win)" "$1" "$2"
  local n=0; while [ "$n" -lt 40 ] && [ "$(window_size)" != "$1 $2" ]; do sleep 3; n=$((n + 1)); done
  sleep 6; drawn_for 4 6
}
KIT

session_at() {   # $1 name, $2 screen WxH; the steps are in $T/steps-$1.sh
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="$J"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png "\$OUT"/m-*.txt "\$OUT"/said.txt
. "$PWD/demos/window.sh"
. "$T/kit.sh"
. "$T/steps-$1.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 1500 xvfb-run -a -s "-screen 0 ${2}x24" "$T/session-$1.sh" || true
  cp "$T/map.txt.said" "$OUT/$1/said.txt" 2>/dev/null || true
  [ ! -s "$T/missing.txt" ] || { echo "MISSING ($1):"; head -8 "$T/missing.txt"; }
  if grep -q "panicked" "$T/app.log" 2>/dev/null; then echo "PANIC ($1):"; grep -A3 panicked "$T/app.log" | head; fi
  [ -e "$T/end-$1" ] && echo "END: session $1 reached its end" || echo "END: session $1 did not reach its end"
}

# Session a: a screen of 720 by 520, the least window. Larger has no room; at rest the boxes stand apart; Wall can be taken in hand.
cat > "$T/steps-a.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-a.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$JOB"
park
echo "A WINDOW: $(window_size)"
echo "A1 ROW: $(row)"
b="$(lines)"; press "Larger lettering"; wait_said "$b"; sleep 6; drawn_for 4 4; park
echo "A2 ROW: $(row)"
echo "A2 NOROOM: $(said_count "$NOROOM")"
echo "A2 LARGER: $(said_count 'Lettering set one step larger.')"
# Two presses more (the red proof's three): on the programs of before they take the lettering to the third step.
for i in 1 2; do b="$(lines)"; press "Larger lettering"; wait_said "$b"; sleep 6; drawn_for 4 4; done
echo "A3 ROW AFTER THREE PRESSES: $(row)"
shut_menu
focus; strike t 4; view_rest; park; drawn_for 4 4
echo "A3 PLAN: $(awk -F'\t' '$1=="plan" {print "at rest"}' "$PLUMBLINE_MAP" | head -1)"
keep_map a3; shot
on "Wall"; drawn_for 4 4; park
awk -F'\t' '$1=="type" && $2=="model" && $3=="13" && $4=="1A44C2" && $NF=="Wall" {print "A4 IN HAND: " $NF}' "$PLUMBLINE_MAP" | head -1
keep_map a4; shot
esc; park
b="$(lines)"; press "Smaller lettering"; wait_said "$b"; park
echo "A5 ROW: $(row)"
echo "A5 SAID: $(last_said)"
close_window
STEPS

# Session b: a screen of 1020 by 708 (the window 1020 by 636): every step has room.
cat > "$T/steps-b.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-b.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$JOB"
park
echo "B WINDOW: $(window_size)"
for i in 1 2 3; do larger_to "$i"; echo "B1 ROW $i: $(row)"; done
b="$(lines)"; press "Larger lettering"; wait_said "$b"; sleep 6
echo "B1 ROW 4: $(row)"
echo "B1 SAID 4: $(last_said)"
echo "B1 NOROOM: $(said_count "$NOROOM")"
shut_menu
focus; strike t 4; view_rest
on "Level foundation"; drawn_for 4 4
# At rest: the Levels list shut, and the level the press selected let go (Escape shuts a list first, then lets go what is selected).
[ -z "$(where model 'Level foundation')" ] || esc
# (the level's own panel, with "Where it came from" on it, stands while the level is selected)
[ -z "$(where model 'Where it came from')" ] || esc
view_rest; park; drawn_for 4 4
echo "B2 LEVEL: $(awk -F'\t' '$1=="type" && $2=="model" && $NF=="foundation" {print $NF}' "$PLUMBLINE_MAP" | head -1)"
keep_map b2; shot
on "More tools"; drawn_for 4 6; park
keep_map b3; shot
on "Wall"; drawn_for 4 4; park
awk -F'\t' '$1=="type" && $2=="model" && $3=="13" && $4=="1A44C2" && $NF=="Wall" {print "B3 IN HAND: " $NF}' "$PLUMBLINE_MAP" | head -1
esc; park
on "All items"; drawn_for 4 6; park
awk -F'\t' '$1=="type" && $2=="model" && $NF=="Tool chest" {print "B3 ITEMS: " $NF}' "$PLUMBLINE_MAP" | head -1
keep_map b3items; shot
close_window
STEPS

# Session c: a screen of 1019 by 708 (the window 1019 by 636): the third step has room, the fourth not by a third of a unit.
cat > "$T/steps-c.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-c.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$JOB"
park
echo "C WINDOW: $(window_size)"
larger_to 1; larger_to 2
echo "C ROW 2: $(row)"
b="$(lines)"; press "Larger lettering"; wait_said "$b"; sleep 6; drawn_for 4 4
echo "C1 ROW: $(row)"
echo "C1 NOROOM: $(said_count "$NOROOM")"
close_window
STEPS

# Session d: the window made smaller than its lettering has room for, and back.
cat > "$T/steps-d.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-d.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$JOB"
park
echo "D WINDOW: $(window_size)"
larger_to 1; larger_to 2; larger_to 3
echo "D0 ROW: $(row)"
shut_menu; park
resize_to 900 600; park; drawn_for 4 4
echo "D1 WINDOW: $(window_size)"
echo "D1 ROW: $(row)"
echo "D1 SHOWN: $(said_count "$SHOWN")"
keep_map d1; shot
b="$(lines)"
resize_to 1366 696; park; drawn_for 4 4
echo "D2 WINDOW: $(window_size)"
echo "D2 ROW: $(row)"
echo "D2 NEW: $(( $(lines) - b ))"
close_window
STEPS

echo "---- session a (720 by 520)"; session_at a 720x520 | tee "$T/a.log"
echo "---- session b (1020 by 708)"; session_at b 1020x708 | tee "$T/b.log"
echo "---- session c (1019 by 708)"; session_at c 1019x708 | tee "$T/c.log"
echo "---- session d (1366 by 768, made 900 by 600 and back)"; session_at d 1366x768 | tee "$T/d.log"
cat "$T/a.log" "$T/b.log" "$T/c.log" "$T/d.log" > "$OUT/sessions.log"

# What is asserted, line by line of demos/lettersw.md (the lines above are the evidence).
python3 -I - "$OUT" <<'PY'
import os, sys
out = sys.argv[1]
log = open(os.path.join(out, "sessions.log")).read().splitlines()
def got(key):
    for l in log:
        if l.startswith(key + ": "): return l[len(key) + 2:].strip()
    return None
def load(path):
    m = {"win": None, "floats": [], "rect": {}}
    if not os.path.exists(path): return None
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        if f[0] == "window" and f[1] == "model": m["win"] = tuple(float(v) for v in f[2:6])
        elif f[0] == "float": m["floats"].append(tuple(float(v) for v in f[2:6]))
        elif f[0] == "rect" and f[1] == "model": m["rect"][f[2]] = tuple(float(v) for v in f[3:7])
    return m
def holds(b, r):   # the float b holds the middle of the box r
    return b[0] - 0.5 <= r[0] + r[2] / 2 <= b[0] + b[2] + 0.5 and b[1] - 0.5 <= r[1] + r[3] / 2 <= b[1] + b[3] + 0.5
def named(m, names, but=None):   # the float that holds the first of these controls found (not the box `but`)
    for n in names:
        r = m["rect"].get(n)
        if r:
            for f in m["floats"]:
                if holds(f, r) and f != but: return f
    return None
def whole(m, f): w = m["win"]; return f[0] >= w[0] - 0.5 and f[1] >= w[1] - 0.5 and f[0] + f[2] <= w[0] + w[2] + 0.5 and f[1] + f[3] <= w[1] + w[3] + 0.5
def crossed(m):
    fs, bad = m["floats"], []
    for i in range(len(fs)):
        for j in range(i + 1, len(fs)):
            a, b = fs[i], fs[j]
            w = min(a[0] + a[2], b[0] + b[2]) - max(a[0], b[0]); h = min(a[1] + a[3], b[1] + b[3]) - max(a[1], b[1])
            if w > 0.005 and h > 0.005: bad.append(f"{a[0]:.0f},{a[1]:.0f} {a[2]:.0f}x{a[3]:.0f} and {b[0]:.0f},{b[1]:.0f} {b[2]:.0f}x{b[3]:.0f} by {w:.0f}x{h:.0f}")
    return bad
lines = []
def line(name, what, ok, seen): lines.append((name, ok)); print(f"LINE {name} {'PASS' if ok else 'FAIL'}: {what}: {seen}")
def rest(name, m, tag):
    if not m: line(name, tag, False, "no map kept"); return
    dock = named(m, ("Wall", "More tools", "Move")); cluster = named(m, ("Levels", "Layers"), dock)
    bad = crossed(m); out_ = [f for f in m["floats"] if not whole(m, f)]
    seen = f"{len(m['floats'])} boxes; dock {dock and tuple(round(v) for v in dock)}; cluster {cluster and tuple(round(v) for v in cluster)}; over each other: {'; '.join(bad) or 'none'}; not whole in the window: {len(out_)}"
    return dock, cluster, bad, out_, seen

line("a1", "as opened at 720 by 520, the row reads 0 1.00 0", got("A1 ROW") == "0 1.00 0", got("A1 ROW"))
line("a2", "Larger: still 0 1.00 0, 'No room' said once, 'set one step larger' never",
     got("A2 ROW") == "0 1.00 0" and got("A2 NOROOM") == "1" and got("A2 LARGER") == "0", f"{got('A2 ROW')}; no room said {got('A2 NOROOM')}; larger said {got('A2 LARGER')}")
m = load(os.path.join(out, "a", "m-a3.txt"))
r = rest("a3", m, "at rest in Plan")
if r:
    dock, cluster, bad, out_, seen = r
    line("a3", "at rest in Plan, after three presses of Larger: dock and cluster apart, no box over another, each whole in 720 by 520",
         got("A3 PLAN") == "at rest" and dock is not None and cluster is not None and not bad and not out_, f"row {got('A3 ROW AFTER THREE PRESSES')}; plan {got('A3 PLAN')}; {seen}")
line("a4", "Wall in hand (its name at 13 in 1A44C2)", got("A4 IN HAND") == "Wall", got("A4 IN HAND"))
line("a5", "Smaller: still 0 1.00 0, 'The lettering is as small as it goes.'",
     got("A5 ROW") == "0 1.00 0" and got("A5 SAID") == "The lettering is as small as it goes.", f"{got('A5 ROW')}; said {got('A5 SAID')}")
line("b0", "the window is 1020 by 636", got("B WINDOW") == "1020 636", got("B WINDOW"))
b1 = [got(f"B1 ROW {i}") for i in (1, 2, 3, 4)]
line("b1", "Larger three times: 1 1.15 1, 2 1.30 2, 3 1.50 3; a fourth: 3 1.50 3 and 'as large as it goes'; 'No room' never",
     b1 == ["1 1.15 1", "2 1.30 2", "3 1.50 3", "3 1.50 3"] and got("B1 SAID 4") == "The lettering is as large as it goes." and got("B1 NOROOM") == "0", f"{b1}; said {got('B1 SAID 4')}; no room said {got('B1 NOROOM')}")
m = load(os.path.join(out, "b", "m-b2.txt"))
r = rest("b2", m, "at rest in Plan on foundation")
if r:
    dock, cluster, bad, out_, seen = r
    gap = (cluster[0] - (dock[0] + dock[2])) if dock and cluster else None
    line("b2", "at rest in Plan on foundation: the cluster 18 dots or more right of the dock, no box over another, each whole in 1020 by 636",
         got("B2 LEVEL") == "foundation" and gap is not None and gap >= 18 and not bad and not out_, f"level {got('B2 LEVEL')}; gap {gap if gap is None else round(gap, 1)} dots; {seen}")
m = load(os.path.join(out, "b", "m-b3.txt"))
if m and m["win"]:
    wall = m["rect"].get("Wall"); dock = named(m, ("More tools", "Move"))
    lst = None
    if wall:
        for f in m["floats"]:
            if holds(f, wall) and f != dock: lst = f
    ok = lst is not None and whole(m, lst) and lst[1] >= m["win"][1] + 24
    line("b3", "the dock's list open: whole in the window, its top 24 dots or lower, Wall inside it; Wall in hand; All items opens the tool chest",
         ok and got("B3 IN HAND") == "Wall" and got("B3 ITEMS") == "Tool chest",
         f"list {lst and tuple(round(v) for v in lst)} (top {lst and round(lst[1] - m['win'][1], 1)} dots below the window's top); Wall {wall}; in hand {got('B3 IN HAND')}; items {got('B3 ITEMS')}")
else:
    line("b3", "the dock's list open", False, "no map kept")
line("c0", "the window is 1019 by 636", got("C WINDOW") == "1019 636", got("C WINDOW"))
line("c1", "Larger twice: 2 1.30 2; a third: still 2 1.30 2, 'No room' said",
     got("C ROW 2") == "2 1.30 2" and got("C1 ROW") == "2 1.30 2" and got("C1 NOROOM") == "1", f"{got('C ROW 2')}, then {got('C1 ROW')}; no room said {got('C1 NOROOM')}")
line("d0", "at 1366 by 696, Larger three times: 3 1.50 3", got("D WINDOW") == "1366 696" and got("D0 ROW") == "3 1.50 3", f"window {got('D WINDOW')}; {got('D0 ROW')}")
line("d1", "the window made 900 by 600: 2 1.30 3, 'Lettering shown smaller to fit this window. It comes back when the window is larger.' said once",
     got("D1 WINDOW") == "900 600" and got("D1 ROW") == "2 1.30 3" and got("D1 SHOWN") == "1", f"window {got('D1 WINDOW')}; {got('D1 ROW')}; said {got('D1 SHOWN')}")
line("d2", "made 1366 by 696 again: 3 1.50 3, nothing more said", got("D2 WINDOW") == "1366 696" and got("D2 ROW") == "3 1.50 3" and got("D2 NEW") == "0",
     f"window {got('D2 WINDOW')}; {got('D2 ROW')}; said since {got('D2 NEW')}")
for s in "abcd":
    if f"END: session {s} reached its end" not in log: line(f"{s}-end", f"session {s} reached its end", False, "it did not")
red = [n for n, ok in lines if not ok]
print(f"lines: {len(lines)}, red: {', '.join(red) or 'none'}")
sys.exit(1 if red else 0)
PY
echo "PASS: the lettering shown is never larger than the window has room for (demos/lettersw.md, every line)"
