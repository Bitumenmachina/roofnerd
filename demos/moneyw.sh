#!/usr/bin/env bash
# What the window says when money is at stake (DECISIONS.md calls 90 and 91): a roof
# drawn from its footprint is on the verify-in-field list with its dollars and is
# measured off it; a labor line is added to a wall; the wall is deleted and what was
# priced on it is said; a markup typed ten times too large is answered.
# Run from the repository root:  xvfb-run -a -s "-screen 0 2500x980x24" demos/moneyw.sh
#
# It drives the real program with a real pointer and keyboard. The job and every price
# are made up (no real job data). Every step fails the script if the program does not
# do what the step says. The figures are worked by hand in the comments and in
# STATUS.md ("The money path in the window").
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/moneyw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/moneyw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/money}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
A=(--status Assumed --source "scaled off a made-up plan")
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1" | head -1; }
says() { grep -qF -- "$2" <<<"$3" || { echo "FAIL: $1: not said: $2"; echo "$3" | head -60; exit 1; }; printf '    %s\n' "$2"; }

echo "== The job: 24 ft by 16 ft, 9 ft walls, a hip roof scaled off a plan; board on the south wall, underlayment on the south plane =="
"$P" new "$J" "The money path (not a real job)" >/dev/null
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
read -r SOUTH _ <<<"$("$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
"$P" roof "$J" "Main roof" --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "9 ft" "${A[@]}" >/dev/null
ALL="$("$P" show "$J")"
ROOF="$(awk '$2=="Main" && $3=="roof"{print $1; exit}' <<<"$ALL")"
PLANE="$(awk -v r="$ROOF" '$1==r{on=1} on&&$2=="plane"&&$3=="1"{print $1; exit}' <<<"$ALL")"
ROOT="$(grep -oE 'job-[0-9]+' <<<"$ALL" | head -1)"
"$P" line "$J" "$SOUTH" "Gypsum board, hung and finished" net_area --cost-type material --division 9 >/dev/null
"$P" set "$J" "$SOUTH" unit_cost '$2.00/SF' --line "Gypsum board, hung and finished" --status Known --source "made-up price" >/dev/null
"$P" line "$J" "$PLANE" "Underlayment" surface_area --cost-type material --division 7 >/dev/null
"$P" set "$J" "$PLANE" unit_cost '$0.50/SF' --line "Underlayment" --status Known --source "made-up price" >/dev/null
"$P" set "$J" "$ROOT" overhead 20 --status Known --source "made-up markup" >/dev/null
"$P" set "$J" "$ROOT" profit 10 --status Known --source "made-up markup" >/dev/null
"$P" check "$J"
cp "$J" "$T/before.json"
BEFORE="$("$P" estimate "$J" | tr -s ' ')"; VIF="$("$P" vif "$J")"
# The south wall is 24 by 9, 24.5 LF on its outside face (call 511): 220.5 SF at $2.00 is $441.00 (216 SF, $432.00 on its center line). The south plane stands on the
# 24 ft eave: on plan (24 + 8) / 2 x 8 = 128 SF; at 6:12 the slope factor is the root
# of 1.25, 1.118034: 143.1084 SF at $0.50 is $71.55. Job cost 512.55; overhead at 20 %
# 102.51; profit at 10 % of 615.07, 61.51; price 676.57. The roof is Assumed, so the
# price is flagged.
says "the board" "Gypsum board, hung and finished 220.50 SF \$2.00/SF \$441.00" "$BEFORE"
says "the underlayment" "Underlayment ~143.1084 SF \$0.50/SF ~\$71.55" "$BEFORE"
says "the price, flagged" "PRICE ~\$676.57" "$BEFORE"
# Two rows are the roof's while it is as scaled, and each says in its head what it asks (contract 533C point 2, call 534):
# the plane's dollars are on "footprint and pitch"; where the eave meets the walls moves the wall's board and the plane's
# underlayment both, 441.00 + 71.55 = 512.55 on 2 lines.
says "the roof is a question, with the plane's dollars" "Main roof: footprint and pitch [$ROOF] (roof): ~\$71.55, 1 line" "$VIF"
says "the eave at the walls is a question, with the board's dollars and the plane's" "Main roof: eave at the walls [$ROOF] (roof): ~\$512.55, 2 lines" "$VIF"

echo
echo "== The session: the roof from the list, measured and checked; a labor line; the wall deleted; a markup typed too large =="
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
keep_map() { sleep 1.5; cp "\$T/map.txt" "\$T/map-\$1.txt"; }
open_window "$J"
sheet "VIF list"                        # what there is to verify, by the dollars riding on each
sheet "Verify Main roof"                # the roof's row: the roof is selected in the model window
shot                                    # 01 the roof on the list with \$71.55 riding; its values say Measure and Check
on "Eave height"                        # Eave height: Measure
laser "9' 2\"" Return                   # shot at the eave
shot                                    # 02 the eave height Known; the roof solved again
on "Footprint"; laser "same" Return     # Footprint: Check
on "Edge 1"; laser "same" Return        # each edge's pitch: Check
on "Edge 2"; laser "same" Return
on "Edge 3"; laser "same" Return
on "Edge 4"; laser "same" Return
sheet "Estimate"
shot                                    # 03 nothing left to verify on the roof: the underlayment is Known
sheet_at "Unit cost of Gypsum board, hung and finished on wall 1"; sleep 2   # the wall, by its line on the sheet
esc
on "Add line item"; sleep 3             # labor on the wall
xdotool type --delay 250 "Hang the board"; drawn_for 3 1
on "Priced by net area"; sleep 3
xdotool type --delay 250 "labor at 40 SF/hr"; drawn_for 3 1
xdotool key Return; drawn_for 3 5
focus
shot; keep_map 04                       # 04 the wall has a labor line: 5.5125 hr, no price yet
on "Delete"; sleep 4                    # the wall deleted
shot                                    # 05 what went with it is said
sheet_at "Overhead percent" 4; sleep 2  # overhead, 10 % typed as a decimal (call 452, W9)
xdotool type --delay 300 "0.10"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
focus
sheet_at "Overhead percent" 4; sleep 2  # overhead, typed ten times too large
xdotool type --delay 300 "200"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
focus
shot                                    # 06 taken, and answered
sheet_at "Overhead percent" 4; sleep 2
xdotool type --delay 300 "20"; drawn_for 3 2; xdotool key Return; drawn_for 3 4
focus
xdotool key F2; drawn_for 3 3                 # save
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
ls "$OUT" | tr '\n' ' '; echo
for n in 01 02 03 04 05 06; do
  [ "$OUT/$n-model.png" -nt "$T/before.json" ] && [ "$OUT/$n-sheet.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n of both windows from this run"; exit 1; }
