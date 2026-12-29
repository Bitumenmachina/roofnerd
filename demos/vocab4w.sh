#!/usr/bin/env bash
# The estimate window in the trade's words, piece a: VIF and cost impact (call 299, contract 299V4a; demos/vocab4w.md, which is the standard);
# piece d: line items, the Recap and an empty value's word (contract 299V4d): the Estimate and Budget tabs of the house turned to their foot a
# map at a time, the sheet window at its smallest, and a second session, job u, a new job with one wall drawn and one line item added by hand,
# priced, then a lavatory given Bought and set (a line item made of a material: Quotes) and Div 7 typed on two line items (d10, d11).
# piece f: what eight seats found on the Estimate tab (contract 299V4f, call 332): job u's Line items and its panel read at d11, then a copy of
# job u given three suppliers by a price list imported in the window and its lavatory a material (session q: Quotes, f10); and job f, the
# made-up whole house with two furnishings set down and a porch roof added by the command line, nothing priced on them (session f: f6, f7).
# One session, the made-up whole house at 1600 by 960, the text at its first size: the house opened (the price's caption, the next-step line, the
# price in both windows), the VIF list tab opened by a click, Getting started opened, and the price's caption clicked to open the list from the
# Estimate tab. The map is kept at each step. Every line of the check is printed (LINE a1 PASS ...); the script fails at its end if any line is red,
# so that the red proof on the programs of before reads line by line.
# Run from the root through tools/window-run.sh:  [BUILDOS_BIN=<folder>] demos/vocab4w.sh [pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/vocab4}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
H="$T/house.json"; "$P" sixteen "$H" >/dev/null
"$P" vif "$H" > "$OUT/vif.txt"

cat > "$T/kit.sh" <<'KIT'
win() { xdotool search --name 'BuildOS: model' | head -1; }
lines() { if [ -f "$BUILDOS_MAP.said" ]; then wc -l < "$BUILDOS_MAP.said"; else echo 0; fi; }
keep_map() { sleep 2; cp "$BUILDOS_MAP" "$OUT/m-$1.txt"; }
press() { xdotool windowraise "$(win)"; drawn_for 2 1; on "$1"; }
# A sheet put away with Escape, and waited on until its name is gone from the map (at most three presses).
shut() { local n=0; while [ -n "$(where model "$1")" ] && [ "$n" -lt 3 ]; do esc; n=$((n + 1)); done; park; }
# The middle of the sheet window, as the map has it (window, sheet, x, y, w, h): the wheel is turned there, at any size of the window
# (at its smallest, 880 by 420, a point at 600 down is below it).
over_sheet() { awk -F'\t' '$1=="window" && $2=="sheet" {printf "%d %d", $3 + $5 / 2, $4 + $6 / 2; f=1} END {if (!f) printf "2000 600"}' "$BUILDOS_MAP" 2>/dev/null; }
# Piece d. The sheet turned down by the wheel, $3 notches a turn (four if not given), a map kept after each, until two turns read alike (its foot) or $2
# turns. A turn must move less than the sheet shows at once: four (about 384 px on this renderer) is less at the opening size, not at the
# smallest (880 by 420, about 310 px shown), where two are turned (about 192 px).
scroll_keep() {
  local i=1 last="" now
  while [ "$i" -le "$2" ]; do
    xdotool mousemove $(over_sheet); drawn_for 1 0.5; xdotool click --repeat "${3:-4}" --delay 60 5; drawn_for 2 2; sleep 1
    now="$(grep -P '^text\tsheet\t' "$BUILDOS_MAP" | md5sum)"; keep_map "$1-$(printf %02d "$i")"
    [ "$now" = "$last" ] && break
    last="$now"; i=$((i + 1))
  done
  echo "$1: the foot after $i turns of the wheel"
}
# The name of a control of the sheet that begins with $1, as the map has it (on screen or not).
named_like() { awk -F'\t' -v n="$1" '$1=="sheet" && index($2, n) == 1 {print $2}' "$BUILDOS_MAP" 2>/dev/null | head -1; }
# The sheet turned down until a control whose name begins with $1 is on screen.
down_to() { local n=0; while [ -z "$(named_like "$1")" ] && [ "$n" -lt 60 ]; do xdotool mousemove $(over_sheet); drawn_for 1 0.5; xdotool click --repeat 4 --delay 60 5; drawn_for 2 2; n=$((n + 1)); done; sleep 2; }
# The sheet window at its smallest (screen.rs, SHEET_LEAST: 880 by 420).
smallest() { xdotool windowsize "$(xdotool search --name 'BuildOS: sheet' | head -1)" 880 420; sleep 10; drawn_for 3 3; park; }
KIT

cat > "$T/steps-h.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-h.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park
# The house opened, on the Estimate tab: the price's caption and the next-step line (a1, a2), the price in both windows (a7).
drawn_for 4 6; park; drawn_for 2 2
keep_map rest; shot
# The tab, clicked (a3, a4).
if [ -n "$(where sheet 'VIF list')" ]; then sheet "VIF list"; else sheet "Verify in field"; fi
sleep 4; park; drawn_for 2 2
keep_map list; shot
# Getting started, from the job's menu (a5): the next-step line above the menu has the same name and stands first on the map.
press "Job menu"; drawn_for 4 4; park
if [ -n "$(where model 'Getting started #2')" ]; then press "Getting started #2"; else press "Getting started"; fi
drawn_for 4 4; park; drawn_for 2 2
keep_map steps; shot
shut "Getting started sheet"
# The price's caption, clicked from the Estimate tab: it opens the list too (a3).
sheet "Estimate"; sleep 4; park; drawn_for 2 2
if [ -n "$(where model 'VIF')" ]; then press "VIF"; else press "To verify"; fi
sleep 4; park; drawn_for 2 2
keep_map caption
# Piece e: the Clashes tab from its top to its foot, a map at each turn of the wheel (e1 to e6): the model window's Layers list is on the same maps.
sheet "Clashes"; sleep 4; park; drawn_for 2 2
keep_map e-cl-00; shot; echo "picture 03: the Clashes tab at its top"
scroll_keep e-cl 200
# e6: the Layers list, opened from the model window, with the Clashes tab open: its Clashes switch and the two counts under it.
press "Layers"; drawn_for 4 4; park; drawn_for 2 2
keep_map e-lay; shot; echo "picture 03b: the Layers list, the Clashes switch and its counts"
shut "Layers sheet"
# Piece d: the Estimate tab from its top to its foot, a map at each turn of the wheel (d1 to d5); the Budget tab the same way (d5).
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map d-est-00; shot; echo "picture 04: the Estimate tab at its top, the window as it opened"
scroll_keep d-est 200
sheet "Budget"; sleep 4; park; drawn_for 2 2
keep_map d-bud-00
scroll_keep d-bud 60
# The smallest sheet window, the Estimate tab at its top (point 13 of contract 299V4d).
smallest; sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map d-small; shot; echo "picture 05: the Estimate tab at its top, the sheet window at its smallest"
close_window
STEPS

