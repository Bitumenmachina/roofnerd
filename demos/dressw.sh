#!/usr/bin/env bash
# The house dressed as built, in the application (DECISIONS.md call 58). Three jobs are
# opened in the model window and looked at: a small made-up house with a different
# cladding priced on each wall (brick, lap siding, shingles over a stone wainscot,
# stucco), a priced window and door and a standing seam roof; the sample whole house
# priced in all sixteen divisions; and the same sample house with nothing priced, which
# is bare. Each is dressed in what its own cost lines name, and in nothing else.
# Run from the repository root:  demos/dressw.sh [folder for the pictures]
#
# It drives the real program with a real pointer and keyboard and has the program save a
# picture of both windows after each step. Here it runs on a virtual display, which needs
# Xvfb, xdotool and a Vulkan driver (Mesa's software one will do). Every job and every
# price is made up. The pictures are the evidence and are to be read by eye; what the
# script itself checks is that every picture was taken, that the program said in its
# panel what the selected wall is finished with, and that the walls in the pictures are
# the colors of what is priced on them and not the color of a bare wall.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/dressw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/dressw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/dress}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1" | head -1; }
line() { "$P" line "$J" "$1" "$2" 1 --cost-type material --division "$3" >/dev/null; "$P" set "$J" "$1" unit_cost "$4" --line "$2" --status Known --source "made-up price" >/dev/null; }

echo "== Three jobs: one cladding to a wall; the priced sample house; the same house unpriced =="
"$P" new "$J" "Dressed (not a real job)"
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
DT="$(made "$("$P" type "$J" door "door 3 ft" --width "3 ft" --height "7 ft" "${K[@]}")")"
NT="$(made "$("$P" type "$J" window "window 3 ft" --width "3 ft" --height "5 ft" "${K[@]}")")"
read -r SOUTH EAST NORTH WEST <<<"$("$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
DOOR="$(made "$("$P" door "$J" "$SOUTH" "$DT" --offset "6 ft" --sill "0 ft" "${K[@]}")")"
WIN1="$(made "$("$P" window "$J" "$SOUTH" "$NT" --offset "18 ft" --sill "2.5 ft" "${K[@]}")")"
WIN2="$(made "$("$P" window "$J" "$EAST" "$NT" --offset "8 ft" --sill "2.5 ft" "${K[@]}")")"
WIN3="$(made "$("$P" window "$J" "$NORTH" "$NT" --offset "12 ft" --sill "3.5 ft" "${K[@]}")")"
"$P" roof "$J" "Main roof" --points "-1,-1 25,-1 25,17 -1,17" --pitch 8:12 --eave-height "9 ft" "${K[@]}" >/dev/null
line "$SOUTH" "Brick veneer, red" 4 '$24'
line "$EAST" "Fiber cement lap siding, white" 7 '$9.50'
line "$NORTH" "Stone veneer wainscot, 3 ft" 4 '$95'
line "$NORTH" "Cedar shingle siding" 7 '$14'
line "$WEST" "Stucco, three coat" 9 '$11'
for p in $("$P" show "$J" | grep -oE 'plane-[0-9]+' | sort -u); do line "$p" "Standing seam roofing, charcoal" 7 '$14'; done
for e in $("$P" show "$J" | grep -oE 'eave-[0-9]+' | sort -u); do line "$e" "Gutter, white" 7 '$16.50'; done
line "$WIN1" "Window unit, clad wood, double-hung, 6 over 6, black" 8 '$1,150'
line "$WIN2" "Window unit, casement, white" 8 '$980'
line "$DOOR" "Entry door, six panel, prehung" 8 '$2,400'
"$P" check "$J"
"$P" finishes "$J" | sed 's/^/  /' | cut -c1-170
"$P" sixteen "$T/priced.json" >/dev/null
"$P" house "$T/bare.json" >/dev/null
cp "$J" "$T/before.json"