done
echo "  12 pictures saved to $OUT (model and sheet, after each of 6 steps)"

echo
echo "== What the program said as it went =="
# Every message the window gave, in the words on the screen (crates/app/src/map.rs).
LOG="$(cat "$T/map.txt.said")"
says "the eave, measured at the roof" "eave height is 9' 2\", measured (it was 9 ft, Assumed" "$LOG"
# The wall carried the board, \$441.00, and the labor line added a moment before, which
# had hours and no price.
says "the delete" "2 cost lines went with it: \$441.00 is out of the job cost (1 of them had no price yet)." "$LOG"
says "a markup typed as a decimal" "overhead set to 0.10 %. 0.10 % is a tenth of one percent. If 10 % was meant, enter 10." "$LOG"
says "the markup" "overhead set to 200.00 %. That is more than what it is a percentage of. If 20 % was meant, enter 20 in place of 200." "$LOG"

echo
echo "== What the window said of the wall with one line of its two priced (demos/moneyw.md, m1 and m2) =="
# The board alone is priced: 24.5 x 9 = 220.5 SF at \$2.00, \$441.00; the labor line has 5.5125 hr and no price.
words() { awk -F'\t' -v w="$1" '$1=="text" && $2==w {print $3}' "$T/map-04.txt"; }
COST="$(words model | grep -A3 -xF Cost | tr '\n' '|')"
says "m1, the wall's cost" 'Cost|$441.00|1 line, no price' "$COST"
says "m2, the price" "1 line, no price" "$(words model)"

echo
echo "== What the session left in the saved job =="
"$P" check "$J"
AFTER="$("$P" estimate "$J" | tr -s ' ')"; VIF="$("$P" vif "$J")"
if grep -qF "Gypsum board" <<<"$AFTER"; then echo "FAIL: the deleted wall's line is still in the estimate"; exit 1; fi
echo "    the wall's lines are gone from the estimate"
# The roof is Known now: 143.1084 SF at \$0.50 is \$71.55, no longer flagged. Overhead
# typed in the window at 20 % is Assumed: 14.31. Profit at 10 % of 85.86 is 8.59. Price 94.45.
says "the underlayment, Known" "Underlayment 143.1084 SF \$0.50/SF \$71.55" "$AFTER"
says "overhead, as typed last" "Overhead at ~20% ~\$14.31" "$AFTER"
says "the price" "PRICE ~\$94.45" "$AFTER"
# The roof's own figures ask nothing now. One row stays (contract 487R2, call 496): the eave was shot at 9 ft 2 in and
# the walls stand 9 ft. They are drawn on their center lines and the eave line over those, so at their outside face, 3 in out, the
# roof is 3 x 6/12 = 1 1/2 in lower than its eave: 9 ft 1/2 in, 1/2 in above the walls' top (call 505), and the plane's $71.55
# rides on it until the two meet.
ROWS="$(awk '/^  [^ ]/{on = index($0, "Main roof [") > 0} on && /^      /' <<<"$VIF")"
if [ "$(grep -c . <<<"$ROWS")" != 1 ] || ! grep -qF "roof 1/2 in above the walls' top: 9 ft 1/2 in at the outside face, top at 9 ft" <<<"$ROWS"; then echo "FAIL: the roof's row on the verify-in-field list is not the one thing left, the roof above the walls' top"; echo "$VIF"; exit 1; fi
echo "    the roof's own figures are off the verify-in-field list; one thing is left:$(sed 's/^ */ /' <<<"$ROWS")"
grep -qE "Main roof \[$ROOF\] \(roof\): ~?\\\$71\.55, 1 line" <<<"$VIF" || { echo "FAIL: the plane's dollars do not ride on the roof's row"; echo "$VIF"; exit 1; }
echo "    the plane's \$71.55 rides on it, 1 line"
python3 - "$J" "$ROOF" <<'PY'
import sys, json
d = {e["path"]: e for e in json.load(open(sys.argv[1]))["data"]}
fp = d[sys.argv[2]]["attributes"]["pl::footprint"]
eave = fp["eave_height"]
print("    in the file: eave height %s %s, %s; footprint %s; edges %s" % (eave["value"], eave["unit"], eave["status"], fp["points"]["status"], [e["status"] for e in fp["edges"]]))
ok = eave["value"] == [9.0, 2.0] and eave["status"] == "Known" and fp["points"]["status"] == "Known" and all(e["status"] == "Known" for e in fp["edges"])
sys.exit(0 if ok else 1)
PY
echo "  PASS: a roof was measured off the verify-in-field list from the window, a labor line was added to a wall, the wall's delete said what went with it to the cent, a markup ten times too large was answered, and the saved job says the same"
