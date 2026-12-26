#!/usr/bin/env bash
# A line says what it is made of, and the price list prices it (DECISIONS.md call 384, M5a; the job, the steps and the figures
# are in demos/madeof.md, written before it was built). Two made-up walls drawn from an empty job at the command line.
# Run from the root:  demos/madeof.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# BUILDOS_OLD=<a folder holding the program as it was before call 384> makes the job of m8 with that one.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. On the program as it was, m0
# fails and the rest is not run.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
pass() { echo "PASS $1: $2"; }
fail() { echo "FAIL $1: $2"; FAILS=$((FAILS + 1)); }
check() { if [ "$2" = yes ]; then pass "$1" "$3"; else fail "$1" "$3"; fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
all() { for want in "${@:2}"; do [ "$(has "$1" "$want")" = yes ] || { echo no; return; }; done; echo yes; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
# The first line of a text, cut short (never `head` under pipefail: call 382).
one() { local x="${1%%$'\n'*}"; echo "${x:0:170}"; }
A=(--status Assumed --source made-up)
# One cost line of one thing as the estimate sheet has it, and the lines under it up to the next line: `block <estimate> <path> <line>`.
block() { awk -v t="($2)" -v l="  $3 " '/^[^ ]/ {on=index($0, t) > 0; if (got) exit; next} on && got && /^  [^ ]/ {exit} on && index($0, l) == 1 {got=1} got {print}' <<<"$1"; }
# What that line is priced at (its figure and unit), and what it comes to (its dollars).
priced_of() { block "$@" | sed -n 1p | grep -oE '[0-9]+\.[0-9]+ [A-Za-z]+' | sed -n 1p; }
amount_of() { block "$@" | sed -n 1p | grep -oE '\$[0-9,]+\.[0-9]{2}' | tail -n 1; }
nostamp() { grep -v '"timestamp":' "$1"; }

# The two walls, drawn: `draw <program> <job>`.
draw() {
  local X="$1" J="$2"
  "$X" new "$J" "Two made-up walls (not a real job)" >/dev/null
  "$X" import assemblies "$J" starter >/dev/null
  LEVEL="$(first "$("$X" level "$J" "Main" --elevation "0 ft" --height "9 ft" "${A[@]}")")"
  LAPT="$(first "$("$X" type "$J" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"
  BRICKT="$(first "$("$X" type "$J" wall "Brick, 6 in" --thickness "6 in" "${A[@]}")")"
  "$X" set "$J" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding" >/dev/null
  "$X" set "$J" "Brick, 6 in" priced_as "Exterior wall, 2x6, brick veneer" >/dev/null
  W1="$(first "$("$X" wall "$J" "$LEVEL" "$LAPT" --points "0,0 20,0" --height "9 ft" "${A[@]}")")"
  W2="$(first "$("$X" wall "$J" "$LEVEL" "$BRICKT" --points "0,30 20,30" --height "9 ft" "${A[@]}")")"
}

# ---- m0. The starter names its materials ----
echo "== m0"
J0="$T/starter.json"
"$P" new "$J0" "The starter alone (not a real job)" >/dev/null
"$P" import assemblies "$J0" starter >/dev/null
LIST="$("$P" price "$J0" list 2>&1)"
echo "$LIST" > "$T/m0-list.txt"
ROWS="$(grep -cE '^[A-Z].*  \[Material\]  \(' <<<"$LIST")"
SHEATHING="$(grep -cE '^Wall sheathing  \[Material\]' <<<"$LIST")"
BY_SHEET="$(grep -E '^Wall sheathing  \[Material\]' <<<"$LIST" | grep -c 'bought by the sheet$')"
PRICED="$(grep -E '^    estimator ' <<<"$LIST" | grep -cE '\$[0-9]')"
NOT_MATERIAL="$(grep -cE '^(Frame and sheathe the wall|Hang the siding|Building permit|Brick veneer)  \[' <<<"$LIST")"
check m0 "$([ "$ROWS" -gt 0 ] && [ "$SHEATHING" = 1 ] && [ "$BY_SHEET" = 1 ] && [ "$PRICED" = 0 ] && [ "$NOT_MATERIAL" = 0 ] && echo yes || echo no)" "the starter alone: $ROWS materials in the price list, \"Wall sheathing\" $SHEATHING row ($BY_SHEET bought by the sheet), $PRICED priced, $NOT_MATERIAL rows for a Labor, Subcontract or General conditions line; $(one "$(grep -vF 'flags:' <<<"$LIST" | grep -v '^$')")"
if [ $FAILS != 0 ]; then echo; echo "madeof: m0 fails, and the rest is not run"; exit 1; fi

J="$T/walls.json"
draw "$P" "$J"
echo "drawn: walls $W1 (lap siding) and $W2 (brick veneer)"

# ---- m1. A line reads what it is made of ----
echo "== m1"
EST="$("$P" estimate "$J" 2>&1)"
LAP="$(block "$EST" "$W1" "Lap siding")"
check m1 "$([ "$(priced_of "$EST" "$W1" "Lap siding")" = "198.00 SF" ] && [ "$(all "$LAP" 'made of "Lap siding"' "no price entered")" = yes ] && echo yes || echo no)" "wall 1's lap siding: $(priced_of "$EST" "$W1" "Lap siding") (by hand 180 x 1.10 = 198.00 SF); $(tr '\n' '|' <<<"$LAP" | tr -s ' ' | cut -c1-200)"

# ---- m2. One price, every line ----
echo "== m2"
OUT="$("$P" set "$J" "Wall sheathing" price '$18.40/sheet' "${A[@]}" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"
S1="$(priced_of "$EST" "$W1" "Wall sheathing") $(amount_of "$EST" "$W1" "Wall sheathing")"; S2="$(priced_of "$EST" "$W2" "Wall sheathing") $(amount_of "$EST" "$W2" "Wall sheathing")"
check m2a "$([ $RC = 0 ] && [ "$(has "$OUT" "prices 2 lines on 2 things")" = yes ] && [ "$S1" = '5.9063 sheet $108.68' ] && [ "$S2" = '5.9063 sheet $108.68' ] && echo yes || echo no)" "sheathing at \$18.40/sheet: exit $RC; wall 1 $S1, wall 2 $S2 (by hand 180 x 1.05 = 189 SF with the line's 5% waste, 189 / 32 = 5.9063 sheets, \$108.68 each); $(grep -F 'prices' <<<"$OUT" | cut -c1-120)"
OUT="$("$P" set "$J" "Lap siding" price '$4.25/SF' "${A[@]}" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"
check m2b "$([ $RC = 0 ] && [ "$(has "$OUT" "prices 1 line on 1 thing")" = yes ] && [ "$(amount_of "$EST" "$W1" "Lap siding")" = '$841.50' ] && echo yes || echo no)" "lap siding at \$4.25/SF: exit $RC; wall 1 $(amount_of "$EST" "$W1" "Lap siding") (by hand 198 x \$4.25 = \$841.50); $(grep -F 'prices' <<<"$OUT" | cut -c1-120)"

# ---- m3. Waste and the piece bought are kept ----
echo "== m3"
OUT="$("$P" set "$J" "Gypsum board" price '$14.75/sheet' "${A[@]}" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"
G="Gypsum board, inside face"
G1="$(priced_of "$EST" "$W1" "$G") $(amount_of "$EST" "$W1" "$G")"; G2="$(priced_of "$EST" "$W2" "$G") $(amount_of "$EST" "$W2" "$G")"
check m3 "$([ $RC = 0 ] && [ "$G1" = '6.1875 sheet $91.27' ] && [ "$G2" = '6.1875 sheet $91.27' ] && echo yes || echo no)" "gypsum board at \$14.75/sheet: exit $RC; wall 1 $G1, wall 2 $G2 (by hand 198 SF with the line's 10% waste, 198 / 32 = 6.1875 sheets, \$91.27)"

# ---- m4. A supplier's list lands ----
echo "== m4"
printf 'Material,Bought by,Price\nWall sheathing,sheet,17.90\nLap siding,SF,4.10\nGypsum board,sheet,13.95\nWeather barrier,roll,175.00\nCedar shakes,SQ,310\n' > "$T/north.csv"
OUT="$("$P" import prices "$J" "$T/north.csv" --supplier "North Yard" "${A[@]}" 2>&1)"; RC=$?
echo "$OUT" > "$T/m4-out.txt"
LIST="$("$P" price "$J" list 2>&1)"
EST="$("$P" estimate "$J" 2>&1)"
SIDE="$(sed -n '/^SUPPLIERS, SIDE BY SIDE/,$p' <<<"$EST")"
TAKEN="$(grep -cE '^ +(Wall sheathing|Lap siding|Gypsum board|Weather barrier) from North Yard' <<<"$OUT")"
check m4a "$([ $RC = 0 ] && [ "$TAKEN" = 4 ] && [ "$(all "$OUT" "not used: 1" "Cedar shakes")" = yes ] && echo yes || echo no)" "North Yard's list: exit $RC; $TAKEN prices taken; $(grep -F 'Cedar shakes' <<<"$OUT" | tr -s ' ' | cut -c1-140)"
check m4b "$([ "$(grep -cE '^    North Yard +~ \$[0-9.]+/[A-Za-z]+' <<<"$LIST")" = 4 ] && [ "$(grep -cE '^    estimator +~ \$[0-9.]+/[A-Za-z]+' <<<"$LIST")" -ge 4 ] && echo yes || echo no)" "the price list has North Yard's column beside the estimator's on $(grep -cE '^    North Yard +~ \$' <<<"$LIST") rows; $(grep -A2 -E '^Wall sheathing  \[' <<<"$LIST" | tr -s ' ' | tr '\n' '|' | cut -c1-200)"
check m4c "$([ "$(has "$SIDE" "North Yard")" = yes ] && [ "$(grep -E '^  wall [12]: Wall sheathing ' <<<"$SIDE" | grep -cF '$105.72')" = 2 ] && echo yes || echo no)" "the estimate's suppliers side by side: $(grep -E '^  wall 1: Wall sheathing ' <<<"$SIDE" | tr -s ' ') (by hand 5.90625 x \$17.90 = \$105.7219, \$105.72); $(grep -F 'lines in the total' <<<"$SIDE" | tr -s ' ')"

# ---- m5. A price typed on the line is the line's own (call 385) ----
echo "== m5"
OUT="$("$P" set "$J" "$W1" unit_cost '$5' --line "Lap siding" "${A[@]}" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"
L1="$(priced_of "$EST" "$W1" "Lap siding") $(amount_of "$EST" "$W1" "Lap siding")"
check m5a "$([ $RC = 0 ] && [ "$L1" = '198.00 SF $990.00' ] && [ "$(all "$OUT" 'the line has its own price and "ordered at" now' 'it no longer follows "Lap siding" in the price list')" = yes ] && [ "$(has "$(block "$EST" "$W1" "Lap siding")" 'made of')" = no ] && [ "$(amount_of "$EST" "$W2" "Wall sheathing")" = '$108.68' ] && echo yes || echo no)" "\$5 typed on wall 1's lap siding: exit $RC; $L1 (by hand 198 SF x \$5.00 = \$990.00); wall 2's sheathing $(amount_of "$EST" "$W2" "Wall sheathing"); $(grep -F 'no longer follows' <<<"$OUT" | tr -s ' ' | cut -c1-120)"
OUT="$("$P" set "$J" "$W1" made_of "Lap siding" --line "Lap siding" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"
check m5b "$([ $RC = 0 ] && [ "$(amount_of "$EST" "$W1" "Lap siding")" = '$841.50' ] && [ "$(all "$OUT" 'made of "Lap siding"' "the line's own \$5.00/SF is dropped")" = yes ] && [ "$(has "$(block "$EST" "$W1" "Lap siding")" 'made of "Lap siding"')" = yes ] && echo yes || echo no)" "made of \"Lap siding\" again: exit $RC; $(amount_of "$EST" "$W1" "Lap siding") (by hand 198 x \$4.25 = \$841.50); $(tr '\n' '|' <<<"$OUT" | tr -s ' ' | cut -c1-160)"
cp "$J" "$T/m5-before.json"
OUT="$("$P" set "$J" "$W1" made_of "Cedar shakes" --line "Lap siding" 2>&1)"; RC=$?
check m5c "$([ $RC != 0 ] && [ "$(all "$OUT" "price list" "Cedar shakes")" = yes ] && cmp -s "$J" "$T/m5-before.json" && echo yes || echo no)" "made of a name the price list does not have: exit $RC, the job as it was; $(one "$OUT")"

# ---- m6. One material, two prices, refused ----
echo "== m6"
HEAD="Assembly,Goes on,Cost code,Code title,Code scheme,Code: how sure,Code: where from,Line,Cost type,Quantity,Stretch-out,Stretch-out: how sure,Stretch-out: where from,Waste %,Waste: how sure,Waste: where from,Ordered by,Ordered at,Whole ones only,Ordered at: how sure,Ordered at: where from,Unit cost,Unit cost: how sure,Unit cost: where from,Made of the element's material,Off,Division,Made of"
row6() { echo "Test wall,Wall,,,,Unknown,not coded,$1,Material,face_area,,,,,,,sheet,32 SF/sheet,yes,Assumed,made-up,$2,Assumed,made-up,,,6,Test board"; }
{ echo "$HEAD"; row6 "Outside board" '$10/sheet'; row6 "Inside board" '$12/sheet'; } > "$T/two.csv"
cp "$J" "$T/m6-before.json"
OUT="$("$P" import assemblies "$J" "$T/two.csv" 2>&1)"; RC=$?
check m6 "$([ "$(all "$OUT" "row 2" "row 3" "Test board")" = yes ] && [ "$(has "$OUT" "not used: 2")" = yes ] && cmp -s "$J" "$T/m6-before.json" && echo yes || echo no)" "\"Test board\" at \$10/sheet and \$12/sheet: exit $RC, the job as it was; $(grep -F 'Test board' <<<"$OUT" | sed -n 1p | tr -s ' ' | cut -c1-200)"

# ---- m7. A table alone brings it back ----
echo "== m7"
"$P" export assemblies "$J" "$T/a1.csv" >/dev/null 2>&1
J7="$T/back.json"
"$P" new "$J7" "Another made-up job (not a real job)" >/dev/null
OUT="$("$P" import assemblies "$J7" "$T/a1.csv" 2>&1)"; RC=$?
"$P" export assemblies "$J7" "$T/a2.csv" >/dev/null 2>&1
"$P" export prices "$J" "$T/p1.csv" >/dev/null 2>&1
"$P" export prices "$J7" "$T/p2.csv" >/dev/null 2>&1
# The price list of each, less the rows of a supplier's prices (a quote is not in an assembly table).
own() { grep -vF ',North Yard,' "$1"; }
check m7a "$([ $RC = 0 ] && [ "$(has "$OUT" "not used: 0")" = yes ] && cmp -s "$T/a1.csv" "$T/a2.csv" && echo yes || echo no)" "the assemblies written out, brought into an empty job and written out again: exit $RC; $(cmp -s "$T/a1.csv" "$T/a2.csv" && echo "the same to the byte, $(wc -l < "$T/a1.csv") rows" || cmp "$T/a1.csv" "$T/a2.csv" 2>&1 | cut -c1-120)"
check m7b "$([ -s "$T/p2.csv" ] && [ "$(own "$T/p1.csv")" = "$(own "$T/p2.csv")" ] && echo yes || echo no)" "the price list of the second job against the first's, less North Yard's rows: $(( $(own "$T/p2.csv" | wc -l) - 1 )) materials and $(( $(own "$T/p1.csv" | wc -l) - 1 )), each bought by, priced and ordered at the same, how sure and where from too; $(diff <(own "$T/p1.csv") <(own "$T/p2.csv") | grep -c '^[<>]') rows differ"

# ---- m8. A job saved before reads as it was ----
echo "== m8"
if [ -n "${BUILDOS_OLD:-}" ]; then
  O="$BUILDOS_OLD/plumbline"; J8="$T/before.json"
  draw "$O" "$J8"
  for w in "$W1" "$W2"; do
    "$O" set "$J8" "$w" unit_cost '$18.40' --line "Wall sheathing" "${A[@]}" >/dev/null 2>&1
    "$O" set "$J8" "$w" unit_cost '$14.75' --line "Gypsum board, inside face" "${A[@]}" >/dev/null 2>&1
  done
  "$O" set "$J8" "$W1" unit_cost '$4.25' --line "Lap siding" "${A[@]}" >/dev/null 2>&1
  "$O" estimate "$J8" > "$T/e-old.txt" 2>&1
  "$P" estimate "$J8" > "$T/e-new.txt" 2>&1
  check m8a "$(cmp -s "$T/e-old.txt" "$T/e-new.txt" && [ "$(grep -cF '$110.40' "$T/e-new.txt")" -ge 2 ] && echo yes || echo no)" "the estimate of a job the program as it was made, read by this one: $(wc -l < "$T/e-new.txt") lines, $(diff "$T/e-old.txt" "$T/e-new.txt" | grep -c '^[<>]') differ"
  cp "$J8" "$T/before-saved.json"
  OUT="$("$P" set "$J8" "$W1" unit_cost '$4.25' --line "Lap siding" "${A[@]}" 2>&1)"; RC=$?
  CHECK="$("$P" check "$J8" 2>&1)"
  check m8b "$([ $RC = 0 ] && [ "$(nostamp "$J8")" = "$(nostamp "$T/before-saved.json")" ] && [ "$(has "$CHECK" "saving it back writes the same file")" = yes ] && echo yes || echo no)" "the same price set again by this program and the job saved: $(diff <(nostamp "$J8") <(nostamp "$T/before-saved.json") | grep -c '^[<>]') lines differ, its day stamp set aside; check: $(grep -F 'saving it back' <<<"$CHECK" | tr -s ' ' | cut -c1-120)"
else
  echo "SKIP m8: a job made by the program as it was (BUILDOS_OLD not given)"
fi

# ---- m9. Nothing else moved ----
echo "== m9"
"$P" sixteen "$T/h.json" >/dev/null 2>&1
SUM="$(sha256sum "$T/h.json" | cut -c1-16)"
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
check m9 "$([ "$SUM" = 4ef18e97639121c1 ] && echo yes || echo no)" "the sample whole house (sha256 begins) $SUM, was 4ef18e97639121c1"

echo
if [ $FAILS = 0 ]; then echo "madeof: every point passes"; else echo "madeof: $FAILS points fail"; exit 1; fi
