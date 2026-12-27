#!/usr/bin/env bash
# An outside wall is one figure wherever it is said (contract 488F, piece 2a; calls 511 and 515).
# Run from the repository root:  demos/outsidewalls.sh
# The jobs and every figure are made up and live in a temporary folder. The figures are worked by hand in demos/outsidewalls.md.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
start() { "$P" new "$1" "Outside walls (not a real job)" >/dev/null; S="$(made "$("$P" level "$1" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"; SIX="$(made "$("$P" type "$1" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"; }

echo "== 1 and 2. Three walls, either way round (o1, o2) =="
for way in "0,0 0,16 24,16 24,0" "24,0 24,16 0,16 0,0"; do
  U="$T/u.json"; rm -f "$U"; start "$U"
  "$P" wall "$U" "$S" "$SIX" --points "$way" --height "9 ft" "${K[@]}" > "$T/laid.txt"
  says "$T/laid.txt" "wall 1: 16 ft 3 in on its outside face, 16 ft on its center line"
  says "$T/laid.txt" "wall 2: 24 ft 6 in on its outside face, 24 ft on its center line"
  says "$T/laid.txt" "wall 3: 16 ft 3 in on its outside face, 16 ft on its center line"
  "$P" takeoff "$U" > "$T/takeoff.txt"; says "$T/takeoff.txt" "57.00 LF"; says "$T/takeoff.txt" "513.00 SF"
  "$P" export ifc "$U" "$T/u.ifc" >/dev/null; says "$T/u.ifc" "it encloses nothing, so its outside is away from the turn its walls make (Assumed)"
done
rm -f "$U"; start "$U"
"$P" wall "$U" "$S" "$SIX" --points "0,0 16,0" --height "9 ft" "${K[@]}" > "$T/laid.txt"; says "$T/laid.txt" "wall 1: 16 ft on its center line"

echo "== 3. A new line and the all-in rate (o3, o4) =="
J="$T/job.json"; start "$J"
SOUTH="$(made "$("$P" wall "$J" "$S" "$SIX" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}")")"
D="$(made "$("$P" type "$J" door "door 3 ft" --width "3 ft" --height "7 ft" "${K[@]}")")"
"$P" door "$J" "$SOUTH" "$D" --offset "4 ft" --sill "0 ft" "${K[@]}" >/dev/null
"$P" room "$J" "$S" Kitchen --at "6,8" "${K[@]}" >/dev/null
"$P" line "$J" "$SOUTH" Siding net_area --cost-type subcontract --division 7 >/dev/null
"$P" set "$J" "$SOUTH" unit_cost "4.00" --line Siding "${K[@]}" >/dev/null
"$P" show "$J" "$SOUTH" > "$T/show.txt"
grep -E "Siding" "$T/show.txt" | grep -qF "199.5 SF" || { echo "FAIL: the line is not 199.5 SF"; cat "$T/show.txt"; exit 1; }; echo "    Siding 199.5 SF"
says "$T/show.txt" "outside net area"
"$P" price "$J" > "$T/price.txt"; says "$T/price.txt" "\$798.00, which is \$4.00 per SF of its outside net area"

echo "== 4. An overhang typed on a drawn roof (o5) =="
R="$(made "$("$P" roof "$J" "Main roof" --points "-0.25,-0.25 24.25,-0.25 24.25,16.25 -0.25,16.25" --pitch 6:12 --eave-height "8 ft 6 in" --overhang "1 ft" "${K[@]}" | grep -oE 'roof-[0-9]+')")"
"$P" set "$J" "$R" overhang "1 ft 6 in" "${K[@]}" > "$T/over.txt"; says "$T/over.txt" "The eave line moved 6 in out; eave height 8 ft 3 in, was 8 ft 6 in"
python3 -I - "$J" <<'PY'
import json, sys
f = next(e["attributes"]["pl::footprint"] for e in json.load(open(sys.argv[1]))["data"] if "pl::footprint" in e["attributes"])
xs, ys = zip(*f["points"]["value"])
got = (max(xs) - min(xs), max(ys) - min(ys), f["eave_height"]["value"])
print("    eave line %g by %g ft, eave at %g ft" % got)
sys.exit(got != (27.5, 19.5, 8.25))
PY
"$P" vif "$J" > "$T/vif.txt"; if grep -q "walls' top" "$T/vif.txt"; then echo "FAIL: the roof left its walls"; cat "$T/vif.txt"; exit 1; fi; echo "    the roof still meets its walls"

echo "== 5. The plan set and the BIM file (o6, o7) =="
"$P" plan-set "$J" "$S" "$T/s.pdf" --date 2026-12-27 --list > "$T/sheet.txt"
says "$T/sheet.txt" "south, openings: 4'-3\" 20'-3\" (adds to 24'-6\")"
says "$T/sheet.txt" "west, overall: 16'-6\" (adds to 16'-6\")"
says "$T/sheet.txt" "OUTSIDE WALLS ARE TO OUTSIDE FACES, OTHERS TO THEIR LINES."
"$P" export ifc "$J" "$T/s.ifc" >/dev/null
for q in "'Length','Known',\$,24.5," "'GrossSideArea','Known',\$,220.5," "'NetSideArea','Known',\$,199.5,"; do says "$T/s.ifc" "$q"; done

echo "== 6. A count and its list; the builder (o8, o9) =="
"$P" show "$J" > "$T/show.txt"
COUNT="$(sed -nE 's/^[0-9]+ Known, ([0-9]+) Assumed, ([0-9]+) Unknown$/\1 \2/p' "$T/show.txt" | awk '{print $1 + $2}')"
LIST="$(awk '/^Flagged values:/{on=1; next} on && /^  /{n++; next} on{exit} END{print n + 0}' "$T/show.txt")"
[ "$COUNT" = "$LIST" ] || { echo "FAIL: $COUNT counted, $LIST listed"; exit 1; }; echo "    $COUNT counted, $LIST listed"
"$P" builder "$J" "Example Homes" >/dev/null
"$P" export supplier "$J" "$T/q.csv" >/dev/null; head -1 "$T/q.csv" > "$T/q1.txt"; says "$T/q1.txt" "Example Homes"
for who in architect supplier; do "$P" export page "$J" "$T/$who.html" --for "$who" >/dev/null; says "$T/$who.html" "For the $who, from Example Homes" ; done

echo "== 7. A wall another butts from outside (o10) =="
WEST="$("$P" show "$J" | grep -oE 'wall-[0-9]+' | sort -u | sed -n 4p)"
face() { "$P" show "$J" "$WEST" | tr -s ' ' | grep -E "outside (length|area) " | sort | tr '\n' '|'; }
BUTT="$(face)"; [[ "$BUTT" == *"148.5 SF"*"16.5 LF"* ]] || { echo "FAIL: the west wall is not 148.5 SF, 16.5 LF: $BUTT"; exit 1; }
"$P" wall "$J" "$S" "$SIX" --points "0,8 -6,8" --height "9 ft" "${K[@]}" >/dev/null
[ "$(face)" = "$BUTT" ] || { echo "FAIL: a wall butting it from outside made it $(face)"; exit 1; }; echo "    148.5 SF, 16.5 LF, with a wall against it as without"
echo "== 8. Concrete on the center line (o11) =="
"$P" line "$J" "$WEST" "Wall forms, both faces" "2 * face_area" --division 3 >/dev/null
"$P" line "$J" "$WEST" "Frame the wall" "face_area" --division 6 >/dev/null
"$P" show "$J" "$WEST" | tr -s ' ' > "$T/west.txt"
says "$T/west.txt" "quantity: Wall forms, both faces 288 SF"
says "$T/west.txt" "quantity: Frame the wall 148.5 SF"
echo "outsidewalls: done"
