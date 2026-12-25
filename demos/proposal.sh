#!/usr/bin/env bash
# The homeowner's page (contract 461H, call 461 point 8): the shed, the steps and the
# figures are in demos/proposal.md, written before they were built. Drawn from an empty job
# at the command line; every price is made up.
# Run from the root:  demos/proposal.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/shed.json"
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4 $2" || check "$1" no "$4 $2, by hand $3"; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3"; fi; }
hasnt() { if grep -qiF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
page() { PAGE="$("$P" proposal "$J" 2>&1)"; }
# What stands beside a name under a heading of the page.
row() { awk -v h="$2" -v n="  $3  " '$0 == h {on=1; next} on && /^[^ ]/ {exit} on && index($0, n) == 1 {sub(n, ""); sub(/^ +/, ""); print; exit}' <<<"$1"; }
# The rows of the work added up, all but the last, which is the price.
added() { awk '$0 == "The work, by part" {on=1; next} on && /^[^ ]/ {exit} on && !/^  Contract price / && match($0, /-?\$[0-9,.]+$/) {x = substr($0, RSTART); gsub(/[$,]/, "", x); s += x} END {printf "%.2f", s}' <<<"$1"; }
plain() { tr -d '$,' <<<"$1"; }
refused() { local out; if out="$("$P" export owner "$2" "$3" 2>&1)"; then check "$1" no "it was written: $out"; elif grep -qF -- "$4" <<<"$out"; then check "$1" yes "refused: $(head -1 <<<"$out")"; else check "$1" no "refused, and does not say \"$4\": $(head -1 <<<"$out" | cut -c1-200)"; fi; }
K=(--status Known --source made-up)
line() { "$P" line "$J" "$1" "$2" "$3" --cost-type "$4" --division "$5" >/dev/null || exit 1; [ -z "$6" ] || "$P" set "$J" "$1" unit_cost "$6" --line "$2" "${K[@]}" >/dev/null || exit 1; }

"$P" new "$J" "A made-up shed (not a real job)" >/dev/null || exit 1
LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(first "$("$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${K[@]}")")"
FT="$(first "$("$P" type "$J" floor "Wood floor" --thickness "10 in" "${K[@]}")")"
NT="$(first "$("$P" type "$J" window "window 4 by 3" --width "4 ft" --height "3 ft" "${K[@]}")")"
W1="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "0,0 20,0" --height "9 ft" "${K[@]}")")"
W2="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "0,20 10,20" --height "9 ft" --status Assumed --source made-up)")"
F1="$(first "$("$P" floor "$J" "$LEVEL" "$FT" --points "0,2 20,2 20,12 0,12" "${K[@]}")")"
N1="$(first "$("$P" window "$J" "$W1" "$NT" --offset "3 ft" --sill "3 ft" "${K[@]}")")"
N2="$(first "$("$P" window "$J" "$W1" "$NT" --offset "12 ft" --sill "3 ft" "${K[@]}")")"
line job-0001 "Footings" 1 subcontract 3 1000
line "$W1" "Framing" net_area subcontract 6 3
line "$W2" "Plaster" net_area subcontract 9 2.35
line job-0001 "Service panel" 1 subcontract 16 437.25
"$P" set "$J" "$F1" allowance 7.50 "${K[@]}" >/dev/null || exit 1
WORK="The work, by part"

echo "== p1. Before overhead and profit"
page
has p1 "$PAGE" "A made-up shed (not a real job)"
is p1 "$(grep -E '^Contract price ' <<<"$PAGE" | sed -E 's/^Contract price +//')" "no price yet" "the Contract price is"
is p1 "$(row "$PAGE" "$WORK" Concrete)" "no price yet" "Concrete is"
is p1 "$(row "$PAGE" "$WORK" Finishes)" "no price yet" "Finishes is"
is p1 "$(row "$PAGE" "Allowances in this price" "Floor 1")" '$1,500.00' "floor 1's allowance is"
for x in 1,000.00 468.00 211.50 437.25 '$0.00'; do hasnt p1 "$PAGE" "$x"; done

