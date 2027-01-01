#!/usr/bin/env bash
# A door has a hand (contract 485D, DECISIONS.md call 485; the plan, the two rules and every hand on paper are in
# demos/doorhand.md, written before it was built). A made-up plan drawn from an empty job at the command line.
# Run from the root:  demos/doorhand.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
same() { [ "$1" = "$2" ] && echo yes || echo no; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
one() { local x="${1%%$'\n'*}"; echo "${x:0:200}"; }
K=(--status Known --source "made-up survey")
# The row of a thing `show` gives under a label, its spaces run together.
row() { "$P" show "$1" "$2" 2>/dev/null | sed -E 's/ +/ /g' | grep -E "^ ?=? ?[~?]? ?$3 " | sed -E 's/^ +//' | sed -n 1p | sed -E 's/ \(made-up [a-z ]+\)$//'; }
# What the list to verify asks of a thing: its row, and the row under it that names what to check, on one line.
asked() { grep -F -A1 -- "$2" "$1" | paste -sd' ' | sed -E 's/ +/ /g'; }
# A sheet's rows, its cells parted by "|".
rows() { python3 -I -c 'import csv,sys; [print("|".join(r)) for r in csv.reader(open(sys.argv[1]))]' "$1"; }

# The plan, with the eight hands or (`draw <job> bare`) with none.
NAMES=(D1 D2 D3 D4 D5 D6 D7 D8)
FACTS=("first left" "first right" "second left" "second right" "first left" "first right" "second left" "second right")
ALONG=("4 ft" "11 ft" "18 ft" "26 ft" "3 ft" "8 ft" "13 ft" "17 ft")
declare -A DOOR
draw() {
  local J="$1" i wall type facts path
  "$P" new "$J" "Nine made-up doors (not a real job)" >/dev/null
  LEVEL="$(first "$("$P" level "$J" "Main" --elevation "0 ft" --height "9 ft" "${K[@]}")")"
  WT="$(first "$("$P" type "$J" wall "Wall, 6 in" --thickness "6 in" "${K[@]}")")"
  STREET="$(first "$("$P" type "$J" door "Street door, 3-0 x 7-0" --width "3 ft" --height "7 ft" "${K[@]}")")"
  HALL="$(first "$("$P" type "$J" door "Hall door, 2-6 x 6-8" --width "2 ft 6 in" --height "6 ft 8 in" "${K[@]}")")"
  WIN="$(first "$("$P" type "$J" window "Window, 3 x 4" --width "3 ft" --height "4 ft" "${K[@]}")")"
  GAP="$(first "$("$P" type "$J" opening "Archway, 4 x 7" --width "4 ft" --height "7 ft" "${K[@]}")")"
  local w; w="$("$P" wall "$J" "$LEVEL" "$WT" --points "0,0 0,20 30,20 30,0" --closed --height "9 ft" "${K[@]}")"
  WALLS=($(grep -oE 'wall-[0-9]{4}' <<<"$(sed -n 1p <<<"$w")"))
  PART="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "15,0 15,20" --height "9 ft" "${K[@]}")")"
  for i in 0 1 2 3 4 5 6 7 8; do
    if [ "$i" -lt 4 ]; then wall="${WALLS[1]}"; type="$STREET"; elif [ "$i" -lt 8 ]; then wall="$PART"; type="$HALL"; else wall="${WALLS[2]}"; type="$STREET"; fi
    facts=()
    if [ "$i" -lt 8 ] && [ "${2:-}" != bare ]; then read -r h s <<<"${FACTS[$i]}"; facts=(--hinge "$h" --swing "$s"); fi
    path="$(first "$("$P" door "$J" "$wall" "$type" --offset "${ALONG[$i]:-10 ft}" --sill "0 ft" ${facts[@]+"${facts[@]}"} "${K[@]}" 2>"$T/why")")"
    if [ -z "$path" ]; then echo "  the door was not drawn: $(one "$(cat "$T/why")")"; return 1; fi
    DOOR["D$((i + 1))"]="$path"
    local unit="Street door, prehung"; [ "$type" = "$HALL" ] && unit="Hall door, prehung"
    "$P" line "$J" "$path" "$unit" 1 --status Known --source "made-up count" --cost-type material --division 8 >/dev/null
    "$P" line "$J" "$path" "Door hardware" 1 --status Known --source "made-up count" --cost-type material --division 8 >/dev/null
    "$P" line "$J" "$path" "Door casing" casing_length --cost-type material --division 6 >/dev/null
    "$P" set "$J" "$path" unit_cost '$400.00/EA' --line "$unit" --status Known --source "made-up quote" >/dev/null
    "$P" set "$J" "$path" unit_cost '$60.00/EA' --line "Door hardware" --status Known --source "made-up quote" >/dev/null
  done
}