cat > "$T/steps-u.sh" <<'STEPS'
# Piece d, job u: a new job; one wall 20 ft by 9 ft drawn in the window and one line item added to it by hand, no unit cost (d6 to d8).
# A new, empty job offers no Estimate tab (sheet.rs offers a tab with nothing under it only while it is the one open): d9 is read at the end,
# the Estimate tab open and the line item undone.
export BUILDOS_SETTINGS="$T/settings-u.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park; drawn_for 4 6
keep_map empty; shot; echo "picture 01: a new job, empty"
xdotool key t; drawn_for 3 4
on "Add level"; sleep 2; typed "Ground, 0 ft, 9 ft"
tool "Wall" "6 in, 9 ft"
on "Centerline"; sleep 3                 # the figures here are on the walls' center lines (call 487)
at -10 0
len $(plan_px 10 0) "20 ft"
esc; esc
at 0 0
# (The programs of before this piece name the button "Add cost line": the red proof reads d6 to d8 on their words, not on a click that missed.)
if [ -n "$(where model 'Add cost line')$(away 'Add cost line')$(way_of 'Add cost line')" ]; then on "Add cost line"; else on "Add line item"; fi; sleep 3
xdotool type --delay 250 "Housewrap"; drawn_for 3 1
on "Priced by face area"; sleep 3
xdotool type --delay 250 "material"; drawn_for 3 1
xdotool key Return; drawn_for 3 5
focus; park
xdotool key F2; drawn_for 3 3
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map recap; shot; echo "picture 02: the Recap with one line item not priced"
down_to "Unit cost of Housewrap on "
keep_map line; shot; echo "picture 03: the line item, its unit cost and its total"
# Point 13: the line priced by hand, $2.10/SF, so that the Recap and the Budget carry dollars Assumed; at the opening size, then the smallest.
sheet "$(named_like 'Unit cost of Housewrap on ')"; sleep 2
xdotool type --delay 300 "2.10"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
focus; park
sheet "Budget"; sleep 4; park; drawn_for 2 2
keep_map priced-bud; shot; echo "picture 04: the Budget tab, the line priced"
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map priced; shot; echo "picture 05: the Recap, the line priced"
# d10, d11 (call 321): a lavatory set down 4 ft north of the wall and given "Bought and set" from the sample assemblies, so that a line item made
# of a material stands (library/sixteen-divisions.csv: "The item itself", Material, 1 EA, no division, no unit cost; "Set in place", Labor,
# Div 11, no rate). Div 7 typed on Housewrap and on The item itself in Line items. By hand: Div 7 then holds Housewrap, 180 SF x $2.10/SF =
# $378.00 Assumed (priced), and The item itself, no unit cost (not priced): "1 priced, 1 not"; Div 11 holds Set in place: "1 not priced".
# Neither new line item has a figure, so the Assumed part of the job is still $378.00 (ASSUMED below, at both sizes).
focus; on "Sample assemblies"; sleep 5; park
tool "Fixture" "Lavatory, 2 x 1.5 x 3, 0 ft"
at 0 4
esc; esc
at 0 4
on "Assembly"; sleep 4; park
on "Assembly Bought and set"; sleep 6; park
xdotool key F2; drawn_for 3 3
for it in "Housewrap" "The item itself"; do
  sheet "Budget"; sleep 4; park; drawn_for 2 2
  sheet "Estimate"; sleep 4; park; drawn_for 2 2
  down_to "Division of $it on "
  sheet "$(named_like "Division of $it on ")"; sleep 2
  xdotool type --delay 300 "7"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
  focus; park
done
xdotool key F2; drawn_for 3 3
sheet "Budget"; sleep 4; park; drawn_for 2 2
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map mixed-00; shot; echo "picture 06: the Recap and By division, Div 7 with one line item priced and one not"
scroll_keep mixed 40
shot; echo "picture 07: the foot of the Estimate tab: Quotes"
smallest
sheet "Budget"; sleep 4; park; drawn_for 2 2
keep_map small-bud; shot; echo "picture 08: the Budget tab, the sheet window at its smallest"
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map small; shot; echo "picture 09: the Recap, the sheet window at its smallest"
scroll_keep small 60 2
xdotool key F2; drawn_for 3 3
# Piece f, f10: job u as it stands at d11, kept for session q (three suppliers and Quotes), before the line items are undone below.
mkdir -p "$T/q"; cp "$JOB" "$T/q/u.json"
# d9: everything done to the line items undone, one step at a time until the tab says the job has none (at most 12), the Estimate tab still
# open: the job has a wall and no line item.
focus; n=0
while ! grep -qF "No line items or allowances in this job." "$BUILDOS_MAP" && [ "$n" -lt 12 ]; do xdotool key z; drawn_for 3 4; n=$((n + 1)); done
park; echo "d9: $n steps undone"
keep_map undone; shot; echo "picture 10: the line items undone, on the Estimate tab"
close_window
STEPS

cat > "$T/steps-f.sh" <<'STEPS'
# Piece f, f6 and f7: job f, the made-up whole house with two armchairs set down, nothing priced on them (by the command line): the Estimate
# tab at its top (the Recap and the lines under the price) and the Roof tab from its top to its foot.
export BUILDOS_SETTINGS="$T/settings-f.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park; drawn_for 4 6
sheet "Estimate"; sleep 4; park; drawn_for 2 2
keep_map est; shot; echo "picture 01: the Recap, two furnishings placed and not priced"
sheet "Roof"; sleep 4; park; drawn_for 2 2
keep_map roof-00; shot; echo "picture 02: the Roof tab of the house"
scroll_keep roof 10
close_window
STEPS

cat > "$T/steps-r.sh" <<'STEPS'
# Piece f, f6: job r, a new job with one porch roof of four planes and nothing priced on it (by the command line). The Roof tab shows the
# job's first roof (doc.roof, taken up when the job opens), so the porch is given a job of its own.
export BUILDOS_SETTINGS="$T/settings-r.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park; drawn_for 4 6
sheet "Roof"; sleep 4; park; drawn_for 2 2
keep_map roof; shot; echo "picture 01: the Roof tab, four planes with nothing priced on them"
close_window
STEPS