echo "== p2. The page"
"$P" set "$J" job-0001 overhead 8 "${K[@]}" >/dev/null
"$P" set "$J" job-0001 profit 10 "${K[@]}" >/dev/null
page; echo "$PAGE" | sed 's/^/    | /'
is p2 "$(awk '/^  PRICE/ {print $2}' <<<"$("$P" estimate "$J")" | tr -d '~')" '$4,296.70' "the estimate's price is"
is p2 "$(grep -E '^Contract price ' <<<"$PAGE" | grep -oE '\$[0-9,.]+')" '$4,296.70' "the Contract price is"
has p2 "$PAGE" "Not firm yet: some figures in it are assumed"
is p2 "$(row "$PAGE" "$WORK" Concrete)" '$1,321.22' "Concrete is"
is p2 "$(row "$PAGE" "$WORK" "Framing and carpentry")" '$618.33' "Framing and carpentry is"
is p2 "$(row "$PAGE" "$WORK" Finishes)" '$279.44' "Finishes is"
is p2 "$(row "$PAGE" "$WORK" Electrical)" '$577.71' "Electrical is"
is p2 "$(row "$PAGE" "$WORK" Allowances)" '$1,500.00' "Allowances are"
is p2 "$(added "$PAGE")" 4296.70 "the rows add up to"
is p2 "$(awk -v h="$WORK" '$0 == h {on=1; next} on && /^[^ ]/ {exit} on && /[A-Za-z]/ {print $1}' <<<"$PAGE" | paste -sd' ')" "Concrete Framing Finishes Electrical Allowances Contract" "the rows are, in order,"
is p2 "$(row "$PAGE" "Allowances in this price" "Floor 1")" '$1,500.00' "floor 1's allowance is"
has p2 "$PAGE" "2 windows are drawn and not priced"
has p2 "$PAGE" '$279.44 of this price rests on 1 thing'
is p2 "$("$P" vif "$J" | grep -oE '\$[0-9,.]+ rides on them' | head -1)" '$211.50 rides on them' "the verify list, in cost, says"
has p2 "$PAGE" "Price good until"

echo "== p3. No cost, quantity, unit cost, overhead or profit"
for x in 1,000.00 468.00 211.50 437.25 2,116.75 3,616.75 289.34 390.61 3,906.09 156 200 7.50 2.35 'SF' ' EA' overhead profit cost markup quantity division; do hasnt p3 "$PAGE" "$x"; done

echo "== p4. A line with no price"
line "$W2" "Paint" net_area subcontract 9 ""
page
is p4 "$(grep -E '^Contract price ' <<<"$PAGE" | grep -oE '\$[0-9,.]+')" '$4,296.70' "the Contract price is"
has p4 "$PAGE" "It leaves out 1 item of work with no price yet: Finishes"

echo "== p5. Everything priced and measured"
"$P" remove-line "$J" "$W2" "Paint" >/dev/null
"$P" remove "$J" "$N1" >/dev/null; "$P" remove "$J" "$N2" >/dev/null
"$P" measure "$J" "$W2" "wall line" same --source tape >/dev/null || check p5 no "wall 2's line was not measured"
"$P" measure "$J" "$W2" height "9 ft" --source tape >/dev/null || check p5 no "wall 2's height was not measured"
"$P" measure "$J" "$W2" type same --source "looked at" >/dev/null || check p5 no "wall 2's type was not checked"
line "$F1" "Oak floor" 1 subcontract 9 1501
"$P" set "$J" "$F1" carry lines >/dev/null || check p5 no "floor 1 was not told to be carried by its lines"
page; echo "$PAGE" | sed 's/^/    | /'
is p5 "$(grep -E '^Contract price ' <<<"$PAGE" | sed -E 's/^Contract price +//')" '$4,383.42' "the Contract price is"
is p5 "$(row "$PAGE" "$WORK" Concrete)" '$1,188.00' "Concrete is"
is p5 "$(row "$PAGE" "$WORK" "Framing and carpentry")" '$641.52' "Framing and carpentry is"
is p5 "$(row "$PAGE" "$WORK" Finishes)" '$2,034.45' "Finishes is"
is p5 "$(row "$PAGE" "$WORK" Electrical)" '$519.45' "Electrical is"
is p5 "$(added "$PAGE")" 4383.42 "the rows add up to"
has p5 "$PAGE" "The price covers everything drawn"
for x in Allowances "Still to be checked" "Not firm" "leaves out"; do hasnt p5 "$PAGE" "$x"; done