draw "$T/bare.json" bare || exit 1
J="$T/doors.json"

echo "== 1. Eight doors, each hand as it was worked on paper"
HANDS=(
  "RHR (hardware), left hand (yard), hinges right from outside, swings out"
  "RH (hardware), right hand (yard), hinges right from outside, swings in"
  "LHR (hardware), right hand (yard), hinges left from outside, swings out"
  "LH (hardware), left hand (yard), hinges left from outside, swings in"
  "LH (hardware), left hand (yard), hinges left from the push side, swings away"
  "RH (hardware), right hand (yard), hinges right from the push side, swings away"
  "RH (hardware), right hand (yard), hinges right from the push side, swings away"
  "LH (hardware), left hand (yard), hinges left from the push side, swings away"
)
if ! draw "$J"; then
  check 1 no "a door takes no hand"
  R="$(row "$T/bare.json" "${DOOR[D9]:-door-0009}" hand)"; check 2 "$(has "$R" "hand not said")" "a door with neither said: \"${R:-no row for its hand}\""
  "$P" vif "$T/bare.json" > "$T/vif.txt"; check 2b "$(grep -q "?hand" "$T/vif.txt" && echo yes || echo no)" "its hand is on the list to verify"
  "$P" export supplier "$T/bare.json" "$T/y.csv" >/dev/null; check 5 "$(has "$(rows "$T/y.csv")" "hand not said")" "the yard's row says so"
  echo "$FAILS failed; the rest needs a door with a hand"; exit 1
fi
for i in 0 1 2 3 4 5 6 7; do
  R="$(row "$J" "${DOOR[${NAMES[$i]}]}" hand)"
  check "1 ${NAMES[$i]}" "$(same "$R" "= hand ${HANDS[$i]}")" "${FACTS[$i]}: $R"
done
R="$(row "$J" "${DOOR[D1]}" hinge) / $(row "$J" "${DOOR[D1]}" swing)"
check "1 facts, outside" "$(same "$R" "hinge right from outside (the wall's first end) / swing out (left of the wall's line)")" "$R"
R="$(row "$J" "${DOOR[D5]}" hinge) / $(row "$J" "${DOOR[D5]}" swing)"
check "1 facts, inside" "$(same "$R" "hinge left from the push side (the wall's first end) / swing to the west (left of the wall's line)")" "$R"

echo "== 2. A door with neither said"
D9="${DOOR[D9]}"
R="$(row "$J" "$D9" hand)"; check 2 "$(same "$R" "? hand hand not said")" "$R"
"$P" vif "$J" > "$T/vif.txt"
R="$(asked "$T/vif.txt" "$D9")"
check "2 dollars" "$(grep -F '$460.00' <<<"$R" | grep -qE "check: \?hand$" && echo yes || echo no)" "$(one "$R")"
R="$(grep -cE "check: .*[?~](hand|hinge|swing)" "$T/vif.txt")"; check "2 alone" "$(same "$R" 1)" "$R door is asked its hand, of nine"
"$P" export supplier "$J" "$T/yard.csv" >/dev/null
YARD="$(rows "$T/yard.csv")"
N9="$("$P" show "$J" "$D9" | sed -n 1p | sed -E "s/^$D9  (.*)  \[.*/\1/")"
R="$(grep "^Street door, prehung" <<<"$YARD")"; check "2 yard" "$(has "$R" "3'-0\" x 7'-0\", hand not said")" "$R"

