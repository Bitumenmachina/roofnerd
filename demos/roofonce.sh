#!/usr/bin/env bash
# One roof over a house, and a slab's reach from the outside face (contract 542A, DECISIONS.md call 542): the
# jobs, the steps and the figures are in demos/roofonce.md, written before they were built.
# Run from the root:  demos/roofonce.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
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
cost() { local got; got="$("$P" estimate "$2" 2>&1 | grep -iE '^ *job cost' | grep -oE '\$[0-9,]+\.[0-9]{2}' | head -1)"; check "$1" "$([ "$got" = "$3" ] && echo yes || echo no)" "job cost ${got:-none}, by hand $3"; }
# roof JOB NAME POINTS EAVE [more]: what the program says, and in RC how it ended
roof() { local j="$1" n="$2" p="$3" e="$4"; shift 4; OUT="$("$P" roof "$j" "$n" --points "$p" --pitch 6:12 --eave-height "$e" "$@" "${K[@]}" 2>&1)"; RC=$?; }
refused() { check "$1" "$([ "$RC" != 0 ] && echo yes || echo no)" "refused"; check "$1" "$(cmp -s "$2" "$3" && echo yes || echo no)" "the job is as it was"; }
taken() { check "$1" "$([ "$RC" = 0 ] && echo yes || echo no)" "taken"; }
L="0,0 34,0 34,18 22,18 22,28 0,28"
# The assembled sample takes a minute to make: made beside the rest, and waited for at r5.
"$P" sixteen "$T/aq0.json" --assembled >/dev/null & SAMPLE=$!

J="$T/base.json"
"$P" new "$J" "A made-up house (not a real job)" >/dev/null
LV="$(a "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")" level)"
"$P" type "$J" wall "Ext 6" --thickness "6 in" "${K[@]}" >/dev/null
"$P" wall "$J" "$LV" "Ext 6" --points "$L" --closed --face outside --height "9 ft" "${K[@]}" >/dev/null || check setup no "no walls"
roof "$J" "Main roof" "$L" "9 ft" --overhang "1 ft"; taken setup; MAIN="$(a "$OUT" roof)"
"$P" set "$J" "$MAIN" allowance 10 "${K[@]}" >/dev/null || check setup no "no allowance"
cost setup "$J" '$10,733.13'
fresh() { J="$T/$1.json"; cp "$T/base.json" "$J"; }

echo "== r1. The roof drawn again, the overhang left off"
fresh r1; roof "$J" R2 "$L" "9 ft"
refused r1 "$J" "$T/base.json"
has r1 "$OUT" "Main roof is already over 832 SF of this ground: a second roof there would be counted twice"
has r1 "$OUT" "$MAIN overhang"; has r1 "$OUT" "remove"; has r1 "$OUT" "--over"
check r1 "$([ "$(wc -l <<<"$OUT")" = 1 ] && echo yes || echo no)" "one line"
cost r1 "$J" '$10,733.13'

echo "== r2. The eave 1 in higher"
fresh r2; roof "$J" R2 "$L" "9 ft 1 in" --overhang "1 ft"
refused r2 "$J" "$T/base.json"
has r2 "$OUT" "Main roof is already over 832 SF of this ground"
cost r2 "$J" '$10,733.13'

echo "== r3. Over it on purpose"
fresh r3; roof "$J" R2 "$L" "9 ft" --over; taken r3; R2="$(a "$OUT" roof)"
has r3 "$OUT" "R2 is over Main roof: 832 SF is roofed twice"
SAID="R2 is over Main roof: 832 SF is under both, and both are"
has r3 "$("$P" check "$J" 2>&1)" "! $SAID counted"
has r3 "$("$P" takeoff "$J" 2>&1)" "NOTE: $SAID counted"
"$P" set "$J" "$R2" allowance 10 "${K[@]}" >/dev/null || check r3 no "no allowance on R2"
cost r3 "$J" '$20,035.17'
has r3 "$("$P" check "$J" 2>&1)" "! $SAID priced"
has r3 "$("$P" takeoff "$J" 2>&1)" "NOTE: $SAID priced"
cp "$J" "$T/two.json"
"$P" remove "$J" "$MAIN" >/dev/null 2>&1 || check r3 no "Main roof not removed"
hasnt r3 "$("$P" check "$J" 2>&1)" "under both"
fresh r3b; roof "$J" R2 "$L" "9 ft" --overhang "1 ft" --over
refused r3 "$J" "$T/base.json"
has r3 "$OUT" "Main roof is already on this outline at this eave height: a second roof there would be counted twice"