cat > "$T/steps-q.sh" <<'STEPS'
# Piece f, f10: job u as it stood at d11. A price list imported in the window (Job menu, Import, Price list): Harbor Supply quotes "Lavatory
# set", $240.00/EA; Mesa Builders and Ridge Lumber quote only "Plain sealant", a material no line item is made of. The lavatory is given
# "Lavatory set" as its material in its panel, so that "The item itself" is made of it. By hand: three supplier columns; Harbor Supply
# $240.00 on the line item and its total; Mesa Builders and Ridge Lumber "No quote" on both, never "Unknown".
export BUILDOS_SETTINGS="$T/settings-q.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park; drawn_for 4 6
xdotool key t; drawn_for 3 4
on "Price list"; typed "quotes.csv"; park
keep_map list
at 0 4
on "Material"; sleep 2; xdotool type --delay 300 "Lavatory set"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
focus; park
xdotool key F2; drawn_for 3 3
sheet "Budget"; sleep 4; park; drawn_for 2 2
sheet "Estimate"; sleep 4; park; drawn_for 2 2
down_to "Count of Quotes"
xdotool mousemove $(over_sheet); drawn_for 1 0.5; xdotool click --repeat 4 --delay 60 5; drawn_for 2 2; sleep 1
keep_map quotes; shot; echo "picture 01: Quotes, three suppliers, one with a quote for the line item's material"
close_window
STEPS

session_at() {   # $1 name, $2 screen WxH; the steps are in $T/steps-$1.sh
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="${3:-$H}"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png "\$OUT"/m-*.txt "\$OUT"/said.txt
. "$PWD/demos/window.sh"
. "$T/kit.sh"
bash -n "$T/steps-$1.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps-$1.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 1800 xvfb-run -a -s "-screen 0 ${2}x24" "$T/session-$1.sh" || true
  cp "$T/map.txt.said" "$OUT/$1/said.txt" 2>/dev/null || true
  [ ! -s "$T/missing.txt" ] || { echo "MISSING ($1):"; head -8 "$T/missing.txt"; }
  if grep -q "panicked" "$T/app.log" 2>/dev/null; then echo "PANIC ($1):"; grep -A3 panicked "$T/app.log" | head; fi
  [ -e "$T/end-$1" ] && echo "END: session $1 reached its end" || echo "END: session $1 did not reach its end"
}

echo "---- session h (2560 by 1440, the made-up whole house)"; session_at h 2560x1440 | tee "$T/h.log"
U="$T/u.json"; "$P" new "$U" "One wall (not a real job)" >/dev/null
echo "---- session u (2560 by 1440, a new job: one wall drawn, one line item added by hand)"; session_at u 2560x1440 "$U" | tee "$T/u.log"
# Job f (piece f): the made-up whole house, two armchairs set down on the first floor and a porch roof, by the command line; nothing priced on them.
F="$T/f.json"; "$P" sixteen "$F" >/dev/null
for xy in "12,10" "16,10"; do "$P" place "$F" level-0007 furnishing "Armchair" --at "$xy" --offset "0 ft" --size "3,3,3" --status Assumed --source "made up for the demonstration" >/dev/null; done
"$P" estimate "$F" > "$OUT/f-estimate.txt" 2>&1 || true
echo "---- session f (2560 by 1440, the made-up whole house with two armchairs not priced)"; session_at f 2560x1440 "$F" | tee "$T/f.log"
R="$T/r.json"; "$P" new "$R" "Porch roof (not a real job)" >/dev/null
"$P" roof "$R" "Porch" --points "0,0 10,0 10,8 0,8" --pitch 4:12 --eave-height "8 ft" --status Assumed --source "made up for the demonstration" >/dev/null
echo "---- session r (2560 by 1440, a new job: one porch roof, nothing priced on it)"; session_at r 2560x1440 "$R" | tee "$T/r.log"
# Job q (piece f, f10): job u as it stood at d11, and a price list of three made-up suppliers beside it.
printf 'Material,Bought by,Price,Supplier,How sure,Where from\nLavatory set,EA,240,Harbor Supply,Assumed,a made-up quote\nPlain sealant,EA,6,Mesa Builders,Assumed,a made-up quote\nPlain sealant,EA,7,Ridge Lumber,Assumed,a made-up quote\n' > "$T/q/quotes.csv" 2>/dev/null || true
if [ -f "$T/q/u.json" ]; then echo "---- session q (2560 by 1440, job u at d11 given three suppliers)"; session_at q 2560x1440 "$T/q/u.json" | tee "$T/q.log"; else echo "END: session q did not reach its end (job u was not kept at d11)" | tee "$T/q.log"; fi
cat "$T/h.log" "$T/u.log" "$T/f.log" "$T/r.log" "$T/q.log" > "$OUT/sessions.log"
# Job u as the window saved it, read back by the command line: the wall's face is 20 ft x 9 ft = 180 SF.
"$P" estimate "$U" > "$OUT/u-estimate.txt" 2>&1 || true

# What is asserted, line by line of demos/vocab4w.md pieces a, d, e and f (the maps above are the evidence).
python3 -I - "$OUT" <<'PY'
import os, re, sys
out = sys.argv[1]
log = open(os.path.join(out, "sessions.log")).read()
def load(name):
    path = os.path.join(out, "h", f"m-{name}.txt")
    m = {"text": [], "names": [], "rows": []}
    if not os.path.exists(path): return None
    for line in open(path, encoding="utf-8", errors="replace"):
        f = line.rstrip("\n").split("\t")
        if f[0] == "text" and len(f) >= 5: m["text"].append((f[1], f[2], float(f[3]), float(f[4])))
        elif f[0] == "rect" and f[1] == "sheet" and f[2].startswith("Verify ") and len(f) >= 7: m["rows"].append(tuple(float(v) for v in f[3:7]))
        elif f[0] in ("model", "sheet") and len(f) >= 2: m["names"].append(f[1])
        elif f[0] == "type" and f[1] == "model" and len(f) > 8: m["text"].append(("model", f[8], float(f[4]), float(f[5])))
    return m
