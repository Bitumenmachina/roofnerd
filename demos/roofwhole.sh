#!/usr/bin/env bash
# A roof priced whole is not asked for again (DECISIONS.md call 452, W5): the roof, the
# steps and the figures are in demos/roofwhole.md, written before they were built.
# Run from the root:  demos/roofwhole.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/roof.json"
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $(grep -F -- "$3" <<<"$2" | head -1 | sed 's/^ *//')"; else check "$1" yes "it does not say: $3"; fi; }
a() { grep -oE "$2-[0-9]{4}" <<<"$1" | head -1; }
K=(--status Known --source made-up)
line() { local n=(); [[ "$3" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); "$P" line "$J" "$1" "$2" "$3" "${n[@]}" --cost-type material --division 7 >/dev/null || exit 1; "$P" set "$J" "$1" unit_cost "$4" --line "$2" "${K[@]}" >/dev/null || exit 1; }
est() { EST="$("$P" estimate "$J" 2>&1)"; }
ALL="nothing is priced on 13 things that could be (4 roof planes, 4 eaves, 4 hips, 1 ridge)"

"$P" new "$J" "A made-up hip roof (not a real job)" >/dev/null
OUT="$("$P" roof "$J" "Main roof" --points "0,0 30,0 30,20 0,20" --pitch 6:12 --eave-height "9 ft" "${K[@]}")"
ROOF="$(a "$OUT" roof)"; HIP="$(a "$OUT" hip)"; PLANE="$(a "$OUT" plane)"

echo "== r1. Nothing priced"
est
has r1 "$EST" "$ALL"

echo "== r2. A roof with its pipe boots alone"
line "$ROOF" "Pipe boots" 3 20
est
has r2 "$EST" "$ALL"

echo "== r3. The roof priced whole"
line "$ROOF" "Shingles" squares 150
line "$ROOF" "Hip and ridge cap" "hip_length + ridge_length" 5
est
has r3 "$EST" "350.00"
has r3 "$EST" "nothing is priced on 4 things that could be (4 eaves)"
has r3 "$("$P" price "$J")" "not priced at all: 4 things that could be (4 eaves)"
hasnt r3 "$EST" "counted twice"

echo "== r4. A hip cap on a hip"
line "$HIP" "Hip cap" true_length 5
est
has r4 "$EST" "75.00"
has r4 "$EST" "counted twice: Main roof is priced whole, and hip 1-2 is priced on its own as well: what both carry (Hip cap) is in the price twice; take one of the two off"

echo "== r5. A rafter on the hip"
"$P" remove-line "$J" "$HIP" "Hip cap" >/dev/null
line "$HIP" "Hip rafter, 2x10" true_length 4
est
hasnt r5 "$EST" "counted twice"

echo "== r6. Shingles on a plane"
line "$PLANE" "Shingles" squares 150
est
has r6 "$EST" "counted twice: Main roof is priced whole, and plane 1 is priced on its own as well: what both carry (Shingles) is in the price twice; take one of the two off"

echo
if [ "$FAILS" -gt 0 ]; then echo "FAIL: $FAILS of the checks above"; exit 1; fi
echo "PASS: a roof priced whole is not asked for again"