echo "== p6. The PDF"
SAID="$("$P" export owner "$J" "$T/shed.pdf" 2>&1)" || check p6 no "it was not written"
hasnt p6 "$SAID" "not lettered as written"
is p6 "$("$P" page "$T/shed.pdf" 2>&1 | grep -oE 'page 1 of [0-9]+: .*\(8\.5 by 11 in\)' | grep -oE 'of [0-9]+|\(.*\)' | paste -sd' ')" "of 1 (8.5 by 11 in)" "the PDF is page 1"
refused p6 "$J" "$T/shed.txt" ".pdf"
echo words > "$T/words.pdf"; refused p6 "$J" "$T/words.pdf" "is not a PDF"
cp "$J" "$T/job.pdf"; refused p6 "$T/job.pdf" "$T/job.pdf" "is the job itself"
has p6 "$("$P" export owner "$J" "$T/shed.pdf" 2>&1)" "wrote over"

echo "== p7. The sample whole house"
"$P" sixteen "$T/house.json" >/dev/null
J="$T/house.json"; page
PRICE="$(awk '/^  PRICE/ {print $2}' <<<"$("$P" estimate "$J")" | tr -d '~')"
is p7 "$(grep -E '^Contract price ' <<<"$PAGE" | grep -oE '\$[0-9,.]+')" "${PRICE:-no price in the estimate}" "the Contract price is"
is p7 "$(added "$PAGE")" "$(plain "$PRICE")" "the rows add up to"
"$P" export owner "$J" "$T/house.pdf" || check p7 no "it was not written"
is p7 "$("$P" page "$T/house.pdf" 2>&1 | grep -oE 'page 1 of [0-9]+')" "page 1 of 1" "the PDF is"

echo "== p8. An allowance on a thing not measured"
J="$T/two.json"
"$P" new "$J" "Two made-up walls (not a real job)" >/dev/null
A=(--status Assumed --source made-up)
LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(first "$("$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${K[@]}")")"
W1="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "0,0 10,0" --height "9 ft" "${A[@]}")")"
W2="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "0,20 10,20" --height "9 ft" "${A[@]}")")"
"$P" set "$J" "$W1" allowance 20 "${K[@]}" >/dev/null
line "$W2" "Framing" net_area subcontract 6 2
line job-0001 "Footings" 1 subcontract 3 1000
for m in overhead profit; do "$P" set "$J" job-0001 $m 10 "${K[@]}" >/dev/null; done
page
is p8 "$(grep -E '^Contract price ' <<<"$PAGE" | grep -oE '\$[0-9,.]+')" '$3,605.80' "the Contract price is"
is p8 "$(added "$PAGE")" 3605.80 "the rows add up to"
is p8 "$("$P" vif "$J" | grep -oE '\$[0-9,.]+ rides on them' | head -1)" '$1,980.00 rides on them' "the verify list, in cost, says"
has p8 "$PAGE" '$2,075.46 of this price rests on 2 things'

echo
if [ "$FAILS" = 0 ]; then echo "demos/proposal.sh: every point passes"; else echo "demos/proposal.sh: $FAILS FAILED"; exit 1; fi
