#!/usr/bin/env bash
# A line typed by hand with a price and no cost type is said, not lost (DECISIONS.md call 533, contract 533A): the figures by hand
# are in demos/typedline.md, written before it was built. From an empty job at the command line; every price is made up.
# Run from the root:  demos/typedline.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4 $2" || check "$1" no "$4 $2, by hand $3"; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3 (it says: $(tr '\n' '|' <<<"$2" | cut -c1-260))"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
row() { awk -v n="  $2 " '/^THE RECAP/ {on=1} on && index($0, n) == 1 {sub(n, ""); print $1; exit}' <<<"$1"; }
# What stands under a row of the recap, up to the next row of it.
under() { awk -v n="  $2 " '/^THE RECAP/ {on=1} on && row && !/^                / {exit} on && index($0, n) == 1 {row=1} row' <<<"$1"; }
cells() { python3 -c 'import sys,zipfile,re,html
z=zipfile.ZipFile(sys.argv[1])
for n in z.namelist():
    if n.endswith(".xml"): print(html.unescape(re.sub(r"<[^>]+>", "\n", z.read(n).decode("utf-8","replace"))))' "$1"; }
K=(--status Known --source made-up)
J="$T/j.json"
"$P" new "$J" "A made-up cabin" >/dev/null
LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
TYPE="$(first "$("$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${K[@]}")")"
WALL="$(first "$("$P" wall "$J" "$LEVEL" "$TYPE" --points "0,0 20,0" --height "9 ft" "${K[@]}")")"
"$P" line "$J" "$WALL" Siding net_area --cost-type subcontract --division 7 >/dev/null
"$P" set "$J" "$WALL" unit_cost 10 --line Siding "${K[@]}" >/dev/null
"$P" set "$J" job-0001 overhead 10 "${K[@]}" >/dev/null
"$P" set "$J" job-0001 profit 10 "${K[@]}" >/dev/null
is setup "$(row "$("$P" estimate "$J")" PRICE)" '$2,178.00' "the price before the permit is"

echo "== p1. Typed, and priced"
HOW="in no price until it has a cost type: buildos cost-type $J job-0001 \"<cost type>\" --line \"Building permit\""
has p1 "$("$P" line "$J" job-0001 "Building permit" 1 --status Known --source "made-up count" --division 1 2>&1)" "$HOW"
has p1 "$("$P" set "$J" job-0001 unit_cost 1500 --line "Building permit" "${K[@]}" 2>&1)" "$HOW"

echo "== p2. The estimate"
LEFT='leaves out 1 priced line with no cost type, $1,500.00'
E="$("$P" estimate "$J")"
is p2 "$(row "$E" "Job cost")" '~$1,800.00' "the job cost is"
is p2 "$(row "$E" PRICE)" '~$2,178.00' "the price is"
has p2 "$(under "$E" "Job cost")" "! $LEFT"
has p2 "$(under "$E" PRICE)" "! $LEFT"

echo "== p3. The proposal"
PAGE="$("$P" proposal "$J" 2>"$T/builder")"
has p3 "$PAGE" "It leaves out 1 item of work that is priced and not yet in this price: Running the job"
hasnt p3 "$PAGE" "1,500"
has p3 "$(cat "$T/builder")" "the price $LEFT"
has p3 "$("$P" export owner "$J" "$T/owner.pdf" 2>&1)" "the price $LEFT"

echo "== p4. The workbook"
"$P" export estimate "$J" "$T/e.xlsx" >/dev/null 2>&1
has p4 "$(cells "$T/e.xlsx")" "$LEFT"

echo "== p5. Given its cost type"
"$P" cost-type "$J" job-0001 general --line "Building permit" >/dev/null
E="$("$P" estimate "$J")"
is p5 "$(row "$E" "Job cost")" '$3,300.00' "the job cost is"
is p5 "$(row "$E" PRICE)" '$3,993.00' "the price is"
is p5 "$(awk -v a="$(row "$E" PRICE | tr -d '$,')" 'BEGIN {printf "%.2f", a - 2178}')" 1815.00 "the price moved by"
hasnt p5 "$E" "no cost type"
hasnt p5 "$("$P" proposal "$J" 2>&1)" "leaves out"

if [ "$FAILS" -eq 0 ]; then echo "typedline: every point PASS"; else echo "typedline: $FAILS FAIL"; exit 1; fi
