#!/usr/bin/env bash
# Priced work taken off in the window, and what the window says of the money (DECISIONS.md
# calls 91, 95 and 103): a wall's assembly changed for another, with a priced line coming
# off; then a hip end of a priced roof made a gable, which drops a plane and its lines
# and makes the two planes beside it bigger.
# Run from the repository root:  demos/gablew.sh [folder for the pictures]
#
# It drives the real program with a real pointer and keyboard. The job and every price
# are made up (no real job data). Every step fails the script if the program does not
# do what the step says. The figures are worked by hand in the comments and in
# STATUS.md ("Priced work taken off, in the window").
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/gablew.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/gablew.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/gablew}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1" | head -1; }
says() { grep -qF -- "$2" <<<"$3" || { echo "FAIL: $1: not said: $2"; echo "$3" | head -60; exit 1; }; printf '    %s\n' "$2"; }

echo "== The job: 24 ft by 16 ft, 9 ft walls, a hip roof at 6:12; siding on the south wall and shingles on the roof, priced =="
"$P" new "$J" "Priced work taken off (not a real job)" >/dev/null
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
read -r SOUTH _ <<<"$("$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
"$P" roof "$J" "Main roof" --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "9 ft" --status Assumed --source "scaled off a made-up plan" >/dev/null
"$P" import assemblies "$J" starter >/dev/null
"$P" apply "$J" "$SOUTH" "Exterior wall, 2x6, lap siding" --source "the starter library" >/dev/null
"$P" set "$J" "$SOUTH" unit_cost '$4.00/SF' --line "Lap siding" --status Known --source "made-up price" >/dev/null
ALL="$("$P" show "$J")"
for n in 1 2 3 4; do
  PL="$(awk -v n="$n" '$2=="plane" && $3==n {print $1; exit}' <<<"$ALL")"
  "$P" apply "$J" "$PL" "Asphalt shingle roof" --source "the starter library" >/dev/null
  "$P" set "$J" "$PL" unit_cost '$100.00/SQ' --line "Asphalt shingles" --status Known --source "made-up price" >/dev/null
done
"$P" check "$J"
cp "$J" "$T/before.json"
BEFORE="$("$P" estimate "$J" | tr -s ' ')"
# The south wall is 24 by 9, 24.5 LF on its outside face (call 464), 220.50 SF, bought with 10 % waste (contract 452B2)
# 242.55 SF: siding at $4.00 is $970.20 (216.00 SF, $864.00 before both). The roof: on plan the
# planes on the 24 ft eaves are (24 + 8) / 2 x 8 = 128 SF and those on the 16 ft eaves
# 16 x 8 / 2 = 64 SF; at 6:12 the slope factor is 1.118034: 143.1084 SF and 71.5542
# SF, 1.4311 SQ and 0.7155 SQ, bought by the bundle at 3 to the square with 15 % waste (contract 452B2): x 1.15 x 3 = 4.9374 and
# 2.4684 bundles, each plane its share. $100.00 by the square is $33.3333 a bundle: $164.58 and $82.28 ($143.11 and $71.55
# before). Two of each: $493.72; 14.8116 bundles, 15 bought once for the roof.
# Job cost 970.20 + 493.72 = 1,463.92 (1,293.32 before). The roof is Assumed, so the total is flagged.
# Call 192 (ruled by the lead, 2026-11-24): the starter siding is priced on the wall's face and its gable. This wall
# is under an eave of a roof that is Assumed, so "no gable" is as sure as that roof and the siding's quantity and its
# dollars read Assumed (~) where they read Known. The figures were as they were by that call.
says "the siding" "Lap siding ~242.55 SF \$4.00/SF ~\$970.20" "$BEFORE"
[ "$(grep -cF "Asphalt shingles ~4.9374 bundles ~\$33.3333/bundle ~\$164.58" <<<"$BEFORE")" = 2 ] && [ "$(grep -cF "Asphalt shingles ~2.4684 bundles ~\$33.3333/bundle ~\$82.28" <<<"$BEFORE")" = 2 ] || { echo "FAIL: the shingles are not \$164.58 on two planes and \$82.28 on two"; echo "$BEFORE" | head -60; exit 1; }
echo "    shingles: \$164.58 on two planes, \$82.28 on two"
says "the job cost" "~\$1,463.92" "$BEFORE"