session() { # $1 job, $2 the folder of $OUT its pictures go in, $3 the steps
  mkdir -p "$OUT/$2"
  cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$2" ICD="$ICD"
. "$PWD/demos/window.sh"
# A turn is about the place under the pointer (Google Earth's rule): about the middle
# of the roof it carries the eye round the house; about a near eave, half a turn puts
# the eye over the far corner, looking at roof. turn_at E N U (a place of the model, in feet, call 250) says where the pointer is, and the three after it how far the hand goes.
turn_at() { model_to \$1 \$2 \$3; drawn_for 2 1.5; xdotool mousedown 3; drawn_for 2 1.2; for i in \$(seq 1 \$6); do xdotool mousemove_relative -- \$4 \$5; sleep 0.3; done; sleep 1; xdotool mouseup 3; drawn_for 2 8; }
turn() { xdotool mousemove 750 450; drawn_for 2 0.6; xdotool mousedown 3; drawn_for 2 0.6; for i in \$(seq 1 \$3); do xdotool mousemove_relative -- \$1 \$2; sleep 0.3; done; xdotool mouseup 3; drawn_for 2 5; }
nearer() { xdotool mousemove 750 450; drawn_for 2 0.6; for i in \$(seq 1 \$1); do xdotool click 4; drawn_for 2 0.5; done; sleep 5; }
open_window "$1"
$3
close_window
SESSION
  chmod +x "$T/session.sh"
  timeout 1200 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
  if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
  if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
}

echo
echo "== One cladding to a wall: brick south, lap siding east; turned round, shingles over stone north, stucco west =="
session "$J" one-each '
export MODEL_ORIGIN="12 8"           # the middle of the house on plan (the roof edge is 1 ft out)
place_box south 9.4 -0.25 2.35 14.5 -0.25 4.4     # call 250: the south wall right of its door, as opened
place_box west -0.25 14 0.15 -0.25 3.3 8          # and its west wall
shot                        # 01 as opened: the south wall in brick, the west in stucco
turn_at 9.8 5.4 13.3 26 0 17     # most of half way round, about the middle of the roof (not its ridge line: a line of sight there can pass over it), from the view as opened
park
# call 250: from the view as turned: the north wall (on its outer face, 16.25 ft north) in shingles, the stone under them, and the east wall (24.25 ft east) and the ground by it
place_box shingles 22.1 16.25 5.29 18.38 16.25 6.58
place_box stone 21.11 16.25 0.13 15.83 16.25 0.34
place_box lap 24.7 -2.2 0 24.25 15.05 8.9
shot                        # 02 the north wall in shingles over a stone wainscot, the east in white lap siding
# (call 492, contract 490T2 point 3) the east wall south of its window (which is 6.5 to 9.5 ft along) and north of it, and the same view with Finishes off: the walls bare
place_box lap-south 24.25 1 2 24.25 6 7
place_box lap-north 24.25 10 2 24.25 15 7
finishes() { on "Show Finishes"; sleep 3; park; sleep 4; [ -n "$(where model "Show Finishes")" ] && { on "Layers"; sleep 3; park; }; grep "^view" "$BUILDOS_MAP.view" | tail -1 > "$T/view-$1.txt"; }
grep "^view" "$BUILDOS_MAP.view" | tail -1 > "$T/view-02.txt"
finishes 02-bare
shot                        # 02-bare the same, Finishes off (named so below: the pictures after it keep their numbers)
finishes 02-again
turn_at 9.8 5.4 13.3 -26 0 17    # and back
at_model 9.8 -0.25 7.3      # the south wall, right of its door, picked (call 250: 9.8 ft east, 7.3 ft up, from the view as the two turns left it)
park
shot                        # 03 its Finish, in the panel: what it is dressed in and the line that says so
esc
turn 0 -10 5
nearer 2
shot                        # 04 lower and nearer: the courses, the corner, the panel door, the windows
'