echo "== 3. One fact at a time"
cp "$J" "$T/three.json"; J3="$T/three.json"
"$P" set "$J3" "$D9" hinge first --status Known --source "made-up door schedule" > "$T/set.txt" 2>&1
R="$(row "$J3" "$D9" hand)"; check "3 hinge alone" "$(same "$R" "? hand hand not said")" "$R"
R="$("$P" show "$J3" | grep -F "$D9" | grep -F "hand not said" | tail -1)"; check "3 why" "$(has "$R" "its swing is not said")" "$R"
"$P" set "$J3" "$D9" swing right --status Assumed --source "made-up sketch" >> "$T/set.txt" 2>&1
R="$(row "$J3" "$D9" hand)"; check "3 Assumed" "$(same "$R" "= ~ hand RH (hardware), right hand (yard), hinges right from outside, swings in")" "$R"
"$P" vif "$J3" > "$T/vif3.txt"; R="$(asked "$T/vif3.txt" "$D9")"; check "3 asks the swing" "$(grep -qE "check: ~swing" <<<"$R" && echo yes || echo no)" "$(one "$R")"
"$P" set "$J3" "$D9" swing right --status Known --source "made-up door schedule" >> "$T/set.txt" 2>&1
R="$(row "$J3" "$D9" hand)"; check "3 Known" "$(same "$R" "= hand RH (hardware), right hand (yard), hinges right from outside, swings in")" "$R"
R="$("$P" vif "$J3" | grep -cF "$D9")"; check "3 off the list" "$(same "$R" 0)" "the door is on $R rows of the list"

echo "== 4. What has no door has no hand"
cp "$J" "$T/four.json"; J4="$T/four.json"; BEFORE="$(sha256sum < "$J4")"
for what in window opening; do
  type="$WIN"; [ "$what" = opening ] && type="$GAP"
  for flag in "--hinge first" "--swing left"; do
    R="$("$P" "$what" "$J4" "${WALLS[3]}" "$type" --offset "8 ft" --sill "0 ft" $flag "${K[@]}" 2>&1)"; code=$?
    check "4 $what $flag" "$([ $code -ne 0 ] && grep -qF "has no hand" <<<"$R" && echo yes || echo no)" "$(one "$R")"
  done
done
check "4 nothing made" "$(same "$(sha256sum < "$J4")" "$BEFORE")" "the job is as it was"
W1="$(first "$("$P" window "$J4" "${WALLS[3]}" "$WIN" --offset "8 ft" --sill "3 ft" "${K[@]}")")"
R="$("$P" set "$J4" "$W1" hinge first --status Known --source made-up 2>&1)"; check "4 set" "$(has "$R" "has no hand")" "$(one "$R")"
R="$("$P" set "$J4" "$D9" hinge left --status Known --source made-up 2>&1)"; check "4 a wrong word" "$(has "$R" "first or second")" "$(one "$R")"
R="$("$P" set "$J4" "$D9" swing in --status Known --source made-up 2>&1)"; check "4 a wrong side" "$(has "$R" "left or right")" "$(one "$R")"

echo "== 5. The yard, the finish carpenter, the architect"
missing=""
for i in 0 1 2 3; do grep "^Street door, prehung" <<<"$YARD" | grep -qF "${HANDS[$i]}" || missing="$missing D$((i + 1))"; done
for i in 4 5 6 7; do grep "^Hall door, prehung" <<<"$YARD" | grep -qF "${HANDS[$i]}" || missing="$missing D$((i + 1))"; done
check "5 yard" "$([ -z "$missing" ] && echo yes || echo no)" "$(grep "^Hall door, prehung" <<<"$YARD")${missing:+; without:$missing}"
R="$(grep "^Door casing" <<<"$YARD")"; check "5 casing" "$([ "$(has "$R" "hand")" = no ] && echo yes || echo no)" "a row by the foot says no hand: $R"
"$P" export supplier "$T/bare.json" "$T/bare.csv" >/dev/null
# A row for each hand since contract 469Y: what is bought, its unit and its quantity over its rows.
bought() { awk -F'|' '/^What to quote/ {on = 1; next} on && NF >= 6 {n[$1 "|" $3] += $2} END {for (k in n) print k "|" n[k]}' | sort; }
check "5 quantities" "$([ -n "$(bought <<<"$YARD")" ] && same "$(rows "$T/bare.csv" | bought)" "$(bought <<<"$YARD")")" "what the yard is asked for, over its rows, is that of the same plan with no hand said"
"$P" export subcontractor "$J" "$T/sub.csv" --division 8 >/dev/null
SUB="$(rows "$T/sub.csv")"; missing=""
# A row's Ref is the thing's number since call 464, and no longer its path: `No. 19: ...` for door-0019 since contract 501F.
ref() { echo "^No\\. $((10#${1##*-})): "; }
for i in 0 1 2 3 4 5 6 7; do grep "$(ref "${DOOR[D$((i + 1))]}")" <<<"$SUB" | grep "prehung" | grep -qF "${HANDS[$i]}" || missing="$missing D$((i + 1))"; done
grep "$(ref "$D9")" <<<"$SUB" | grep "prehung" | grep -qF "hand not said" || missing="$missing D9"
check "5 finish carpenter" "$([ -z "$missing" ] && echo yes || echo no)" "$(grep "$(ref "${DOOR[D3]}")" <<<"$SUB" | sed -n 1p)${missing:+; without:$missing}"
"$P" export page "$J" "$T/architect.html" --for architect >/dev/null
missing=""; PAGE="$(cat "$T/architect.html")"
for h in "${HANDS[@]}" "hand not said"; do [ "$(has "$PAGE" "$h")" = yes ] || missing="$missing [$h]"; done
check "5 architect" "$([ -z "$missing" ] && echo yes || echo no)" "every door's row on the architect's page has its hand${missing:+; without:$missing}"
R="$("$P" estimate "$J" | grep -E '^ *Job cost')"; check "5 dollars" "$(same "$R" "$("$P" estimate "$T/bare.json" | grep -E '^ *Job cost')")" "$(one "$R"), as with no hand said"

