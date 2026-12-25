#!/usr/bin/env bash
# A roof at an allowance, and what is counted twice (DECISIONS.md call 462, part B): the
# jobs, the steps and the figures are in demos/rooftwice.md, written before they were built.
# Run from the root:  demos/rooftwice.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $(grep -F -- "$3" <<<"$2" | head -1 | sed 's/^ *//')"; else check "$1" yes "it does not say: $3"; fi; }
a() { grep -oE "$2-[0-9]{4}" <<<"$1" | head -1; }
K=(--status Known --source made-up)
# line JOB THING NAME QUANTITY PRICE
line() { "$P" line "$1" "$2" "$3" "$4" --cost-type material --division 7 >/dev/null || check setup no "no line $3 on $2"; "$P" set "$1" "$2" unit_cost "$5" --line "$3" "${K[@]}" >/dev/null || check setup no "no price on $3"; }
allow() { local said; said="$("$P" set "$1" "$2" allowance "$3" "${K[@]}" 2>&1)" || check "$4" no "$said"; }
est() { "$P" estimate "$1" 2>&1; }
cost() { local got; got="$("$P" estimate "$2" 2>&1 | grep -iE '^ *job cost' | grep -oE '\$[0-9,]+\.[0-9]{2}' | head -1)"; check "$1" "$([ "$got" = "$3" ] && echo yes || echo no)" "job cost ${got:-none}, by hand $3"; }
new_roof() { "$P" new "$1" "A made-up hip roof (not a real job)" >/dev/null; "$P" roof "$1" "Main roof" --points "0,0 40,0 40,24 0,24" --pitch 6:12 --eave-height "9 ft" "${K[@]}"; }

OUT="$(new_roof "$T/base.json")"
ROOF="$(a "$OUT" roof)"
mapfile -t PLANES < <(grep -oE 'plane-[0-9]{4}' <<<"$OUT" | sort -u)
mapfile -t EAVES < <(grep -oE 'eave-[0-9]{4}' <<<"$OUT" | sort -u)
mapfile -t HIPS < <(grep -oE 'hip-[0-9]{4}' <<<"$OUT" | sort -u)
fresh() { cp "$T/base.json" "$T/$1.json"; J="$T/$1.json"; }

echo "== t1. The roof at an allowance by its area"
fresh t1
has t1 "$(est "$J")" "nothing is priced on 13 things that could be (4 roof planes, 4 eaves, 4 hips, 1 ridge)"
allow "$J" "$ROOF" 10 t1
cost t1 "$J" '$10,733.13'
hasnt t1 "$(est "$J")" "nothing is priced on"
hasnt t1 "$(est "$J")" "counted twice"
has t1 "$("$P" set "$J" "$ROOF" allowance '$10/LF' "${K[@]}" 2>&1)" "a price does not carry from one unit to another"

echo "== t2. Its planes at allowances as well"
for p in "${PLANES[@]}"; do allow "$J" "$p" 10 t2; done
cost t2 "$J" '$21,466.25'
SAID='counted twice: Main roof is at an allowance ($10,733.13), and plane 1, plane 2 and 2 more are priced on their own as well ($10,733.12): both are in the price; take one of the two off'
has t2 "$(est "$J")" "$SAID"
has t2 "$("$P" price "$J")" "$SAID"

echo "== t3. The planes at allowances and the roof priced by its area"
fresh t3
for p in "${PLANES[@]}"; do allow "$J" "$p" 10 t3; done
cost t3 "$J" '$10,733.12'
hasnt t3 "$(est "$J")" "counted twice"
line "$J" "$ROOF" Shingles surface_area 4
cost t3 "$J" '$15,026.37'
SAID='counted twice: Main roof has lines for the whole roof (Shingles), and plane 1, plane 2 and 2 more are at allowances of their own ($10,733.12): both are in the price; take one of the two off'
has t3 "$(est "$J")" "$SAID"
has t3 "$("$P" price "$J")" "$SAID"