echo "== r4. Other ground, and roofs that meet"
one() { # NAME POINTS [more]
  local n="$1" p="$2"; shift 2; fresh r4; roof "$J" "$n" "$p" "9 ft" "$@"; taken "r4 $n"
  hasnt "r4 $n" "$OUT" "twice"; hasnt "r4 $n" "$("$P" check "$J" 2>&1)" "under both"; hasnt "r4 $n" "$("$P" takeoff "$J" 2>&1)" "under both"; }
one Wing "40,0 50,0 50,10 40,10"
one Garage "34,0 54,0 54,18 34,18" --overhang "1 ft"
one Porch "0,-8 34,-8 34,0 0,0"

echo "== r5. The assembled sample and the architect's second roof"
wait "$SAMPLE" || check r5 no "the sample was not made"; cp "$T/aq0.json" "$T/aq.json"; cost r5 "$T/aq.json" '$355,347.19'
roof "$T/aq.json" again "0,0 40,0 40,28 0,28" "18.625 ft"
refused r5 "$T/aq.json" "$T/aq0.json"
has r5 "$OUT" "is already over 1,120 SF of this ground"
cost r5 "$T/aq.json" '$355,347.19'

echo "== r6. Two roofs in a BIM file"
"$P" export ifc "$T/two.json" "$T/two.ifc" >/dev/null
"$P" new "$T/came.json" "Made up (not a real job)" >/dev/null
"$P" import ifc "$T/came.json" "$T/two.ifc" --status Assumed --source "made-up model" >/dev/null 2>&1 || check r6 no "the file was not taken"
has r6 "$("$P" check "$T/came.json" 2>&1)" "832 SF is under both, and both are counted"

echo "== r7. A slab 6 ft past the face of its walls"
J="$T/f.json"; "$P" new "$J" "Made up (not a real job)" >/dev/null
LV="$(a "$("$P" level "$J" first --elevation "0 ft" --height "9 ft" "${K[@]}")" level)"
"$P" type "$J" wall W --thickness "6 in" "${K[@]}" >/dev/null; "$P" type "$J" floor S --thickness "4 in" "${K[@]}" >/dev/null
"$P" wall "$J" "$LV" W --points "0,0 40,0 40,28 0,28" --closed --face center --height "9 ft" "${K[@]}" >/dev/null
"$P" floor "$J" "$LV" S --points "-0.25,-0.25 10,-0.25 10,-6.25 20,-6.25 20,-0.25 40.25,-0.25 40.25,28.25 -0.25,28.25" "${K[@]}" >/dev/null
SAID="reaches 6 ft past its walls from 10,-6.25 to 20,-6.25"
has r7 "$("$P" check "$J")" "$SAID"
has r7 "$("$P" takeoff "$J")" "1,214.25 SF"
has r7 "$("$P" show "$J")" "perimeter        150 LF"
"$P" export ifc "$J" "$T/f.ifc" >/dev/null; "$P" new "$T/f2.json" "Made up (not a real job)" >/dev/null
"$P" import ifc "$T/f2.json" "$T/f.ifc" --status Assumed --source "made-up model" >/dev/null 2>&1 || check r7 no "the file was not taken"
has r7 "$("$P" check "$T/f2.json")" "$SAID"

echo "== r8. The samples save as they did"
sum() { sha256sum "$1" | cut -c1-16; }
"$P" sixteen "$T/s.json" >/dev/null; "$P" sample "$T/m.json" >/dev/null
check r8 "$([ "$(sum "$T/s.json")" = 3c22b2aa849db36e ] && echo yes || echo no)" "sixteen $(sum "$T/s.json"), was 3c22b2aa849db36e"
check r8 "$([ "$(sum "$T/m.json")" = eb238df5e295339f ] && echo yes || echo no)" "sample $(sum "$T/m.json"), was eb238df5e295339f"

echo
if [ "$FAILS" -gt 0 ]; then echo "FAIL: $FAILS of the checks above"; exit 1; fi
echo "PASS: one roof over a house, and a slab's reach from the outside face"