echo "== 6. The BIM file"
"$P" export ifc "$J" "$T/doors.ifc" > "$T/out.txt" || cat "$T/out.txt"
cat > "$T/look.py" <<'PY'
import sys, ifcopenshell, ifcopenshell.util.placement as pl
m = ifcopenshell.open(sys.argv[1])
way = lambda v: {(1, 0): "east", (-1, 0): "west", (0, 1): "north", (0, -1): "south"}[(round(v[0]), round(v[1]))]
for d in m.by_type("IfcDoor"):
    f = pl.get_local_placement(d.ObjectPlacement)
    o, x, y = f[:3, 3], f[:3, 0], f[:3, 1]
    c = o + x * d.OverallWidth / 2
    print(f"{d.OperationType} opens {way(y)}, center ({c[0]:.2f}, {c[1]:.2f})")
PY
if python3 -c "import ifcopenshell" 2>/dev/null; then
  R="$(python3 tools/ifc-check.py "$T/doors.ifc" 2>&1)"; check "6 checked" "$(has "$R" "no fault")" "$(one "$R")"
  cat > "$T/want.txt" <<'W'
SINGLE_SWING_LEFT opens north, center (4.00, 20.00)
SINGLE_SWING_RIGHT opens south, center (11.00, 20.00)
SINGLE_SWING_RIGHT opens north, center (18.00, 20.00)
SINGLE_SWING_LEFT opens south, center (26.00, 20.00)
SINGLE_SWING_LEFT opens west, center (15.00, 3.00)
SINGLE_SWING_RIGHT opens east, center (15.00, 8.00)
SINGLE_SWING_RIGHT opens west, center (15.00, 13.00)
SINGLE_SWING_LEFT opens east, center (15.00, 17.00)
W
  python3 "$T/look.py" "$T/doors.ifc" > "$T/got.txt"
  # D9, with nothing said, is written with no operation; it faces as its wall does.
  R="$(grep -v NOTDEFINED "$T/got.txt" | diff "$T/want.txt" - )"; check "6 as buildingSMART has it" "$([ -z "$R" ] && echo yes || echo no)" "eight operations and the way each opens, as on paper ${R}"
  check "6 not said" "$(same "$(grep -c NOTDEFINED "$T/got.txt")" 1)" "the door with no hand has no operation"
else
  echo "demos/doorhand.sh needs IfcOpenShell (python3 -c 'import ifcopenshell' fails)"; FAILS=$((FAILS + 1))
