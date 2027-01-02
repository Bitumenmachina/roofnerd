#!/usr/bin/env bash
# Pricing from the window with the sample assemblies: a made-up house with nothing
# priced is opened; the sample assemblies are brought in with one click; a wall is given
# an assembly from the list of those that go on a wall, then changed to another; a price
# is typed on the sheet; and the saved job is read back.
# Run from the repository root:  demos/pricew.sh [folder for the pictures]
#
# It drives the real program with a real pointer and keyboard and has the program save a
# picture of both windows after each step. Here it runs on a virtual display, which needs
# Xvfb, xdotool and a Vulkan driver (Mesa's software one will do). The job and the price
# are made up. Every step fails the script if the program does not do what it says. The
# figures are worked by hand in the comments and in STATUS.md ("Pricing from the window").
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/pricew.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/pricew.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/price}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1" | head -1; }

echo "== The house, with nothing priced and no assembly in the job =="
"$P" new "$J" "Priced in the window (not a real job)"
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
DT="$(made "$("$P" type "$J" door "door 3 ft" --width "3 ft" --height "7 ft" "${K[@]}")")"
NT="$(made "$("$P" type "$J" window "window 3 ft" --width "3 ft" --height "5 ft" "${K[@]}")")"
read -r SOUTH EAST NORTH WEST <<<"$("$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
"$P" door "$J" "$SOUTH" "$DT" --offset "6 ft" --sill "0 ft" "${K[@]}" >/dev/null
"$P" window "$J" "$SOUTH" "$NT" --offset "18 ft" --sill "2.5 ft" "${K[@]}" >/dev/null
"$P" roof "$J" "Main roof" --points "-1,-1 25,-1 25,17 -1,17" --pitch 8:12 --eave-height "9 ft" "${K[@]}" >/dev/null
"$P" check "$J"
cp "$J" "$T/before.json"

echo
echo "== The session: Sample assemblies; the south wall; Assembly; lap siding, then brick; a price on the sheet; save =="
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
export MODEL_ORIGIN="12 8"                # the middle of the house on plan (the roof's edge is 1 ft out)
open_window "$J"
# Call 250: the south wall between its door (4.5 to 7.5 ft) and its window (16.5 to 19.5 ft), on its outer face (0.25 ft south of the wall's line): a place to click
# (11.4 ft east, 3.5 ft up) and the patch the pictures are read at (from 9.4 ft east and 2.35 ft up to 14.5 ft east and 4.4 ft up), from the view as opened.
place_box wall 9.4 -0.25 2.35 14.5 -0.25 4.4
place_box low 8.5 -0.25 1 11 -0.25 3        # (call 492, contract 490T2 point 2) two more places of the same face, low by the door and high by the window
place_box high 13 -0.25 5 16 -0.25 7
place_xy 11.4 -0.25 3.5; WX=\$PX; WY=\$PY
shot                                    # 01 as opened: a bare house
grep -P '^model\tTag ' "\$BUILDOS_MAP" > "\$T/tags-01.txt" || : > "\$T/tags-01.txt"   # the roof's tags as it opened (call 279, demos/tagsw.md)
on "Sample assemblies"; park
shot                                    # 02 the sample assemblies brought in
click \$WX \$WY                          # the south wall, between its door and its window
on "Assembly"; park
shot                                    # 03 the assemblies that go on a wall, listed
on "Assembly Exterior wall, 2x6, lap siding"; park
shot                                    # 04 lap siding: its lines, five of them labor, and the wall drawn in it
on "Assembly"
on "Assembly Exterior wall, 2x6, brick veneer"; park
shot                                    # 05 changed to brick: what came off is said, and the wall is brick
sheet_at "Unit cost of Brick veneer on wall 1"; sleep 2
xdotool type --delay 300 "24"; drawn_for 3 2
shot                                    # 06 the brick's price being typed on its line of the sheet
xdotool key Return; drawn_for 3 4
focus
shot                                    # 07 priced: the sheet by division
sheet_at "Production rate of Frame and sheathe the wall on wall 1"; sleep 2
xdotool type --delay 300 "40 SF/hr"; drawn_for 3 2
xdotool key Return; drawn_for 3 4
focus
shot                                    # 08 the framing labor given its production rate: it has hours
# Call 571: a unit cost far from the one it replaces is held. 2400 for 24 is 100 times: held, and Enter again takes it.
sheet_at "Unit cost of Brick veneer on wall 1"; sleep 2
xdotool type --delay 300 "2400"; drawn_for 3 2
xdotool key Return; drawn_for 3 4
shot                                    # 09 held: nothing is set and the field is still open
xdotool key Return; drawn_for 3 4
focus
shot                                    # 10 entered again: taken
# And back: 24 is 1/100 of 2,400, held the same way, and taken.
sheet_at "Unit cost of Brick veneer on wall 1"; sleep 2
xdotool type --delay 300 "24"; drawn_for 3 2
xdotool key Return; drawn_for 3 4
xdotool key Return; drawn_for 3 4
focus
shot                                    # 11 the brick at \$24.00 again
xdotool key F2; drawn_for 3 3                 # save
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1200 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
ls "$OUT" | tr '\n' ' '; echo
for n in 01 02 03 04 05 06 07 08 09 10 11; do
  [ "$OUT/$n-model.png" -nt "$T/before.json" ] && [ "$OUT/$n-sheet.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n of both windows from this run"; exit 1; }
