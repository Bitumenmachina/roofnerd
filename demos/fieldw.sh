#!/usr/bin/env bash
# Field entry in the application. The job is the one demos/field.sh starts from, as a
# tracing leaves it: two clashes that are questions, and a wall whose price is flagged.
# Then, in the window, what a veteran measures on site is put on the job: the level is
# picked from the verify-in-field list and its floor and its height on the right; the duct is picked on the
# plan and its place, its type and its height on the right. Each reading is typed in one
# burst, the way a laser in keyboard mode types it, and ended by the Tab or the Enter the
# laser sends. The sheet's price changes when the level height is measured; the Clashes
# tab goes from two questions to one finding when the duct's underside is shot.
# Then the saved job is set against the same measurements made at the command line.
# Run from the repository root:  demos/fieldw.sh [folder for the pictures]
#
# It drives the real program with a real pointer and keyboard and has the program save a
# picture of both windows after each step. Here it runs on a virtual display, which needs
# Xvfb, xdotool and a Vulkan driver (Mesa's software one will do). The job is made up.
# Every step fails the script if the program does not do what it says. The figures are
# worked by hand in STATUS.md ("Field entry") and in demos/field.sh.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/fieldw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/fieldw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/field}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
says() { grep -qF -- "$2" "$3" || { echo "FAIL: $1: not said: $2"; cat "$3"; exit 1; }; printf '    %s\n' "$2"; }

echo "== The job, as a tracing leaves it =="
eval "$(demos/field-job.sh "$J")"
"$P" clashes "$J" > "$T/before.txt"; "$P" estimate "$J" | tr -s ' ' > "$T/sheet-before.txt"
says "two questions" "Hard clashes: 2 (2 to verify)" "$T/before.txt"
says "the price, flagged" "PRICE ~\$628.69" "$T/sheet-before.txt"
cp "$J" "$T/before.json"

echo
echo "== The session: the floor, the level height, the duct's place, its type and its underside =="
# The model window is 1600 by 960 with the sheet to its right. On the right-hand panel a
# value's row is clicked anywhere; the rows below one that has been marked sit a line
# lower, because its source has grown a note.
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
open_window "$J"
xdotool key t; drawn_for 3 6                  # the plan
sheet "VIF list"                        # what there is to verify, by the dollars riding on each
sheet "Verify ground"                   # its first row: the ground level is selected in the model window, and on show
shot                                    # 01 five questions; \$529.20 rides on each level; the ground level's values say Measure
sheet "Estimate"                        # the sheet's Estimate tab
shot                                    # 02 before: the level's values Assumed, the price flagged
on "Elevation"                          # its floor (Elevation): Measure
shot                                    # 03 what is asked for
laser "same" Return                     # it is the floor everything is measured from
on "Level height"                       # Level height: Measure
laser "8'10\"1/2" Tab                   # floor to floor, as the laser types it, ended by Tab
shot                                    # 04 the level height Known, the floor above moved, the price changed
sheet "Clashes"                         # the sheet's Clashes tab
at 5.76 8                           # the duct, on the plan
shot                                    # 05 the duct's values, and two clashes to verify
on "Type"                               # Type: Check
laser "same" Return
on "Line on the plan"                   # Line on the plan: Check
laser "same, JM" Return                 # and who looked
on "Height above its level"             # Height above its level: Measure
xdotool type --delay 120 "bottom "      # the person says where the shot is to
laser "7'10\"3/4" Return                # the laser, to the duct's underside
shot                                    # 06 one clash, a finding
sheet "VIF list"                        # what is left to verify
shot                                    # 07 one question: the upper level's own floor-to-floor, with no dollars riding
xdotool key F2; drawn_for 3 3                 # save
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1200 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
ls "$OUT" | tr '\n' ' '; echo
for n in 01 02 03 04 05 06 07; do
  [ "$OUT/$n-model.png" -nt "$T/before.json" ] && [ "$OUT/$n-sheet.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n of both windows from this run"; exit 1; }
done
echo "  14 pictures saved to $OUT (model and sheet, after each of 7 steps)"