echo "== t4. The roof at its allowance and a plane with its own line"
fresh t4
allow "$J" "$ROOF" 10 t4
line "$J" "${PLANES[0]}" Shingles surface_area 4
cost t4 "$J" '$12,235.77'
has t4 "$(est "$J")" 'counted twice: Main roof is at an allowance ($10,733.13), and plane 1 is priced on its own as well ($1,502.64): both are in the price; take one of the two off'

echo "== t5. A room's allowance over a floor's"
B="$T/box.json"
"$P" new "$B" "A made-up box (not a real job)" >/dev/null
L="$(a "$("$P" level "$B" Main --elevation "0 ft" --height "9 ft" "${K[@]}")" level)"
W="$("$P" type "$B" wall "Out 6" --thickness "6 in" "${K[@]}" | grep -oE '[a-z]+-[0-9]{4}' | head -1)"
"$P" wall "$B" "$L" "$W" --points "0,0 30,0 30,20 0,20 0,0" --height "9 ft" "${K[@]}" >/dev/null || check setup no "no walls"
R="$(a "$("$P" room "$B" "$L" "Kitchen" --at 6,8 "${K[@]}")" room)"
FT="$("$P" type "$B" floor "Slab 4" --thickness "4 in" "${K[@]}" | grep -oE '[a-z]+-[0-9]{4}' | head -1)"
OUT="$("$P" floor "$B" "$L" "$FT" --walls "${K[@]}" 2>&1)"; F="$(a "$OUT" floor)"
[ -n "$F" ] || check setup no "no floor: $OUT"
allow "$B" "$R" 150 t5
cost t5 "$B" '$86,287.50'
hasnt t5 "$(est "$B")" "counted twice"
allow "$B" "$F" 150 t5
cost t5 "$B" '$180,075.00'
SAID='allowance ($93,787.50) and Kitchen'"'"'s ($86,287.50) are over the same floor: both are in the price; if they are the same work, take one of the two off'
has t5 "$(est "$B")" "$SAID"
has t5 "$("$P" price "$B")" "$SAID"

echo "== t6. Two lines on one edge, in other words"
fresh t6
line "$J" "${EAVES[0]}" "Drip edge" true_length 2
line "$J" "$ROOF" "Metal edge, 2x2" eave_length 3
E="$(est "$J")"
has t6 "$E" '$80.00'
has t6 "$E" '$384.00'
has t6 "$E" "priced from the same length: Drip edge on eave 1, and Metal edge, 2x2 on Main roof; if they are the same work, take one of the two off"

echo "== t7. Copper on a plane of a shingled roof"
fresh t7
line "$J" "$ROOF" Shingles surface_area 4
line "$J" "${PLANES[0]}" Copper surface_area 20
E="$(est "$J")"
has t7 "$E" "counted twice: Main roof is priced whole, and plane 1 is priced on its own as well: what both carry (Copper where the roof has Shingles) is in the price twice; take one of the two off"
hasnt t7 "$E" "sheathing"

echo "== t8. A line by the roof's area is its planes and not its edges"
fresh t8
line "$J" "$ROOF" Underlayment surface_area 0.20
cost t8 "$J" '$214.66'
has t8 "$(est "$J")" "nothing is priced on 9 things that could be (4 eaves, 4 hips, 1 ridge)"
has t8 "$("$P" price "$J")" "not priced at all: 9 things that could be (4 eaves, 4 hips, 1 ridge)"
line "$J" "$ROOF" "Metal edge" eave_length 3
has t8 "$(est "$J")" "nothing is priced on 5 things that could be (4 hips, 1 ridge)"
line "$J" "${HIPS[0]}" "Hip cap" true_length 5
has t8 "$(est "$J")" "nothing is priced on 4 things that could be (3 hips, 1 ridge)"
line "$J" "$ROOF" "Hip and ridge cap" "hip_length + ridge_length" 5
hasnt t8 "$(est "$J")" "nothing is priced on"

echo
if [ "$FAILS" -gt 0 ]; then echo "FAIL: $FAILS of the checks above"; exit 1; fi
echo "PASS: a roof at an allowance, and what is counted twice said"
