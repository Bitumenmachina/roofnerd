#!/usr/bin/env bash
# A reading makes Known the thing it was read on (call 568; demos/readingstands.md has the figures worked by hand): one piece of the
# sample's return air is taped 18 in wide. It alone is 18 in, Known; the two others of its type stay 20 in, Assumed, and are still
# asked. A reading on the type, by the command or by a row of the field's sheet, is for every one of them and names them.
# Run from the repository root:  demos/readingstands.sh
# Every step fails the script if the program does not say what the step expects.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/house.json"
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
not_said() { ! grep -qF -- "$2" "$1" || { echo "FAIL: it says: $2"; cat "$1"; exit 1; }; }
# path_of <job> <name>: the thing of that name, as `show` lists it.
path_of() { "$P" show "$1" | awk -v n="  $2  [" 'index($0, n) { print $1; exit }'; }
price_of() { "$P" estimate "$1" | grep -F "PRICE" | tail -1 | tr -s ' '; }
OLD="Duct 20 in × 10 in, assumed"
NEW="duct 18 in × 10 in"

"$P" sixteen "$J" >/dev/null
cp "$J" "$T/fresh.json"
ONE="$(path_of "$J" "return riser, piece 1 of 2")"
TWO="$(path_of "$J" "return riser, piece 2 of 2")"
TYPE="$(path_of "$J" "$OLD")"
[ -n "$ONE" ] && [ -n "$TWO" ] && [ -n "$TYPE" ] || { echo "FAIL: the sample has no return riser in two pieces of $OLD"; exit 1; }
BEFORE="$(price_of "$J")"

echo "== 1. One piece is taped 18 in wide =="
"$P" show "$J" "$ONE" > "$T/show.txt"
says "$T/show.txt" "surface area     82.5 SF"
"$P" measure "$J" "$ONE" width "18 in" --source "JM, tape" > "$T/reply.txt"
says "$T/reply.txt" "return riser, piece 1 of 2: width is 18 in, measured (it was 20 in, Assumed"
says "$T/reply.txt" "it is $NEW now, a type of its own"
says "$T/reply.txt" "2 ducts stay $OLD, as they were: return riser, piece 2 of 2; first-floor return"
says "$T/reply.txt" "its depth is still to measure"
[ "$(grep -c "clash cleared: north wall and return riser, piece 1 of 2 no longer clash" "$T/reply.txt")" = 1 ] || { echo "FAIL: the cleared clash is not said once"; cat "$T/reply.txt"; exit 1; }

echo
echo "== 2. It alone is that size =="
"$P" show "$J" "$ONE" > "$T/show.txt"
says "$T/show.txt" "type             $NEW"
says "$T/show.txt" "surface area     77 SF"
"$P" show "$J" "$TWO" > "$T/show.txt"
says "$T/show.txt" "type             $OLD"
"$P" show "$J" "$TYPE" > "$T/show.txt"
says "$T/show.txt" "~ width            20 in"

echo
echo "== 3. The price is what it was =="
[ "$(price_of "$J")" = "$BEFORE" ] || { echo "FAIL: the price moved: $BEFORE to $(price_of "$J")"; exit 1; }
printf '    %s\n' "$BEFORE"

echo
echo "== 4. The others are still asked, and of the one read only what is left =="
"$P" vif "$J" > "$T/vif.txt"
grep -F -A2 -- "$OLD [" "$T/vif.txt" > "$T/old.txt"
says "$T/old.txt" "measure: ~width, ~depth"
says "$T/old.txt" "on: first floor: return riser, piece 2 of 2; first-floor return"
grep -F -A2 -- "$NEW [" "$T/vif.txt" > "$T/new.txt"
says "$T/new.txt" "measure: ~depth"
not_said "$T/new.txt" "width"
says "$T/new.txt" "on: first floor: return riser, piece 1 of 2"

echo
echo "== 5. The sheet's row for the type is the man's word for both that are left =="
"$P" export field-sheet "$J" "$T/sheet.csv" >/dev/null
python3 -I - "$T/sheet.csv" "$T/back.csv" "$OLD" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1], newline="", encoding="utf-8")))
hit = [r for r in rows if len(r) > 9 and r[1] == sys.argv[3] and "its width" in r[2]]
assert len(hit) == 1 and "It stands for 2 ducts" in hit[0][2], hit
hit[0][6], hit[0][7], hit[0][8] = "18 in", "JM", "2026-12-30"
csv.writer(open(sys.argv[2], "w", newline="", encoding="utf-8")).writerows(rows)
PY
"$P" import field-sheet "$J" "$T/back.csv" > "$T/reply.txt"
says "$T/reply.txt" "2 ducts are of this type and changed with it: return riser, piece 2 of 2; first-floor return"

echo
echo "== 6. A reading on the type is for all three, and names them =="
"$P" measure "$T/fresh.json" "$TYPE" width "18 in" --source "JM, tape" > "$T/reply.txt"
says "$T/reply.txt" "3 ducts are of this type and changed with it: return riser (2 pieces); first-floor return"

echo
echo "== 7. A clash that still stands after a reading is said =="
TRUNK="$(path_of "$T/fresh.json" "first-floor trunk, west, piece 2 of 3")"
"$P" clashes "$T/fresh.json" > "$T/clashes.txt"
says "$T/clashes.txt" "first-floor trunk, west, piece 2 of 3 [$TRUNK] and soil stack"
"$P" measure "$T/fresh.json" "$TRUNK" "height above its level" same --source "JM, laser" > "$T/reply.txt"
says "$T/reply.txt" "clash still stands: first-floor trunk, west, piece 2 of 3 and soil stack, overlap 3 1/2 in"
"$P" measure "$T/fresh.json" "$(path_of "$T/fresh.json" "first floor")" elevation same --source "JM, laser" > "$T/reply.txt"
not_said "$T/reply.txt" "clash still stands"

echo
echo "reading stands: PASS"
