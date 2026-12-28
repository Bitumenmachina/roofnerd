#!/usr/bin/env bash
# The dollars riding on a question are true (DECISIONS.md call 533, contract 533C): the
# recipes and the figures are in demos/ridingtrue.md, written before they were built. Drawn
# from an empty job at the command line; every price is made up.
# Run from the root:  demos/ridingtrue.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4 $2" || check "$1" no "$4 $2, by hand $3"; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
A=(--status Assumed --source plan)
K=(--status Known --source "a made-up price")
p() { "$P" "$@" >/dev/null || { echo "FAIL: $*"; exit 1; }; }
cost() { "$P" estimate "$1" | awk '/^THE RECAP/ {on=1} on && index($0, "  Job cost ") == 1 {print $3; exit}'; }
# The dollars and lines on a thing's row of the list, and a row of it whole.
row() { "$P" vif "$1" | grep -F "[$2] (" | sed -E 's/^.*\] \([a-z ]+\)(, on [^:]+)?: //' | head -1; }
heads() { "$P" vif "$1" | grep -F "[$2] (" | sed -E 's/^ *(.*) \[.*$/\1/'; }
# cell <csv> <reference> <heading>: what a row of the field's sheet has under a heading.
cell() { python3 -I -c 'import csv,sys
rows = list(csv.reader(open(sys.argv[1], newline="", encoding="utf-8")))
print(next((r[rows[0].index(sys.argv[3])] for r in rows[1:] if len(r) > 9 and r[9] == sys.argv[2]), "no row"))' "$@"; }
cottage() { # $1 the job, $2 the eaves' height, $3 the floors' price or nothing
  local j="$1"
  p new "$j" "The cottage (not a real job)"
  p level "$j" "First floor" --elevation "0 ft" --height "9 ft" "${A[@]}"
  p type "$j" wall "2x6 ext" --thickness "6 in" "${A[@]}"
  p type "$j" wall "2x4 int" --thickness "4.5 in" "${A[@]}"
  p type "$j" door 3068 --width "3 ft" --height "6 ft 8 in" "${A[@]}"
  p type "$j" floor slab --thickness "4 in" "${A[@]}"
  p wall "$j" level-0002 type-0003 --points "0,0 32,0 32,24 0,24" --closed --face outside --height "9 ft" "${A[@]}"
  p wall "$j" level-0002 type-0004 --points "16,0.5 16,23.5" --height "9 ft" "${A[@]}"
  p wall "$j" level-0002 type-0004 --points "16,12 31.5,12" --height "9 ft" "${A[@]}"
  p door "$j" wall-0007 type-0005 --offset "5 ft" --sill "0 ft" "${A[@]}"
  p floor "$j" level-0002 type-0006 --walls "${A[@]}"
  p room "$j" level-0002 Great --at 8,12 "${A[@]}"
  p room "$j" level-0002 "Bed 1" --at 24,6 "${A[@]}"
  p room "$j" level-0002 "Bed 2" --at 24,18 "${A[@]}"
  p roof "$j" Main --points "0,0 32,0 32,24 0,24" --pitch 6:12 --eave-height "$2" --overhang "1 ft" "${A[@]}"
  local on
  for on in $(grep -oE '"(room|plane|floor)-[0-9]+"' "$j" | tr -d '"' | sort -u); do
    case "$on" in
      room-*) p line "$j" "$on" "Hardwood floor" floor_area --cost-type material; [ -z "${3:-}" ] || p set "$j" "$on" unit_cost "$3" --line "Hardwood floor" "${K[@]}" ;;
      plane-*) p line "$j" "$on" Shingles surface_area --cost-type material; p set "$j" "$on" unit_cost 2 --line Shingles "${K[@]}" ;;
      floor-*) p line "$j" "$on" Slab plan_area --cost-type material; p set "$j" "$on" unit_cost 3 --line Slab "${K[@]}" ;;
    esac
  done
}
J="$T/cottage.json"; cottage "$J" "9 ft" 8
ROOF="$(grep -oE 'roof-[0-9]+' "$J" | head -1)"; R=$((10#${ROOF#roof-}))
"$P" export field-sheet "$J" "$T/sheet.csv" > "$T/sheet.txt" || exit 1
SHEET="$(cat "$T/sheet.txt")"

echo "== t1. The partition's thickness carries the three floors beside it"
is t1 "$(cost "$J")" '~$9,869.76' "the job cost is"
is t1 "$(row "$J" type-0004)" 'with wall 5 (~$5,589.06, 3 lines)' "on 2x4 int:"
is t1 "$(cell "$T/sheet.csv" "4 wall thickness" "Riding on its question")" '$5,589.06' "on the field's sheet:"
cp "$J" "$T/thick.json"; p measure "$T/thick.json" type-0004 "wall thickness" "5.5 in" --source JM
is t1 "$(cost "$T/thick.json")" '~$9,844.37' "measured 5 1/2 in, the job cost is"
cp "$J" "$T/less.json"; for on in $(grep -oE '"room-[0-9]+"' "$J" | tr -d '"' | sort -u); do p set "$T/less.json" "$on" unit_cost 0 --line "Hardwood floor" "${K[@]}"; done
is t1 "$(cost "$T/less.json")" '~$4,280.70' "with the three floors at nothing, the job cost is"

echo "== t2. The overhang carries the roof"
is t2 "$(cell "$T/sheet.csv" "$R overhang" "Riding on its question")" '$1,976.70' "on the field's sheet:"
cp "$J" "$T/out.json"; p measure "$T/out.json" "$ROOF" overhang "13 in" --source JM
is t2 "$(cost "$T/out.json")" '~$9,892.18' "measured 13 in, the job cost is"

echo "== t3. Walls held at the outside face carry the rooms and not the slab"
is t3 "$(cell "$T/sheet.csv" "3 wall thickness" "Riding on its question")" '$5,589.06' "on 2x6 ext:"

echo "== t4. Not worked out, and why"
U="$T/unpriced.json"; cottage "$U" "9 ft"
LIST="$("$P" vif "$U")"; INT="$(row "$U" type-0004)"
has t4 "$INT" "not worked out"
has t4 "$INT" "3 lines have no price yet"
hasnt t4 "$INT" "no cost impact"
"$P" export field-sheet "$U" "$T/unpriced.csv" > /dev/null
has t4 "$(cell "$T/unpriced.csv" "4 wall thickness" "Riding on its question")" "not worked out"
is t4 "$(row "$U" level-0002)" "no cost impact" "on the level, which moves none of them:"
is t4 "$(cell "$T/unpriced.csv" "2 elevation" "Riding on its question")" "no dollars" "the level's elevation moves nothing, and still says"

echo "== t5. The roof is on the list twice, and each says what it asks"
E="$T/eave.json"; cottage "$E" "8 ft" 8
H="$(heads "$E" "$ROOF")"
is t5 "$(sort <<<"$H" | paste -sd'|')" "Main: eave at the walls|Main: footprint, overhang and pitch" "its two rows are"

echo "== t6. The field's sheet in a carpenter's words"
is t6 "$(cell "$T/sheet.csv" "7 wall line" "The job has")" "south wall, 32 ft on its outside face, 23 ft 6 in on center from the north wall" "wall 1 is"
is t6 "$(cell "$T/sheet.csv" "$R footprint" "The job has")" "34 ft by 26 ft" "the roof is"
is t6 "$(cell "$T/sheet.csv" "$R edge 1" "The job has")" "6:12" "its pitch is"
hasnt t6 "$SHEET" "0 of the"
hasnt t6 "$SHEET" "are not rows"
has t6 "$SHEET" "To look at, not measured:"

echo
if [ "$FAILS" = 0 ]; then echo "ridingtrue: every point passes"; else echo "ridingtrue: $FAILS failed"; exit 1; fi