def words(m, window): return [re.sub(r"\s+", " ", w).strip() for win, w, _, _ in (m["text"] if m else []) if win == window]
lines = []
def line(name, what, ok, seen): lines.append((name, ok)); print(f"LINE {name} {'PASS' if ok else 'FAIL'}: {what}: {seen}")
rest, lst, steps, cap = load("rest"), load("list"), load("steps"), load("caption")
# a1, a2: the model window's caption and the next-step line, on the house opened.
mw = words(rest, "model")
line("a1", "the caption under the price reads \"90 VIF, $30,546.20 cost impact\"", "90 VIF, $30,546.20 cost impact" in mw, [w for w in mw if "VIF" in w or "verify" in w.lower()])
line("a2", "the line under the job's name reads \"Next: Clear the VIF list · 8 of 9\"", "Next: Clear the VIF list · 8 of 9" in mw, [w for w in mw if w.startswith("Next:")])
# a3: the tab named VIF list with 90 beside it, and the price's caption opens the list too.
def tab_of(m):
    ws = [(y, x, w) for win, w, x, y in (m["text"] if m else []) if win == "sheet"]
    tabs = sorted((y, x) for y, x, w in ws if w == "VIF list")
    return tabs[0] if tabs else None
tab = tab_of(lst)
beside = [w for win, w, x, y in (lst["text"] if lst else []) if win == "sheet" and tab and w == "90" and abs(y - tab[0]) < 8 and x > tab[1]]
line("a3", "the estimate window has a tab named \"VIF list\" with 90 beside it", tab is not None and bool(beside), f"tab at {tab}; beside {beside}")
opened = [w for w in words(cap, "sheet") if w == "VIF list"]
line("a3b", "the price's caption opens the VIF list", len(opened) >= 2, f"\"VIF list\" read {len(opened)} times on the sheet after the caption was clicked")
# a4: the table's title, its count line, its second column.
sw = words(lst, "sheet")
count = [w for w in sw if re.match(r"90 · \$30,546\.20 cost impact", w)]
line("a4", "the table's title reads \"VIF list\", its count begins \"90 · $30,546.20 cost impact\", its second column is headed \"Cost impact\"", sw.count("VIF list") >= 2 and bool(count) and "cost impact" in [w.lower() for w in sw], f"title x{sw.count('VIF list')}; count {count[:1]}; column {'cost impact' in [w.lower() for w in sw]} (the screen letters a heading in capitals)")
# a5: Getting started's ninth step.
st = words(steps, "model")
line("a5", "Getting started's ninth step reads \"Clear the VIF list\"", "Clear the VIF list" in st and "Next: Clear the VIF list · 8 of 9" in st, [w for w in st if "VIF" in w][:3])
# a6: none of the old words, in any letter case, on either window's map with the list open and with Getting started open.
def spoken(m):
    # The words the model writes into a row of the list ("Where it stands is still to verify.") are piece V5's, not this piece's (demos/vocab4w.md).
    inrow = lambda x, y: any(r[0] - 1 <= x <= r[0] + r[2] + 1 and r[1] - 1 <= y <= r[1] + r[3] + 1 for r in (m["rows"] if m else []))
    ws = [w for _, w, x, y in (m["text"] if m else []) if not inrow(x, y)]
    # The names a script clicks a row by ("Verify {name}") are not words on a screen; the old tab's own name is.
    return ws + [n for n in (m["names"] if m else []) if not n.startswith("Verify ") or n == "Verify in field"]
old = re.compile(r"verify in field|to verify|riding", re.I)
found = sorted({w for m in (rest, lst, steps, cap) for w in spoken(m) if old.search(w)})
line("a6", "none of \"Verify in field\", \"to verify\", \"riding\" on either map", all(m is not None for m in (rest, lst, steps)) and not found, found[:4] or "none")
# a7: the figures have not moved.
price = "$468,909.98"
line("a7a", "the price reads $468,909.98 in both windows", price in words(rest, "model") and price in words(rest, "sheet"), f"model {price in words(rest, 'model')}, sheet {price in words(rest, 'sheet')}")
cli = open(os.path.join(out, "vif.txt")).read().splitlines()
first = next((re.search(r"(\$[\d,]+\.\d\d), \d+ lines?$", l).group(1) for l in cli[1:] if l.startswith("  ") and not l.startswith("      ") and re.search(r"\$[\d,]+\.\d\d, \d+ lines?$", l)), None)
ws = sorted(((y, x, w) for win, w, x, y in (lst["text"] if lst else []) if win == "sheet"))
head = next((y for y, x, w in ws if w.lower() == "cost impact"), None)
row = next((w for y, x, w in ws if head is not None and y > head and w.startswith("$")), None)
line("a7b", "the first row of the VIF list carries the dollars `buildos vif` gives its first question", first is not None and row == first, f"list {row}; buildos vif {first}")
# ---- Piece e (demos/vocab4w.md, e1 to e8; contract 299V4e, call 348).
def raw_e(session, name):
    path = os.path.join(out, session, f"m-{name}.txt")
    if not os.path.exists(path): return None
    m = {"text": [], "named": []}
    for l in open(path, encoding="utf-8", errors="replace"):
        f = l.rstrip("\n").split("\t")
        if f[0] == "text" and len(f) >= 5: m["text"].append((f[1], re.sub(r"\s+", " ", f[2]).strip(), float(f[3]), float(f[4])))
        elif f[0] in ("model", "sheet") and len(f) >= 4: m["named"].append((f[0], f[1], float(f[2]), float(f[3])))
    return m
cl_names = sorted(n[2:-4] for n in os.listdir(os.path.join(out, "h")) if n.startswith("m-e-cl-") and n.endswith(".txt") and n[len("m-e-cl-"):-4].isdigit()) if os.path.isdir(os.path.join(out, "h")) else []
cl = [raw_e("h", n) for n in cl_names]
tt, cc = [], {}
for m in cl:
    for win, n, x, y in sorted((r for r in m["named"] if r[0] == "sheet" and r[1].startswith("Count of ")), key=lambda r: r[3]):
        t, _, c = n[len("Count of "):].partition(": ")
        if t not in tt and t != "Open items": tt.append(t)
        cc[t] = re.sub(r"\s*·\s*", " · ", c.strip())
newtitles = ["Hard clashes", "In a door's way", "Within tolerance, not clashes", "Penetrations", "Embedded, no hole", "Not tested"]
line("e1", "the tables are titled, top to bottom: Hard clashes, In a door's way, Within tolerance, not clashes, Penetrations, Embedded, no hole, Not tested", tt == newtitles, f"{tt} over {len(cl)} maps")
hcc = cc.get("Hard clashes", cc.get("In the same space", ""))
line("e2", "beside Hard clashes: 5, \"2 Known\" and \"3 VIF\"", hcc == "5 · 2 Known · 3 VIF", repr(hcc))
pen = cc.get("Penetrations", cc.get("Through a wall or a floor: holes to cut", ""))
line("e3", "beside Penetrations: 47, \"27 Known\" and \"20 VIF\"", pen == "47 · 27 Known · 20 VIF", repr(pen))
nt = cc.get("Not tested", "")
line("e9", "beside Not tested: \"5 with no shape\" and no more", nt == "5 with no shape", repr(nt))
heads4 = None
for m in cl:
    ws = [(w, x, y) for win, w, x, y in m["text"] if win == "sheet"]
    for w, x, y in ws:
        if heads4 is None and w.upper() in ("OVERLAP", "IN EACH OTHER BY"):
            heads4 = [w2 for x2, w2 in sorted((x2, w2) for w2, x2, y2 in ws if abs(y2 - y) < 6)]