# The program numbers a picture by the order it was taken in: the bare one goes by its own name, and 03 and 04 are what they were.
( cd "$OUT/one-each" && for w in model sheet; do mv -f "03-$w.png" "02-bare-$w.png" && mv -f "04-$w.png" "03-$w.png" && mv -f "05-$w.png" "04-$w.png"; done ) || { echo "FAIL: the first session did not take its five pictures"; exit 1; }

echo
echo "== The sample whole house, priced in all sixteen divisions: dressed in what is priced on it =="
session "$T/priced.json" priced '
export MODEL_ORIGIN="20 14"           # the middle of the house on plan: 40 by 28 ft
place_box wall 2.18 -0.25 15.05 6.17 -0.25 17.73   # call 250: a wall of the house, and its roof, as opened
place_box roof 12 7.64 23.3 22.2 10.3 24.7
shot                        # 01 as opened
turn 0 -10 5
nearer 2
shot                        # 02 lower and nearer: lap siding over a stone wainscot, double-hung windows, the entry door
xdotool key f; drawn_for 3 8      # the whole job in view, then the eye raised over it
turn_at 19.6 13.8 26.4 0 30 8
park
shot                        # 03 from above: the seams run up each plane
'

echo
echo "== The same house with nothing priced: bare =="
session "$T/bare.json" bare '
shot                        # 01 as opened: no line names a finish, so none is drawn
'

for f in one-each/01 one-each/02 one-each/02-bare one-each/03 one-each/04 priced/01 priced/02 priced/03 bare/01; do
  [ "$OUT/$f-model.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $f from this run"; exit 1; }
done
echo "  9 pictures of the model saved under $OUT (and the sheet beside each)"

echo
echo "== What the pictures hold, measured: the walls are the colors of what is priced on them =="
python3 - "$OUT" "$T" <<'PY'
import sys
from PIL import Image
out, td = sys.argv[1], sys.argv[2]
box = lambda name: tuple(map(int, open(f"{td}/box-{name}").read().split()))     # a patch of the picture, from places of the model (call 250)
def mean(name, box):
    im = Image.open(f"{out}/{name}-model.png").convert("RGB").crop(box)
    px = list(im.getdata())
    return tuple(round(sum(p[i] for p in px) / len(px)) for i in range(3))
ok = True
def check(what, got, test, want):
    global ok
    good = test(got)
    ok = ok and good
    print("    %-62s %s  %s" % (what, got, "as wanted" if good else "FAIL: wanted " + want))
# The made-up house as opened: its south wall, right of the door, is red brick; its
# west wall is stucco, a pale warm gray.
check("one-each: the south wall, right of its door", mean("one-each/01", box("south")), lambda c: c[0] - c[1] > 40 and c[0] - c[2] > 40, "red well over green and blue (brick)")
check("one-each: the west wall", mean("one-each/01", box("west")), lambda c: abs(c[0] - c[1]) < 25 and c[0] > 150, "pale and nearly gray (stucco)")
# Turned round: the north wall is cedar shingles (warm, red well over blue) over a
# stone wainscot (gray, no warmer than the shingles by half), and the east wall is
# white lap siding (pale, no colour to it). Measured, because this picture once
# claimed these walls, showed the inside of the roof, and passed (DECISIONS.md call
# 121): on that picture the three boxes are the dark gray of the roof and each fails.
# (As measured on a run of these steps: shingles (129, 98, 70), stone (155, 153, 147),
# lap siding in the shade (160, 162, 163). On the picture that showed the inside of
# the roof the three were its dark gray, and on one where the turn threw the house
# out of view they were the ground, (186, 182, 175): each fails the shingles' test.)
shingles, stone, lap = mean("one-each/02", box("shingles")), mean("one-each/02", box("stone")), mean("one-each/02", box("lap"))
# The north wall is measured as a share of the house, not a box: on this renderer the
# turn lands a hundred pixels apart from run to run, and a box at one place fell on the
# white siding by the corner while the wall was dressed right (2026-11-19, twice). Cedar
# has more green to it than brick (cedar (129, 98, 70), brick (113, 69, 61)), so the two
# are told apart. As measured: turned round, cedar 0.196 and 0.258 of the house and
# brick none; as opened (the brick front), cedar 0.035 and brick 0.18 to 0.22.
def share(name, box, test):
    im = Image.open(f"{out}/{name}-model.png").convert("RGB").crop(box)
    px = list(im.getdata())
    return round(sum(1 for p in px if test(*p)) / len(px), 3)