fi
"$P" new "$T/back.json" "Read back (not a real job)" >/dev/null
"$P" import ifc "$T/back.json" "$T/doors.ifc" --status Assumed --source "made-up model" > "$T/in.txt" 2>&1
facts() { python3 -I -c 'import json,sys
data = json.load(open(sys.argv[1]))["data"]
names = {path: name for e in data for name, path in (e.get("children") or {}).items()}
for e in data:
    o = e["attributes"].get("pl::opening")
    if o and e["attributes"].get("pl::class") == "Door": print(names[e["path"]], *[(o.get(k) or {}).get("value") for k in ("hinge", "swing")])' "$1" | sort; }
R="$(facts "$T/back.json" | paste -sd'/')"; check "6 read back" "$(same "$R" "$(facts "$J" | paste -sd'/')")" "$R"
R="$(row "$T/back.json" "$(grep -oE 'door-[0-9]{4}' "$T/back.json" | sed -n 1p)" hand)"; check "6 the hand read back" "$(same "$R" "= ~ hand ${HANDS[0]}")" "$R"
# As another program might write them: a pair, a slider and a folding door.
sed -E "0,/SINGLE_SWING_LEFT/s//DOUBLE_DOOR_SINGLE_SWING/; 0,/SINGLE_SWING_RIGHT/s//SLIDING_TO_LEFT/" "$T/doors.ifc" | sed -E "0,/\.SINGLE_SWING_RIGHT/s//.FOLDING_TO_RIGHT/" > "$T/other.ifc"
"$P" new "$T/other.json" "Another program's doors (not a real job)" >/dev/null
"$P" import ifc "$T/other.json" "$T/other.ifc" --status Assumed --source "made-up model" > "$T/other.txt" 2>&1
R="$(facts "$T/other.json" | sed -n 1,3p | paste -sd'/')"; check "6 another's doors" "$(same "$R" "$(facts "$J" | sed -n 1,3p | sed -E 's/(door [0-9]+) .*/\1 None None/' | paste -sd'/')")" "$R"
R="$(grep -E "note:.* door [0-9]" "$T/other.txt")"
check "6 reported" "$([ "$(has "$R" "which side a sliding door slides to")" = yes ] && [ "$(has "$R" "which side a bifold door folds to")" = yes ] && echo yes || echo no)" "$R"
cp "$J" "$T/half.json"; "$P" set "$T/half.json" "$D9" hinge first --status Known --source made-up >/dev/null 2>&1
R="$("$P" export ifc "$T/half.json" "$T/half.ifc" | grep -i "swing")"; check "6 one fact of two" "$([ -n "$R" ] && echo yes || echo no)" "$(one "$R")"

echo "== 8. A door that has no hand"
cp "$J" "$T/eight.json"; J8="$T/eight.json"
OPS=(pair sliding pocket bypass bifold overhead)
OPENS=("a pair of doors" "a sliding door" "a pocket door" "a bypass door" "a bifold door" "an overhead door")
# Clear of the partition's end, 14 ft 9 in to 15 ft 3 in along the wall (contract 543K): the fifth at 13 ft 6 in, not 14 ft.
ALONG_8=("2 ft" "5 ft" "8 ft" "11 ft" "13 ft 6 in" "17 ft")
SOUTH="${WALLS[3]}"; missing=""; asks=""; took=""
for i in 0 1 2 3 4 5; do
  t="$(first "$("$P" type "$J8" door "Made-up ${OPS[$i]}" --width "2 ft" --height "7 ft" --operation "${OPS[$i]}" "${K[@]}" 2>"$T/why")")"
  if [ -z "$t" ]; then missing="$missing ${OPS[$i]}: $(one "$(cat "$T/why")")"; continue; fi
  for flag in "--hinge first" "--swing left"; do
    R="$("$P" door "$J8" "$SOUTH" "$t" --offset "${ALONG_8[$i]}" --sill "0 ft" $flag "${K[@]}" 2>&1)" && took="$took ${OPS[$i]} $flag"
    [ "$(has "$R" "has no hand")" = yes ] || took="$took [$R]"
  done
  d="$(first "$("$P" door "$J8" "$SOUTH" "$t" --offset "${ALONG_8[$i]}" --sill "0 ft" "${K[@]}")")"
  DOOR[${OPS[$i]}]="$d"
  "$P" line "$J8" "$d" "Door, ${OPS[$i]}" 1 --status Known --source "made-up count" --cost-type material --division 8 >/dev/null
  R="$(row "$J8" "$d" opens)"; [ "$R" = "= opens ${OPENS[$i]}" ] || missing="$missing ${OPS[$i]}: \"$R\""
  [ -z "$(row "$J8" "$d" hand)" ] || missing="$missing ${OPS[$i]} says a hand"
done
check "8 rows" "$([ -z "$missing" ] && echo yes || echo no)" "each of the six says how it opens and no hand${missing:+; not:$missing}"
check "8 refused" "$([ -z "$took$missing" ] && echo yes || echo no)" "--hinge and --swing on each of the six${took:+; not:$took}"
"$P" vif "$J8" > "$T/vif8.txt"
R="$(grep -cE "check: .*[?~](hand|hinge|swing|opens)" "$T/vif8.txt")"; check "8 not asked" "$([ -z "$missing" ] && same "$R" 1 || echo no)" "$R door asked its hand, as before the six"
"$P" export supplier "$J8" "$T/y8.csv" >/dev/null; R="$(rows "$T/y8.csv" | grep "^Door, pocket")"; check "8 yard" "$(has "$R" "a pocket door")" "$R"
S1="$(first "$("$P" type "$J8" door "Made-up swing" --width "2 ft" --height "7 ft" --operation swing "${K[@]}" 2>/dev/null)")"
R="$(grep -c '"operation"' "$J8")"; check "8 swing is left out" "$([ -n "$S1" ] && same "$R" 6 || echo no)" "$R of the job's types say an operation"
R="$("$P" type "$J8" window "Made-up window" --width "2 ft" --height "3 ft" --operation sliding "${K[@]}" 2>&1)"; check "8 a window" "$(has "$R" "how a door opens")" "$(one "$R")"
BEFORE="$(sha256sum < "$J8")"
R="$("$P" set "$J8" "$HALL" operation pocket --status Known --source made-up 2>&1)"
check "8 doors handed" "$([ "$(has "$R" "door 5")" = yes ] && [ "$(sha256sum < "$J8")" = "$BEFORE" ] && echo yes || echo no)" "$(one "$R")"
for i in 5 6 7 8; do for f in hinge swing; do "$P" set "$J8" "${DOOR[D$i]}" $f none --status Known --source made-up >/dev/null 2>&1; done; done
"$P" set "$J8" "$HALL" operation pocket --status Assumed --source made-up >/dev/null 2>&1
R="$(row "$J8" "${DOOR[D5]}" opens)"; check "8 taken off, then set" "$(same "$R" "= ~ opens a pocket door")" "$R"
"$P" set "$J8" "$HALL" operation swing --status Known --source made-up >/dev/null 2>&1
R="$(row "$J8" "${DOOR[D5]}" hand)"; check "8 back to swing" "$(same "$R" "? hand hand not said")" "$R"
"$P" export ifc "$J8" "$T/eight.ifc" >/dev/null
R="$(python3 tools/ifc-check.py "$T/eight.ifc" 2>&1)"; check "8 checked" "$(has "$R" "no fault")" "$(one "$R")"
R="$(grep -oE '\.DOOR\.,\.(DOUBLE|ROLL|USER)[A-Z_]*\.,[^)]*' "$T/eight.ifc" | paste -sd' ')"
check "8 written" "$(same "$R" ".DOOR.,.DOUBLE_DOOR_SINGLE_SWING.,\$ .DOOR.,.USERDEFINED.,'sliding' .DOOR.,.USERDEFINED.,'pocket' .DOOR.,.DOUBLE_DOOR_SLIDING.,\$ .DOOR.,.USERDEFINED.,'bifold' .DOOR.,.ROLLINGUP.,\$")" "$R"
"$P" new "$T/back8.json" "Read back (not a real job)" >/dev/null
"$P" import ifc "$T/back8.json" "$T/eight.ifc" --status Assumed --source "made-up model" > "$T/in8.txt" 2>&1
opens() { "$P" show "$1" | sed -E 's/ +/ /g' | grep -E "^ ?= [~?]? ?opens an? " | sed -E 's/^ ?= [~?]? ?opens //' | sort | paste -sd'/'; }
R="$(opens "$T/back8.json")"; check "8 read back" "$([ -n "$R" ] && same "$R" "$(opens "$J8")" || echo no)" "$R"
sed -E "0,/\.ROLLINGUP\./s//.REVOLVING./" "$T/eight.ifc" > "$T/revolving.ifc"
"$P" new "$T/rev.json" "Another program's (not a real job)" >/dev/null
R="$("$P" import ifc "$T/rev.json" "$T/revolving.ifc" --status Assumed --source "made-up model" 2>&1 | grep -i revolving)"
check "8 revolving" "$([ "$(has "$R" "a revolving door")" = yes ] && echo yes || echo no)" "$R"

echo "== 9. A door nobody buys is not asked its hand"
"$P" new "$T/nine.json" "Three made-up doors (not a real job)" >/dev/null; J9="$T/nine.json"
L9="$(first "$("$P" level "$J9" "Main" --elevation "0 ft" --height "9 ft" "${K[@]}")")"
T9="$(first "$("$P" type "$J9" wall "Wall, 6 in" --thickness "6 in" "${K[@]}")")"; D9T="$(first "$("$P" type "$J9" door "Door, 3-0 x 7-0" --width "3 ft" --height "7 ft" "${K[@]}")")"
W9="$(first "$("$P" wall "$J9" "$L9" "$T9" --points "0,0 0,20 30,20 30,0" --closed --height "9 ft" "${K[@]}")")"
NINE=()
for i in 0 1 2; do
  d="$(first "$("$P" door "$J9" "$W9" "$D9T" --offset "$((3 + 6 * i)) ft" --sill "0 ft" "${K[@]}")")"; NINE+=("$d")
  "$P" line "$J9" "$d" "Work on the door" 1 --status Known --source "made-up count" --cost-type material --division 8 >/dev/null
  "$P" set "$J9" "$d" unit_cost "\$$((i + 1))00.00/EA" --line "Work on the door" --status Known --source "made-up quote" >/dev/null
done
"$P" mark "$J9" "${NINE[1]}" existing --keep --status Known --source made-up >/dev/null; "$P" mark "$J9" "${NINE[2]}" demolish --keep --status Known --source made-up >/dev/null
"$P" vif "$J9" > "$T/vif9.txt"
R="$(sed -n 1p "$T/vif9.txt")"; check "9 one question" "$([ "$(has "$R" "1 item,")" = yes ] && [ "$(has "$R" '$100.00 cost impact')" = yes ] && echo yes || echo no)" "$R"
R="$(asked "$T/vif9.txt" "${NINE[0]}")"; check "9 the new door" "$(grep -qE '\$100\.00.*check: \?hand$' <<<"$R" && echo yes || echo no)" "$R"
for i in 1 2; do R="$(row "$J9" "${NINE[$i]}" hand)"; check "9 its row" "$(same "$R" "? hand hand not said")" "the $([ $i = 1 ] && echo existing || echo "to demolish") one: $R"; done
"$P" set "$J9" "${NINE[1]}" hinge first --status Assumed --source made-up >/dev/null; "$P" vif "$J9" > "$T/vif9b.txt"
R="$(sed -n 1p "$T/vif9b.txt")"; check "9 nor half of it" "$([ "$(has "$R" "1 item,")" = yes ] && [ "$(has "$R" '$100.00 cost impact')" = yes ] && echo yes || echo no)" "one fact Assumed on the existing one: $R"
"$P" mark "$J9" "${NINE[1]}" new --status Known --source made-up >/dev/null; "$P" vif "$J9" > "$T/vif9c.txt"
R="$(asked "$T/vif9c.txt" "${NINE[1]}")"; check "9 new again" "$(has "$R" "hand")" "$R"

echo "== 7. A job saved before"
"$P" house "$T/house.json" >/dev/null
check "7 says nothing" "$([ "$(grep -c '"hinge"\|"swing"' "$T/house.json")" = 0 ] && echo yes || echo no)" "the sample house's file has no word of a hinge or a swing"
cp "$T/house.json" "$T/again.json"
W="$(grep -oE 'wall-[0-9]{4}' "$T/again.json" | sed -n 1p)"
"$P" set "$T/again.json" "$W" bearing bearing --status Known --source made-up >/dev/null
A="$(python3 -I - "$T/house.json" "$T/again.json" <<'PY'
import json, sys
a, b = ({e["path"]: e["attributes"].get("pl::opening") for e in json.load(open(f))["data"]} for f in sys.argv[1:])
print("yes" if a == b else "no")
PY
)"
check "7 read and written back" "$A" "every opening of the house is as it was after the job was read and written again"
"$P" sixteen "$T/sixteen.json" >/dev/null
S="$(sha256sum < "$T/sixteen.json" | cut -c1-16)"; check "7 the sample" "$(same "$S" 3c22b2aa849db36e)" "$S"
# Joined: f4e624b8646cd803 before contract 482E, which marks the lines on things not Known. A hand not said changes no mark: this is 482E's own sum (86f84087f34a32d9 before 464F and 452B2).
S="$("$P" estimate "$T/sixteen.json" | sha256sum | cut -c1-16)"; check "7 its estimate" "$(same "$S" 06014cba61d0889b)" "$S"

if [ "$FAILS" = 0 ]; then echo "demos/doorhand.sh: every point passes"; else echo "demos/doorhand.sh: $FAILS failed"; exit 1; fi