line("e4", "the columns of Hard clashes are headed \"Items\", \"Overlap\" and \"Location (E, N, up)\" (the screen letters a heading in capitals)", heads4 is not None and [h.upper() for h in heads4 if h] == ["ITEMS", "OVERLAP", "LOCATION (E, N, UP)"], heads4)
olde = re.compile(r"finding|in the same space|set against|set into it|in each other|holes to cut|laid in a floor|where:", re.I)
sayse = sorted({w for m in cl for win, w, _, _ in m["text"]} | {n for m in cl for win, n, _, _ in m["named"]})
hite = [w for w in sayse if olde.search(w)]
line("e5", "on neither window's map, with the Clashes tab open: \"finding\", \"in the same space\", \"set against\", \"set into it\", \"in each other\", \"holes to cut\", \"laid in a floor\", \"Where:\"", bool(cl) and not hite, hite[:4] or "none")
lay = raw_e("h", "e-lay")
mwe = [w for win, w, _, _ in (lay["text"] if lay else []) if win == "model"]
line("e6", "the model window's Clashes switch says \"2 Known\" and \"3 VIF\", and not \"finding\"", "2 Known" in mwe and "3 VIF" in mwe and not [w for w in mwe if "finding" in w.lower()], [w for w in mwe if "Known" in w or "VIF" in w or "finding" in w.lower()][:5])
e0 = cl[0] if cl else None
# (The sheet window carries the price on the Estimate tab only: it is read there, on the first map of piece d, and in the model window on the Clashes tab.)
d0 = raw_e("h", "d-est-00")
line("e7", "the price reads $468,909.98 in both windows", bool(e0) and bool(d0) and price in [w for win, w, _, _ in e0["text"] if win == "model"] and price in [w for win, w, _, _ in d0["text"] if win == "sheet"], "model on the Clashes tab, sheet on the Estimate tab")
# e8 (call 348): a row's Location is its room with the place under it, two lines; on one line a long room was cut off at its left edge.
place_e = re.compile(r"^-?\d+' [^:]*, -?\d+' [^:]*, -?\d+' [^:]*$")
joined_e = re.compile(r": -?\d+' [^:]*, -?\d+' ")
se = [w for m in cl for win, w, _, _ in m["text"] if win == "sheet"]
places_e, joins_e = [w for w in se if place_e.match(w)], [w for w in se if joined_e.search(w)]
line("e8", "under Location each row gives its room and, on a line of its own under it, east, north and up", len(places_e) >= 11 and not joins_e, f"{len(places_e)} places alone, {len(joins_e)} on one line with a room: {joins_e[:1]}")
# ---- Piece d (demos/vocab4w.md, d1 to d9; contract 299V4d point 13).
def raw(session, name):
    path = os.path.join(out, session, f"m-{name}.txt")
    if not os.path.exists(path): return None
    m = {"text": [], "named": [], "cut": []}
    for l in open(path, encoding="utf-8", errors="replace"):
        f = l.rstrip("\n").split("\t")
        if f[0] in ("text", "cut") and len(f) >= 5: m[f[0]].append((f[1], re.sub(r"\s+", " ", f[2]).strip(), float(f[3]), float(f[4])))
        elif f[0] in ("model", "sheet") and len(f) >= 4: m["named"].append((f[0], f[1], float(f[2]), float(f[3])))
    return m
def series(session, prefix):
    # Only the turns of the wheel, numbered: m-small-bud is not one of m-small's.
    names = sorted(n[2:-4] for n in os.listdir(os.path.join(out, session)) if n.startswith(f"m-{prefix}-") and n.endswith(".txt") and n[len(prefix) + 3:-4].isdigit()) if os.path.isdir(os.path.join(out, session)) else []
    return [raw(session, n) for n in names]
est, bud = series("h", "d-est"), series("h", "d-bud")
# d1: the tables' titles, top to bottom, read off the map's "Count of {title}: {count}" as the wheel took the tab down.
titles, counts = [], {}
for m in est:
    for win, n, x, y in sorted((r for r in m["named"] if r[0] == "sheet" and r[1].startswith("Count of ")), key=lambda r: r[3]):
        t, _, c = n[len("Count of "):].partition(": ")
        # "Open items" stands under every tab (sheet.rs, the notes), not one of the Estimate tab's own tables.
        if t not in titles and t != "Open items": titles.append(t)
        counts[t] = c
# Quotes stands only where a line item is made of a material (sheet.rs, `made`); the sample house has none, so it is read where it stands.
want = ["Recap", "By division", "By item", "Line items"] + (["Quotes"] if "Quotes" in titles or "Suppliers, side by side" in titles else [])
line("d1", "the tables read, top to bottom: Recap, By division, By item, Line items, Quotes (where a line item is made of a material)", titles == want, f"{titles} over {len(est)} maps")
# d2: the first column of Line items and of Quotes is headed Item (the screen letters a heading in capitals).
def first_heads(after, ms=None):
    heads = []
    for m in (est if ms is None else ms):
        sheet_text = [(w, x, y) for win, w, x, y in m["text"] if win == "sheet"]
        for w, x, y in sheet_text:
            if w == after:
                row = sorted((x2, w2) for w2, x2, y2 in sheet_text if abs(y2 - y) < 6)
                heads.append(row[0][1] if row else None)
    return heads