cedar = lambda r, g, b: r - b > 40 and g - b > 18 and r > 90
brick = lambda r, g, b: r - b > 35 and r - g > 30 and g - b < 15
house = (360, 480, 1220, 810)
check("one-each: the north wall, turned to (cedar, brick)", (share("one-each/02", house, cedar), share("one-each/02", house, brick)), lambda c: c[0] > 0.10 and c[1] < 0.02, "a tenth of the house or more cedar shingles, and no brick")
check("one-each: the same, as opened (cedar, brick)", (share("one-each/01", house, cedar), share("one-each/01", house, brick)), lambda c: c[0] < 0.08 and c[1] > 0.10, "the brick front: little cedar, a tenth or more brick")
check("one-each: the wainscot under it", stone, lambda c: c[0] - c[2] < 25 and 80 < c[0] < 190, "gray (stone)")
check("one-each: the east wall", lap, lambda c: abs(c[0] - c[2]) < 25 and c[0] > 140, "pale and nearly gray (white lap siding)")
# The sample house: priced, its walls are cedar siding; unpriced, the same place is bare.
p, b = mean("priced/01", box("wall")), mean("bare/01", box("wall"))
# This wall is out of the sun, lit by the sky alone since the house has had a sun and
# a sky (DECISIONS.md call 68): cedar there measures (132, 114, 98), red 34 over blue,
# and the bare wall (156, 158, 159), with no colour to it at all. Each test is set
# between the two and fails on the other's picture: the bare wall is not warm (red 3
# under blue, wanted more than 24 over) and the cedar is not colourless (34, wanted
# under 12). Under the lamps these were "more than 40" and "under 30, and brighter
# than 170"; a wall in shade is no longer that bright.
cedar = lambda c: c[0] - c[2] > 24
plain = lambda c: abs(c[0] - c[2]) < 12 and c[0] > 140
check("priced: a wall of the sample house", p, cedar, "red well over blue (cedar)")
check("bare: the same place with nothing priced", b, plain, "pale, no cladding")
# Proved against each other every run: a test that passed on the wrong picture would
# tell nothing.
check("the cedar test on the bare wall fails", b, lambda c: not cedar(c), "the bare wall not to pass for cedar")
check("the bare test on the cedar wall fails", p, lambda c: not plain(c), "the cedar wall not to pass for bare")
# Its roof: priced, dark standing seam; unpriced, the light gray of a bare plane.
p, b = mean("priced/01", box("roof")), mean("bare/01", box("roof"))
check("priced: its roof", p, lambda c: c[0] < 120, "dark (standing seam)")
check("bare: its roof", b, lambda c: c[0] > 130, "the light gray of a bare plane")
sys.exit(0 if ok else 1)
PY
# (call 492, contract 490T2 point 3) A bare wall is pale and nearly gray too, and passes for white lap siding above. So the east wall is
# read against itself bare, from the same view (demos/places.py).
echo "    one-each: the east wall in its siding (02) against itself with Finishes off (02-bare): seen"
python3 demos/places.py view "$T/view-02.txt" "$T/view-02-bare.txt" || exit 1
python3 -W ignore demos/places.py seen 3 "$OUT/one-each/02-model.png" "$OUT/one-each/02-bare-model.png" "$T" lap-south lap-north || exit 1
echo "  PASS: three jobs opened and pictured; the walls and roofs in the pictures are the colors of what is priced on them, and bare where nothing is"
echo "  The pictures are the evidence: read them."
