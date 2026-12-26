#!/usr/bin/env bash
# The figures the estimate says are ones a reader can trust (DECISIONS.md call 490, points 4 to 7; contract 490E): the recipes and the
# figures are in demos/figuresaid.md, written before they were built. Drawn at the command line; every price is made up.
# Run from the root:  demos/figuresaid.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3"; fi; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4 $2" || check "$1" no "$4 $2, by hand $3"; }
p() { "$P" "$@" >/dev/null || { echo "FAIL: $*"; exit 1; }; }
A=(--status Assumed --source traced)
K=(--status Known --source "a made-up price")

echo "== f1"
J="$T/roof.json"
p new "$J" "A roof (not a real job)"
p roof "$J" "Main roof" --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "9 ft" "${A[@]}"
# The plane of the first long side: the first of the two of 143.1084 SF. Each is tried on a copy of the job.
PLANE=""
for x in $("$P" vif "$J" | grep -oE '\[plane-[0-9]+\]' | tr -d '[]' | sort -u); do
  cp "$J" "$T/one.json"
  p line "$T/one.json" "$x" Underlayment surface_area --cost-type material
  p set "$T/one.json" "$x" unit_cost '$0.50/SF' --line Underlayment "${K[@]}"
  if "$P" estimate "$T/one.json" | grep -qF '143.1084 SF'; then PLANE="$x"; J="$T/one.json"; break; fi
done
VIF="$("$P" vif "$J")"
has f1a "$VIF" '71.55 rides on them (1 line of the estimate, each counted once)'
ROWS="$(grep -E '^  [^ ].*\[(roof|plane)-' <<<"$VIF")"
is f1b "$(sed -n 1p <<<"$ROWS" | grep -oE '^  Main roof|with [A-Z].*' | tr -d ' ')" "Mainroof" "the first row, giving its own dollars:"
is f1c "$(sed -n 2p <<<"$ROWS" | grep -oE "\[$PLANE\]|with Main roof" | paste -sd' ')" "[$PLANE] with Main roof" "the second row:"
is f1d "$(grep -c 'with Main roof' <<<"$ROWS")" 1 "rows with the roof's dollars:"

echo "== f2"
J="$T/prices.json"
p new "$J" "A price list (not a real job)"
printf 'Material,Unit,Price\nFelt,roll,20.00\nNails,box,9.40\nLead,lb,call\n' > "$T/three.csv"
printf 'Material,Unit,Price\nFelt,roll,21.00\nNails,box,9.50\n' > "$T/two.csv"
has f2a "$("$P" import prices "$J" "$T/three.csv" --add "${A[@]}" 2>&1)" "  3 prices read, 2 set: 1 not used; 2 materials new to the job"
has f2b "$("$P" import prices "$J" "$T/three.csv" --add "${A[@]}" 2>&1)" "  3 prices read, 0 set: 2 already in the job, 1 not used"
is f2c "$("$P" import prices "$J" "$T/two.csv" "${A[@]}" 2>&1 | grep -E '^  [0-9]+ prices read')" "  2 prices read, 2 set" "the count:"

echo "== f3"
J="$T/prior.json"
p new "$J" "A prior estimate (not a real job)"
printf 'Description,Quantity,Unit,Unit cost,Amount\nPanels,700,lb,8.50,5950.00\nUnderlayment,650,SF,0.90,585.00\nGutters,120,LF,14.00,\nDumpster,1,EA,450.00,450.00\n' > "$T/before.csv"
{ cat "$T/before.csv"; echo 'Total,,,,8665.00'; } > "$T/total.csv"
is f3a "$("$P" import prior "$J" "$T/before.csv" "${A[@]}" 2>&1 | grep -E '^  [0-9]+ lines read')" "  4 lines read, 4 kept to compare" "the count:"
is f3b "$("$P" import prior "$J" "$T/total.csv" "${A[@]}" 2>&1 | grep -E '^  [0-9]+ lines read')" "  5 lines read, 4 kept to compare: 1 not used" "the count:"

echo "== f4"
J="$T/house.json"
p sixteen "$J" --assembled
WHOLE="$("$P" estimate "$J" | awk '/^ +Rounding up$/ {print; next} /^  Bought whole / {on=1; print; next} on && / worked out/ {print; next} on {exit}')"
is f4a "$(sed -n 1p <<<"$WHOLE" | tr -s ' ')" " Rounding up" "over the dollars:"
is f4b "$(sed -n 2p <<<"$WHOLE" | grep -oE '^  Bought whole')" "  Bought whole" "under it:"
has f4c "$WHOLE" "Roof sheathing: 49 sheets, 48.4248 worked out"
is f4d "$(grep -cE ': ([2-9]|[0-9]{2,}) (sheet|roll|box|bag|pail|bundle|tube|case|carton|piece),' <<<"$WHOLE")" 0 "counts over one in the singular:"

echo
if [ "$FAILS" = 0 ]; then echo "figuresaid: every point passes"; else echo "figuresaid: $FAILS fail"; fi
exit "$FAILS"