li, qu = first_heads("QUANTITY"), first_heads("OURS")
line("d2", "the first column of Line items and of Quotes (where it stands) is headed \"Item\"", bool(li) and ("Quotes" not in titles or bool(qu)) and all(h == "ITEM" for h in li + qu), f"Line items {sorted(set(li))}; Quotes {sorted(set(qu)) if qu else 'not on this job'}")
# d3: the counts beside Line items and By item.
lic, bic = counts.get("Line items", ""), counts.get("By item", "")
bm = re.fullmatch(r"(\d+) items? from (\d+) line items?", bic)
lm = re.fullmatch(r"(\d+) line items?", lic)
line("d3", "the count beside Line items ends \"line items\"; beside By item \"{n} items from {m} line items\", {m} the same number", bool(lm) and lic.endswith("line items") and bool(bm) and bm.group(2) == lm.group(1), f"Line items: {lic!r}; By item: {bic!r}")
# d4: the price as before the piece, in both windows.
e0 = est[0] if est else None
w0 = lambda window: [w for win, w, _, _ in (e0["text"] if e0 else []) if win == window]
line("d4", "the price reads $468,909.98 in both windows", price in w0("model") and price in w0("sheet"), f"model {price in w0('model')}, sheet {price in w0('sheet')}")
# d5: none of the old words on either window's map, the Estimate tab open and then the Budget tab.
oldd = re.compile(r"cost line|no figure|no lines|none entered|to price|left out|leaves out|rests on something|side by side", re.I)
said5 = [w for m in est + bud for win, w, _, _ in m["text"]] + [n for m in est + bud for win, n, _, _ in m["named"]]
hits = sorted({w for w in said5 if oldd.search(w) or w.lower() in ("the recap", "the sheet") or w.lower().startswith(("count of the recap", "count of the sheet"))})
line("d5", "on neither map, Estimate then Budget: \"the recap\", \"the sheet\" as titles, \"cost line\", \"no figure\", \"no lines\", \"none entered\", \"to price\", \"left out\", \"leaves out\", \"rests on something\", \"side by side\"", bool(est) and bool(bud) and not hits, hits[:6] or f"none, in {len(est)} maps of the Estimate tab and {len(bud)} of the Budget tab")
# d6 to d8, job u.
ue, ur, ul = raw("u", "undone"), raw("u", "recap"), raw("u", "line")
uw = lambda m: [(w, x, y) for win, w, x, y in (m["text"] if m else []) if win == "sheet"]
field = [r for r in (ul["named"] if ul else []) if r[0] == "sheet" and r[1].startswith("Unit cost of Housewrap on ")]
fy = field[0][3] if field else None
row6 = sorted((x, w) for w, x, y in uw(ul) if fy is not None and abs(y - fy) < 8)
line("d6", "the line item's unit cost reads \"Not priced\" and its total \"Unknown\"", [w for _, w in row6].count("Not priced") == 1 and "Unknown" in [w for _, w in row6], [w for _, w in row6])
def row_of(m, name):
    ys = [y for w, x, y in uw(m) if w == name]
    return [w for _, w in sorted((x, w) for w, x, y in uw(m) if ys and abs(y - ys[0]) < 6)]
rec = [y for w, x, y in uw(ur) if w == "Recap"]; bdv = [y for w, x, y in uw(ur) if w == "By division"]
recap_cells = [w for w, x, y in uw(ur) if rec and y > rec[0] and (not bdv or y < bdv[0])]
mat, job = row_of(ur, "Material"), row_of(ur, "Job cost")
line("d7", "the Recap's Material row reads \"1 not priced\" and \"Unknown\"; Job cost \"Unknown\"; no cell \"$0.00\"", "1 not priced" in mat and "Unknown" in mat and "Unknown" in job and "$0.00" not in recap_cells, f"Material {mat}; Job cost {job}; $0.00 in the Recap: {'$0.00' in recap_cells}")
# (call 332 moved d8's words: "Excluded from job cost: " -> "Not in job cost: ")
exl = [w for w, x, y in uw(ur) if w.startswith("Not in job cost: ")]
line("d8", "under the Recap the line of what is out of the job cost begins \"Not in job cost: \"", bool(exl), exl[:1] or [w for w, x, y in uw(ur) if "job cost:" in w.lower()][:2])
line("d9", "no line item in the job (job u, its line item undone): the Estimate tab reads \"No line items or allowances in this job.\"", "No line items or allowances in this job." in [w for w, x, y in uw(ue)], [w for w, x, y in uw(ue) if "job" in w.lower()][:3])
# d10, d11: job u with the lavatory given Bought and set and Div 7 typed on two line items, the tab from its top to its foot at the opening size
# (mixed) and at the smallest (small).
mixed, smalls = series("u", "mixed"), [raw("u", "small")] + series("u", "small")
qt = sorted({n for m in mixed if m for win, n, x, y in m["named"] if win == "sheet" and n.startswith("Count of Quotes: ")})
qh = first_heads("OURS", [m for m in mixed if m])
# Call 552: a job with no supplier has no Quotes table (it stood empty of suppliers before the mends of call 538); f10 has it with three.
line("d10", "Quotes does not stand on job u (a line item made of a material, and no supplier in the job)", bool(mixed) and not qt and not qh, f"title {qt[:1] or 'not seen'}; first column {sorted(set(qh)) or 'not seen'}; over {len(mixed)} maps")
def div_rows(ms, words):
    seen = set()
    for m in ms:
        if not m: continue
        st = [(w, x, y) for win, w, x, y in m["text"] if win == "sheet"]
        for w, x, y in st:
            if w == words: seen.add(" | ".join(w2 for _, w2 in sorted((x2, w2) for w2, x2, y2 in st if abs(y2 - y) < 6)))
    return sorted(seen)
def cut_of(ms, words): return sorted({f"{w} @ {x:.0f},{y:.0f}" for m in ms if m for win, w, x, y in m["cut"] if win == "sheet" and (w == words or words.startswith(w) or w.startswith(words[:5]))})
r7o, r7s = div_rows(mixed, "1 priced, 1 not"), div_rows(smalls, "1 priced, 1 not")
c7 = cut_of(mixed + smalls, "1 priced, 1 not")
ok7 = lambda rows: any(r.split(" | ")[:1] == ["7"] for r in rows)
line("d11", "Div 7, one line item priced and one not, reads \"1 priced, 1 not\" in By division, whole in its cell, at the opening size and at the smallest", ok7(r7o) and ok7(r7s) and not c7, f"opening {r7o[:1] or 'not seen'}; smallest {r7s[:1] or 'not seen'}; cut {c7 or 'none'}")
print("SEEN (Div 11, one line item not priced): opening " + str(div_rows(mixed, "1 not priced")[:1]) + "; smallest " + str(div_rows(smalls, "1 not priced")[:1]) + "; cut " + str(cut_of(mixed + smalls, "1 not priced") or "none"))
uest = open(os.path.join(out, "u-estimate.txt")).read()
line("d-u", "job u as saved: Housewrap on the wall, 180 SF (20 ft x 9 ft by hand), and $378.00 once priced at $2.10/SF by hand", bool(re.search(r"Housewrap\s+~?180\.00 SF", uest)) and "378.00" in uest, [l.strip() for l in uest.splitlines() if "Housewrap" in l][:2])
# Point 13: no cut piece of the sheet's words on the Estimate tab begins with "$" or holds a figure, at the opening size and at the smallest.
def bad_cut(ms): return sorted({w for m in ms if m for win, w, _, _ in m["cut"] if win == "sheet" and (w.startswith("$") or re.search(r"\d", w))})
op, sm = est + [raw("u", "recap"), raw("u", "line"), raw("u", "priced")] + mixed, [raw("h", "d-small")] + smalls
line("d13a", "the opening size: no cut row of the sheet on the Estimate tab begins with \"$\" or holds a figure", all(m is not None for m in op) and not bad_cut(op), bad_cut(op)[:4] or "none")
line("d13b", "the smallest sheet window: no cut row of the sheet on the Estimate tab begins with \"$\" or holds a figure", all(m is not None for m in sm) and not bad_cut(sm), bad_cut(sm)[:4] or "none")
for label, ms in (("Estimate, opening size", op), ("Budget, opening size", bud + [raw("u", "priced-bud")]), ("Estimate, smallest", sm), ("Budget, smallest", [raw("u", "small-bud")])):
    print(f"CUT ({label}): " + (" | ".join(sorted({f"{w} @ {x:.0f},{y:.0f}" for m in ms if m for win, w, x, y in m["cut"] if win == "sheet"})) or "none"))