echo
echo "== What the session left in the saved job =="
"$P" check "$J"
"$P" clashes "$J" --clearance "2 in" > "$T/after.txt"; "$P" estimate "$J" | tr -s ' ' > "$T/sheet-after.txt"; "$P" show "$J" > "$T/show.txt"
# 24.5 ft, its outside face (call 511), by 8 ft 10 1/2 in: 217.44 SF, $521.85; with overhead and profit, $619.96. No flag.
says "the wall" "Drywall, hung and finished 217.4375 SF \$2.40/SF \$521.85" "$T/sheet-after.txt"
says "the price" "PRICE \$619.96" "$T/sheet-after.txt"
# Pipe A is 3/4 in clear of the duct's underside; pipe B is in the duct by 2 1/4 in, and
# everything that rests on is Known.
says "one finding" "Hard clashes: 1 (1 Known)" "$T/after.txt"
says "which" "overlap 2 1/4 in" "$T/after.txt"
says "the other, clear" "3/4 in apart" "$T/after.txt"
says "the level height" "level height     8' 10 1/2\"" "$T/show.txt"
says "the duct's underside" "height above its level 7' 10 3/4\"" "$T/show.txt"
says "held to its bottom" "height is to its bottom" "$T/show.txt"
python3 - "$J" "$GROUND" "$UPPER" "$DUCT" <<'PY'
import sys, json
data = json.load(open(sys.argv[1]))["data"]
ground, upper, duct = (next(e for e in data if e["path"] == p)["attributes"] for p in sys.argv[2:5])
want = [
    ("the floor", ground["pl::level"]["elevation"], "Known", "scaled off a made-up plan; found as drawn (checked on site)"),
    ("the level height", ground["pl::level"]["height"], "Known", "measured on site"),
    ("the floor above", upper["pl::level"]["elevation"], "Known", "ground's floor and its level height (measured on site)"),
    ("the duct's type", duct["pl::segment"]["type"], "Known", "scaled off a made-up plan; found as drawn (checked on site)"),
    ("the duct's line", duct["pl::segment"]["line"], "Known", "scaled off a made-up plan; found as drawn (checked on site: JM)"),
    ("the duct's height", duct["pl::segment"]["offset"], "Known", "measured on site"),
]
for what, value, status, source in want:
    if (value["status"], value["source"]) != (status, source):
        print(f"FAIL: {what} is {value['status']}, {value['source']!r}; wanted {status}, {source!r}"); sys.exit(1)
if upper["pl::level"]["height"]["status"] != "Assumed":
    print("FAIL: the upper level's own height was not measured and is no longer Assumed"); sys.exit(1)
print("    six values Known, each saying it was measured or checked on site; the upper level's own height still Assumed")
PY

echo
echo "== The same measurements at the command line give the same figures =="
C="$T/twin.json"; cp "$T/before.json" "$C"
"$P" measure "$C" "$GROUND" elevation same --source "checked on site" >/dev/null
"$P" measure "$C" "$GROUND" "level height" "8'10\"1/2" --source "measured on site" >/dev/null
"$P" measure "$C" "$DUCT" type same --source "checked on site" >/dev/null
"$P" measure "$C" "$DUCT" "line on the plan" same --source "checked on site: JM" >/dev/null
"$P" measure "$C" "$DUCT" "height above its level" "7'10\"3/4" --to bottom --source "measured on site" > "$T/last.txt"
cmp "$C" "$J" && echo "    the job saved by the window is byte for byte the job the command line makes"

echo
echo "== The window said what that reading did to the clashes, in the command line's words (call 573) =="
grep -E "^  clash " "$T/last.txt" | sed 's/^  //' > "$T/clash-lines.txt"
[ "$(wc -l < "$T/clash-lines.txt")" -ge 2 ] || { echo "FAIL: the command line said fewer than 2 lines of the clashes"; cat "$T/last.txt"; exit 1; }
while IFS= read -r line; do
  grep -qF -- "$line" "$T/map.txt.said" || { echo "FAIL: the window did not say: $line"; grep -F "clash" "$T/map.txt.said" | tail -6; exit 1; }
  printf '    %s\n' "$line"
done < "$T/clash-lines.txt"
echo "  PASS: values were measured and checked in the window as a laser types them, the price and the clashes followed, and the saved job says the same"