echo
echo "== The session: the wall's assembly changed to brick; the east hip made a gable =="
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
open_window "$J"
sleep 8; park
sheet "Estimate"
sheet_at "Unit cost of Lap siding on wall 1"; sleep 2   # the wall, by its priced line
esc
shot                                     # 01 the wall with its siding priced
on "Assembly"; sleep 4
on "Assembly Exterior wall, 2x6, brick veneer"; sleep 6
shot                                     # 02 brick: the siding's lines came off, and their dollars are said
sheet_at "Unit cost of Asphalt shingles on plane 2"; sleep 2   # the east plane, by its priced line
esc
shot                                     # 03 the east hip plane selected
on "Gable"; sleep 8
shot                                     # 04 a gable: three planes; what went, and the job cost before and after
xdotool key F2; drawn_for 3 3                  # save
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
ls "$OUT" | tr '\n' ' '; echo
for n in 01 02 03 04; do
  [ "$OUT/$n-model.png" -nt "$T/before.json" ] && [ "$OUT/$n-sheet.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n of both windows from this run"; exit 1; }
done
echo "  8 pictures saved to $OUT (model and sheet, after each of 4 steps)"

echo
echo "== What the program said as it went =="
# Every message the window gave, in the words on the screen (crates/app/src/map.rs).
LOG="$(cat "$T/map.txt.said")"
# Brick for lap siding: the two assemblies share the framing, the sheathing, the
# barrier, the insulation, the board, the paint and the framing labor. Lap siding and
# the labor of hanging it come off: the siding was $970.20 and its labor had no price.
# (A name in quotes is said as it is kept, "2x6": only words outside quotes are respelled.)
says "the assembly changed" "is now \"Exterior wall, 2x6, brick veneer\"" "$LOG"
# Call 185 added an unpriced "Corner boards" line to the starter lap siding, so two unpriced lines come off where one did;
# the dollars out are unchanged (ruled by the lead 2026-11-24).
says "what came off, in dollars" "\$970.20 is out of the job cost (2 of them had no price yet)." "$LOG"
# The east plane goes with its five lines, of which the shingles were priced: $82.28 (71.55 by the square, before contract 452B2).
# The planes on the long eaves now run to the east wall: on plan (24 + 16) / 2 x 8 =
# 160 SF each, 178.8854 SF on the slope, 1.7889 SQ, x 1.15 = 2.0572, x 3 = 6.1716 bundles, $205.72 ($178.89). The west hip is as it was.
# Shingles 205.72 + 205.72 + 82.28 = 493.72: a gable and a hip of one pitch cover the
# same roof, so the job cost is the same, and so is what is bought: 6.1716 x 2 + 2.4684 = 14.8116 bundles, 15, as the hip's.
says "what went with the plane" "5 cost lines went with it: \$82.28 is out of the job cost (4 of them had no price yet)." "$LOG"
says "and the whole of it" "The planes that stay changed with it: the job cost was \$493.72 and is \$493.72." "$LOG"

echo
echo "== What the session left in the saved job =="
"$P" check "$J"
AFTER="$("$P" estimate "$J" | tr -s ' ')"
if grep -qF "Lap siding" <<<"$AFTER"; then echo "FAIL: the siding's line is still in the estimate"; exit 1; fi
echo "    the siding's line is gone from the estimate"
[ "$(grep -cF "Asphalt shingles ~6.1716 bundles ~\$33.3333/bundle ~\$205.72" <<<"$AFTER")" = 2 ] && [ "$(grep -cF "Asphalt shingles ~2.4684 bundles ~\$33.3333/bundle ~\$82.28" <<<"$AFTER")" = 1 ] || { echo "FAIL: the shingles are not \$205.72 on two planes and \$82.28 on one"; echo "$AFTER" | head -60; exit 1; }
echo "    shingles: \$205.72 on the two long planes, \$82.28 on the west hip; three planes"
says "the job cost" "~\$493.72" "$AFTER"
says "bundles bought once for the roof" "Asphalt shingles: 15 bundles, 14.8116 worked out" "$BEFORE"
says "the same count as a gable" "Asphalt shingles: 15 bundles, 14.8116 worked out" "$AFTER"
echo "  PASS: a wall's assembly was changed and a roof's hip made a gable in the window, each said what came off to the cent, the roof change said the job cost before and after, and the saved job says the same"