for label, m in (("opening size", raw("u", "priced")), ("opening size, the lavatory's line items added", raw("u", "mixed-00")), ("smallest, the lavatory's line items added", raw("u", "small")), ("Budget, opening size", raw("u", "priced-bud")), ("Budget, smallest", raw("u", "small-bud"))):
    print(f"ASSUMED ({label}): " + str([w for win, w, x, y in (m["text"] if m else []) if win == "sheet" and "of it Assumed" in w]))
# ---- Piece f (demos/vocab4w.md, f1 to f12; contract 299V4f, call 332).
def rows_at(m, window="sheet"):
    # Every line of words on the map, as the words standing at one height, left to right.
    st = [(w, x, y) for win, w, x, y in (m["text"] if m else []) if win == window]
    out = []
    for w, x, y in st:
        out.append((y, [w2 for _, w2 in sorted((x2, w2) for w2, x2, y2 in st if abs(y2 - y) < 6)]))
    return out
m0 = raw("u", "mixed-00")
mat = row_of(m0, "Material")
div7 = next((r for y, r in rows_at(m0) if r[:1] == ["7"] and "Thermal and Moisture Protection" in r), [])
count7 = next((w for w in div7 if re.fullmatch(r"\d+ priced, \d+ not|\d+ not priced|\d+ line items?", w)), None)
countm = next((w for w in mat if re.fullmatch(r"\d+ priced, \d+ not|\d+ not priced|\d+ line items?", w)), None)
cm = cut_of(mixed, countm or "-")
# The page (demos/vocab4w.md f1) gives "1 priced, 2 not"; by hand the two Material line items at d11 are Housewrap (priced, Div 7) and The
# item itself (not priced, Div 7): Div 7 reads "1 priced, 1 not" for the same two. The line is read as the page's rule says it, the count By
# division reads for the same line items; the figure is printed for the lead (contract 299V4f, "If f1's count ...").
line("f1", "the Recap's Material row reads the count By division reads for the same line items (Div 7), \"N priced, M not\", whole, and not \"1 line item\"", countm is not None and countm == count7 and bool(re.fullmatch(r"\d+ priced, \d+ not", countm)) and not cm, f"Material {mat}; Div 7 {div7}; cut {cm or 'none'}")
print(f"SEEN (f1): the Material row reads {countm!r}; the page (vocab4w.md f1) gives \"1 priced, 2 not\"")
heads = [r for m in mixed if m for y, r in rows_at(m) if r and r[0].startswith("DIVISION 7")]
line("f2", "over Line items, Div 7's heading reads \"1 priced, 1 not\" beside its dollars", any("1 priced, 1 not" in r and any(w.startswith("$") for w in r) for r in heads), sorted({" | ".join(r) for r in heads})[:3])
nd = [r for m in (ur, ul) for y, r in rows_at(m) if r[:1] == ["No division"]]
bdc = [n for m in (ur, ul) if m for win, n, x, y in m["named"] if win == "sheet" and n.startswith("Count of By division: ")]
line("f3", "(at d6) By division has a row \"No division\" that reads \"1 not priced\"; its count is of the line items that have no division, and not \"0 of 16 with work\" (contract 495N, point 5)", any("1 not priced" in r for r in nd) and bool(bdc) and all(re.fullmatch(r"Count of By division: \d+ line items? ha(s|ve) no division", c) for c in bdc), f"rows {sorted({' | '.join(r) for r in nd})[:2]}; count {sorted(set(bdc))[:1]}")
lw = [w for w, x, y in uw(ul)]
hy = [y for w, x, y in uw(ul) if w == "Division not entered"]
alone = [w for w, x, y in uw(ul) if w == "Not entered" and any(abs(y - y0) < 30 for y0 in hy + ([fy] if fy is not None else []))]
line("f4", "the mark under Housewrap reads \"Division not entered\", not \"Not entered\" alone", bool(hy) and not alone, f"Division not entered x{len(hy)}; Not entered beside it x{len(alone)}")
want5 = ["ITEM", "PLACES", "QUANTITY", "UNIT COST", "TOTAL"]
h5 = sorted({" | ".join(r) for m in est for y, r in rows_at(m) if "PLACES" in r})
line("f5", "By item has the heads Item, Places, Quantity, Unit cost, Total, left to right (the screen letters a head in capitals)", any(r.split(" | ")[-5:] == want5 for r in h5), h5[:2] or "no row with PLACES")
fe, froof = raw("f", "est"), [raw("f", "roof-00")] + series("f", "roof") + [raw("r", "roof")]
small_unknown = sorted({f"{s}/{w}" for s, ms in (("h", est), ("u", mixed + [ur, ul]), ("f", [fe] + froof)) for m in ms if m for win, w, x, y in m["text"] + m["cut"] if win == "sheet" and w == "unknown"})
roofw = [w for m in froof if m for win, w, x, y in m["text"] if win == "sheet"]
line("f6", "on the Estimate tab (h, u) and the Roof tab (f, r) no value reads \"unknown\"; the Roof tab's planes read \"Not priced\", never \"none priced yet\"", all(m is not None for m in [fe] + froof) and not small_unknown and "Not priced" in roofw and "none priced yet" not in roofw, f"unknown: {small_unknown[:3] or 'none'}; Not priced x{roofw.count('Not priced')}; none priced yet x{roofw.count('none priced yet')}")
furn = [w for win, w, x, y in (fe["text"] if fe else []) if win == "sheet" and "furnishing" in w]
furn_named = [n for win, n, x, y in (fe["named"] if fe else []) if win == "sheet" and "furnishing" in n]
line("f7", "(job f: two furnishings placed, not priced) one line under the Recap names them: the model's, and not the window's \"2 furnishings placed, not priced.\"", len(furn) == 1 and furn[0].startswith("Nothing is priced on 2 things that could be (2 furnishings)") and not furn_named, f"{furn}; named {furn_named}")
mn = [n for win, n, x, y in (m0["named"] if m0 else []) if win == "model"]
pb = raw("u", "priced-bud")
cnt = [n for win, n, x, y in (pb["named"] if pb else []) if n.startswith("Count of Allowance against detail: ")]
line("f8", "a thing's panel offers \"Remove line item\" beside \"Add line item\" (none \"Remove line\"); the Budget tab's count of one reads \"1 item\"", "Add line item" in mn and any(n.startswith("Remove line item: ") for n in mn) and not any(n.startswith("Remove line:") or n == "Remove line" for n in mn) and cnt == ["Count of Allowance against detail: 1 item"], f"{[n for n in mn if 'line' in n.lower()][:4]}; {cnt}")
ex = []
for session in ("h", "u", "f", "r", "q"):
    d = os.path.join(out, session)
    for n in sorted(os.listdir(d)) if os.path.isdir(d) else []:
        if n.startswith("m-") and n.endswith(".txt"):
            ex += [f"{session}/{n}: {l.strip()[:90]}" for l in open(os.path.join(d, n), encoding="utf-8", errors="replace") if "exclude" in l.lower()]