done
echo "  22 pictures saved to $OUT (model and sheet, after each of 11 steps)"

echo
echo "== The roof planes' tags as it opened (call 279, demos/tagsw.md) =="
# A hip roof over 26 ft by 18 ft at 8:12: the slope factor is the root of 1 + (8/12)^2, 1.20185. Each end is a
# triangle 18 wide and 9 deep, 81 SF on plan, 97 SF on the slope; each side (468 - 162) / 2 = 153 SF on plan, 184 SF.
WANT=$'Tag Plane 1, 184 SF, 8:12\nTag Plane 4, 97 SF, 8:12'
HAVE="$(grep -cFx -f <(printf '%s\n' "$WANT") <(cut -f2 "$T/tags-01.txt" | sort -u) || :)"
echo "    the map's tags: $(cut -f2 "$T/tags-01.txt" | paste -sd ';' -)"
echo "    wanted rows on the map: ${HAVE:-0} of 2"
[ "${HAVE:-0}" = 2 ] || { echo "FAIL: the roof planes' tags are not on the map as \"Tag Plane 1, 184 SF, 8:12\" and \"Tag Plane 4, 97 SF, 8:12\""; exit 1; }
BARE="$(cut -f2 "$T/tags-01.txt" | grep -cP '^Tag [0-9]+ ' || :)"
echo "    rows named Tag, a bare number and a space: ${BARE:-0}"
[ "${BARE:-0}" = 0 ] || { echo "FAIL: a tag on the map is a bare number before its area"; exit 1; }

echo
echo "== A unit cost far from the one it replaces was held, and taken when entered again (call 571) =="
SAID="$(cat "$T/map.txt.said")"
for want in "Held: \$2,400.00/SF is 100 times the job's \$24.00/SF. Enter again to take it." "unit cost of \"Brick veneer\" set to \$2,400.00." "Held: \$24.00/SF is 1/100 of the job's \$2,400.00/SF. Enter again to take it."; do
  grep -qF -- "$want" <<<"$SAID" || { echo "FAIL: the window did not say: $want"; tail -8 <<<"$SAID"; exit 1; }
  printf '    %s\n' "$want"
done