line("f9", "under the Recap the line begins \"Not in job cost: \" and no map of either window, in any session, holds \"exclude\" in any letter case (call 345: it looked for \"excluded\")", bool(exl) and not ex, f"{exl[:1]}; exclude: {ex[:3] or 'none'}")
mq = raw("q", "quotes")
qrows = rows_at(mq)
hq = next((r for y, r in qrows if "OURS" in r), [])
sup = hq[hq.index("OURS") + 1:] if "OURS" in hq else []
# The cells under the four columns of money (ours and the three suppliers), between the heads and "Line items in total", a row a height.
qt = [(w, x, y) for win, w, x, y in (mq["text"] if mq else []) if win == "sheet"]
gx = next((x for w, x, y in qt if w == "OURS"), None); gy = next((y for w, x, y in qt if w == "OURS"), None)
ey = next((y for w, x, y in qt if w == "Line items in total"), None)
band = sorted((y, x, w) for w, x, y in qt if None not in (gx, gy, ey) and gy + 6 < y < ey - 6 and x > gx - 60)
cells, last = [], None
for y, x, w in band:
    if last is None or y - last > 6: cells.append([])
    cells[-1].append((x, w)); last = y
cells = [[w for _, w in sorted(r)][-3:] for r in cells if len(r) >= 4]
flat = [c for r in cells for c in r]
line("f10", "Quotes has three supplier columns; Harbor Supply $240.00, Mesa Builders and Ridge Lumber \"No quote\" on the line item and its total; no supplier's cell \"Unknown\"", sup == ["HARBOR SUPPLY", "MESA BUILDERS", "RIDGE LUMBER"] and len(cells) == 2 and all(r == ["$240.00", "No quote", "No quote"] for r in cells) and "Unknown" not in flat, f"heads {hq}; line item and total {cells}")
# f13 (call 345): the lines under the Quotes totals; f14: By item's unit cost of an item with no place priced.
notin = sorted({w for w, x, y in qt if w.startswith("Not in ")})
line("f13", "under the Quotes totals each line begins \"Not in Mesa Builders total: \" or \"Not in Ridge Lumber total: \", and none says \"excludes\"", len(notin) == 2 and notin[0].startswith("Not in Mesa Builders total: ") and notin[1].startswith("Not in Ridge Lumber total: ") and not any("exclude" in w.lower() for w, x, y in qt), [w[:48] for w in notin] or "no line beginning Not in")
# The job u's maps (the lavatory, nothing of it priced): a cell under the By item's own Unit cost head, which is the head on the row that has Places.
byitem = []
for m in mixed:
    heads = [(x, y) for y, r in rows_at(m) if "PLACES" in r for w, x, y2 in ((w, x, y2) for win, w, x, y2 in m["text"] if win == "sheet") if w == "UNIT COST" and abs(y2 - y) < 6] if m else []
    byitem += [w for win, w, x, y in (m["text"] if m else []) if win == "sheet" and w in ("Not priced", "no price") and any(abs(x - hx) < 12 and y > hy for hx, hy in heads)]
noprice = sorted({w for m in est + mixed + [fe] if m for win, w, x, y in m["text"] if win == "sheet" and w == "no price"})
line("f14", "By item's unit cost of an item with no place priced reads \"Not priced\", and no cell of the Estimate tab reads \"no price\"", "Not priced" in byitem and "no price" not in byitem and not noprice, f"under By item's Unit cost: {sorted(set(byitem))} x{len(byitem)}; no price x{len(noprice)}")
seen11 = any(n == "Count of Line items: on Lavatory" for m in mixed if m for win, n, x, y in m["named"])
cut11 = sorted({w[:60] for m in mixed + smalls if m for win, w, x, y in m["cut"] if "(the line" in w or "×" in w})
line("f11", "in the Lavatory's Line items (its panel on the Estimate tab) the reason under a line item is whole: no row of it cut at the panel's right edge", seen11 and not cut11, f"panel seen {seen11}; cut {cut11 or 'none'}")
line("f12", "the price reads $468,909.98 in both windows (h), and job f's is the same", price in words(rest, "model") and price in words(rest, "sheet") and price in [w for win, w, x, y in (fe["text"] if fe else []) if win == "sheet"], f"model {price in words(rest, 'model')}, sheet {price in words(rest, 'sheet')}, f {price in [w for win, w, x, y in (fe['text'] if fe else []) if win == 'sheet']}")
if "END: session f reached its end" not in log: line("f-end", "session f reached its end", False, "it did not")
if "END: session q reached its end" not in log: line("q-end", "session q reached its end", False, "it did not")
if "END: session u reached its end" not in log: line("u-end", "session u reached its end", False, "it did not")
if "END: session h reached its end" not in log: line("h-end", "the session reached its end", False, "it did not")
red = [n for n, ok in lines if not ok]
print(f"lines: {len(lines)}, red: {', '.join(red) or 'none'}")
sys.exit(1 if red else 0)
PY
echo "PASS: the estimate window in the trade's words (demos/vocab4w.md, pieces a, d, e and f, every line)"