echo
echo "== What the session left in the saved job =="
"$P" check "$J"
OUT_TEXT="$("$P" estimate "$J" | tr -s ' ')"
says() { grep -qF -- "$2" <<<"$3" || { echo "FAIL: $1: not said: $2"; echo "$3" | head -60; exit 1; }; printf '    %s\n' "$2"; }
# The south wall's outside face (call 464; the figures moved with call 483's as-built, 464F): the
# wall is 24 ft on its line and 6 in thick, and stands alone, so its outside face runs 24.5 ft.
# 24.5 by 9 is 220.5 SF, less a 21 SF door and a 15 SF window, 184.5 SF; at $24.00, $4,428.00.
# (It was 180.00 SF and $4,320.00 on the wall's line.) Typed in the window, so Assumed.
says "the brick, priced" "Brick veneer [Subcontract] 184.50 SF ~\$24.00/SF ~\$4,428.00" "$OUT_TEXT"
says "in Division 4" " 4 Masonry ~\$4,428.00 1 line" "$OUT_TEXT"
# The wall is 24 ft on its center line in a ring of 6 in walls: 24.5 LF at its outside face, by 9, 220.5 SF (call 527; 216 on the
# center line before call 521). At 40 SF/hr, 5.5125 hr. It has no wage yet, so no dollars.
says "the framing labor has hours" "Frame and sheathe the wall ~5.5125 hr no price" "$OUT_TEXT"
if grep -qF "Hang the siding" <<<"$OUT_TEXT"; then echo "FAIL: the siding's labor is still on the wall"; exit 1; fi
if grep -qF "Lap siding" <<<"$OUT_TEXT"; then echo "FAIL: the lap siding line is still on the wall"; exit 1; fi
echo "    no Lap siding line is left on it"
python3 - "$J" "$SOUTH" <<'PY'
import sys, json
d = {e["path"]: e for e in json.load(open(sys.argv[1]))["data"]}
wall = d[sys.argv[2]]["attributes"]
lines = [l["description"] for l in wall["pl::cost"]["lines"]]
assemblies = sum(1 for e in d.values() if e["attributes"].get("pl::class") == "Condition")
is_now = wall["pl::condition"]
print("    in the file: %d assemblies; the south wall is %r (%s) with %d lines" % (assemblies, is_now["value"], is_now["status"], len(lines)))
# 41 starter assemblies: 34 when this was written, 37 with call 159 (taking down a partition), 40 with
# call 164 (a beam, a post, a pad footing), 41 with call 185 (rake trim), 42 with call 196 (Bought and set), 43 with call 402 (the 2x6 partition), 45 with contract 410B (the two ceilings), 47 with contract 410D (the ceiling under a roof, the roof edges: call 441). The
# count was left behind because no window demonstration was rerun when the library grew (call 430: twice now).
ok = assemblies == 47 and is_now["value"] == "Exterior wall, 2x6, brick veneer" and is_now["status"] == "Assumed"
# Framing, sheathing, barrier, insulation, drywall, what a finisher buys beside the board (compound, tape,
# screws and primer: contract 410C), paint, the framing labor and the finish trades' labor (contract 410B), which the
# two assemblies share; then brick and its ties. The siding and its labor are gone.
ok = ok and lines == ["Studs, 2x6 at 16 in", "Plates, 2x6", "Headers, two 2x10", "Rough sills, 2x6", "Wall sheathing", "Weather barrier", "Batt insulation", "Drywall, inside face", "Joint compound", "Joint tape", "Drywall screws", "Primer, one coat", "Paint, inside face, two coats", "Frame and sheathe the wall", "Insulate the wall", "Hang and finish drywall", "Paint the inside face", "Brick veneer", "Brick ties and flashing"]
if not ok:
    print("FAIL: wanted 47 starter assemblies and the brick assembly's nineteen lines, the shared ones first:", assemblies, lines); sys.exit(1)
PY
says "the house is dressed in it" "($SOUTH): brick veneer, on its south face (the line \"Brick veneer\")" "$("$P" finishes "$J")"

echo
echo "== What the pictures hold, measured =="
python3 - "$OUT" "$T" <<'PY'
import sys
from PIL import Image
out = sys.argv[1]
BOX = tuple(map(int, open(f"{sys.argv[2]}/box-wall").read().split()))   # the patch of the south wall (call 250)
def mean(name, box):
    px = list(Image.open(f"{out}/{name}-model.png").convert("RGB").crop(box).getdata())
    return tuple(round(sum(p[i] for p in px) / len(px)) for i in range(3))
ok = True
for name, what, test, want in [
    ("01", "bare", lambda c: abs(c[0] - c[2]) < 30 and c[0] > 150, "pale: nothing on it"),
    ("04", "lap siding", lambda c: abs(c[0] - c[2]) < 45 and c[0] > 150, "pale: lap siding in its own color"),
    ("05", "brick veneer", lambda c: c[0] - c[1] > 30 and c[0] - c[2] > 30, "red well over green and blue"),
]:
    c = mean(name, BOX)
    good = test(c); ok = ok and good
    print("    picture %s, the south wall (%s): %s  %s" % (name, what, c, "as wanted" if good else "FAIL: wanted " + want))
sys.exit(0 if ok else 1)
PY
# (call 492, contract 490T2 point 2) A bare wall is pale too, and passes for lap siding above. So the wall is read against itself bare
# (demos/places.py): picked with nothing on it (03) it is as it opened (01), and with lap siding (04) it is not.
echo "    the wall picked, nothing on it (03), against the bare house (01): as it was"
python3 -W ignore demos/places.py same 3 "$OUT/01-model.png" "$OUT/03-model.png" "$T" wall low high || exit 1
echo "    the wall in lap siding (04), against the bare house (01): seen"
python3 -W ignore demos/places.py seen 3 "$OUT/01-model.png" "$OUT/04-model.png" "$T" wall low high || exit 1
echo "  PASS: the sample assemblies were brought in with one click, a wall was given one from the list and changed to another, a price and a production rate were typed on the sheet, and the saved job has the brick assembly's lines, the price and its division"
