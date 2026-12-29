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
page() { PAGE="$("$P" proposal "$J" "$@" 2>&1)"; }
A201="Overhead and profit are in the price, not in the allowances"
price() { grep -E '^Price ' <<<"$1" | sed -E 's/^Price +//'; }
# What stands beside a name under a heading of the page.
row() { awk -v h="$2" -v n="  $3  " '$0 == h {on=1; next} on && /^[^ ]/ {exit} on && index($0, n) == 1 {sub(n, ""); sub(/^ +/, ""); print; exit}' <<<"$1"; }
# The rows of the work added up, all but the last, which is the price.
added() { awk '$0 == "The work, by part" {on=1; next} on && /^[^ ]/ {exit} on && !/^  Price / && match($0, /-?\$[0-9,.]+$/) {x = substr($0, RSTART); gsub(/[$,]/, "", x); s += x} END {printf "%.2f", s}' <<<"$1"; }
plain() { tr -d '$,' <<<"$1"; }
refused() { local out; if out="$("$P" export owner "$2" "$3" 2>&1)"; then check "$1" no "it was written: $out"; elif grep -qF -- "$4" <<<"$out"; then check "$1" yes "refused: $(head -1 <<<"$out")"; else check "$1" no "refused, and does not say \"$4\": $(head -1 <<<"$out" | cut -c1-200)"; fi; }
K=(--status Known --source made-up)
line() { local n=(); [[ "$3" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); "$P" line "$J" "$1" "$2" "$3" "${n[@]}" --cost-type "$4" --division "$5" >/dev/null || exit 1; [ -z "$6" ] || "$P" set "$J" "$1" unit_cost "$6" --line "$2" "${K[@]}" >/dev/null || exit 1; }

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
is p1 "$(price "$PAGE")" "no price yet" "the Price is"
is p1 "$(row "$PAGE" "$WORK" Concrete)" "no price yet" "Concrete is"
is p1 "$(row "$PAGE" "$WORK" Finishes)" "no price yet" "Finishes is"
is p1 "$(row "$PAGE" "Yours to decide" "Allowance: Wood floor")" '$1,500.00' "floor 1's allowance is"
for x in 1,000.00 468.00 211.50 437.25 '$0.00'; do hasnt p1 "$PAGE" "$x"; done

echo "== p2. The page"
"$P" set "$J" job-0001 overhead 8 "${K[@]}" >/dev/null
"$P" set "$J" job-0001 profit 10 "${K[@]}" >/dev/null
page; echo "$PAGE" | sed 's/^/    | /'
is p2 "$(awk '/^  PRICE/ {print $2}' <<<"$("$P" estimate "$J")" | tr -d '~')" '$4,296.70' "the estimate's price is"
is p2 "$(grep -E '^Price ' <<<"$PAGE" | grep -oE '\$[0-9,.]+')" '$4,296.70' "the Price is"
has p2 "$PAGE" "Not firm yet: some figures in it are assumed"
is p2 "$(row "$PAGE" "$WORK" Concrete)" '$1,321.22' "Concrete is"
is p2 "$(row "$PAGE" "$WORK" "Framing and carpentry")" '$618.33' "Framing and carpentry is"
is p2 "$(row "$PAGE" "$WORK" Finishes)" '$279.44' "Finishes is"
is p2 "$(row "$PAGE" "$WORK" Electrical)" '$577.71' "Electrical is"
is p2 "$(row "$PAGE" "$WORK" Allowances)" '$1,500.00' "Allowances are"
is p2 "$(added "$PAGE")" 4296.70 "the rows add up to"
is p2 "$(awk -v h="$WORK" '$0 == h {on=1; next} on && /^[^ ]/ {exit} on && /[A-Za-z]/ {print $1}' <<<"$PAGE" | paste -sd' ')" "Concrete Framing Finishes Electrical Allowances Price" "the rows are, in order,"
is p2 "$(row "$PAGE" "Yours to decide" "Allowance: Wood floor")" '$1,500.00' "floor 1's allowance is"
has p2 "$PAGE" "Leaves out: 2 windows, not priced"
has p2 "$PAGE" '$279.44 of this price rests on 1 thing'
is p2 "$("$P" vif "$J" | grep -oE '\$[0-9,.]+ cost impact' | head -1)" '$211.50 cost impact' "the verify list, in cost, says"
hasnt p2 "$("$P" proposal "$J" 2>/dev/null)" "Price good until"
has p2 "$PAGE" "$A201"
for x in "Contract price" "Still to verify" "no overhead"; do hasnt p2 "$PAGE" "$x"; done

echo "== p9. The page, the PDF and the web page say the same"
beside() { # beside <point> <what> [--good-until <date>]
  local pt="$1" name="$2"; shift 2
  "$P" proposal "$J" "$@" > "$T/$name.txt" 2>/dev/null
  "$P" export owner "$J" "$T/$name.pdf" "$@" >/dev/null 2>&1 || check "$pt" no "$name: the PDF was not written"
  "$P" export page "$J" "$T/$name.html" --for owner "$@" >/dev/null 2>&1 || check "$pt" no "$name: the web page was not written"
  if ! command -v pdftotext >/dev/null; then echo "$pt: pdftotext is not here; the PDF's words are not checked"; return; fi
  pdftotext -raw "$T/$name.pdf" "$T/$name.pdf.txt"
  local said; said="$(python3 -I demos/proposal/beside.py "$T/$name.txt" "$T/$name.pdf.txt" "$T/$name.html" 2>&1)" && check "$pt" yes "$name: $said" || check "$pt" no "$name: $said"
}
beside p9 shed --good-until 2027-01-31
has p9 "$(cat "$T/shed.txt")" "Price good until January 31, 2027"

echo "== p10. A date not given, and one that is no date"
SAID="$("$P" proposal "$J" 2>&1 >/dev/null)"
has p10 "$SAID" "Price good until"
for bad in 2027-02-30 soon 31/01/2027; do
  if out="$("$P" proposal "$J" --good-until "$bad" 2>&1)"; then check p10 no "$bad was taken"; else has p10 "$out" "2027-01-31"; fi
done

echo "== p3. No cost, quantity, unit cost, overhead or profit"
for x in 1,000.00 468.00 211.50 437.25 2,116.75 3,616.75 289.34 390.61 3,906.09 156 200 7.50 2.35 'SF' ' EA' overhead profit cost markup quantity division; do hasnt p3 "$(grep -vF "$A201" <<<"$PAGE")" "$x"; done

echo "== p4. A line with no price"
line "$W2" "Paint" net_area subcontract 9 ""
page
is p4 "$(grep -E '^Price ' <<<"$PAGE" | grep -oE '\$[0-9,.]+')" '$4,296.70' "the Price is"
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
is p5 "$(price "$PAGE")" '$4,383.42' "the Price is"
is p5 "$(row "$PAGE" "$WORK" Concrete)" '$1,188.00' "Concrete is"
is p5 "$(row "$PAGE" "$WORK" "Framing and carpentry")" '$641.52' "Framing and carpentry is"
is p5 "$(row "$PAGE" "$WORK" Finishes)" '$2,034.45' "Finishes is"
is p5 "$(row "$PAGE" "$WORK" Electrical)" '$519.45' "Electrical is"
is p5 "$(added "$PAGE")" 4383.42 "the rows add up to"
has p5 "$PAGE" "The price covers everything drawn"
has p5 "$PAGE" "Floor 1: the allowance was \$1,500.00"
is p5 "$(grep -oE '^ +What is chosen is in the price: with overhead and profit, \$[0-9.,]+ more than its allowance$' <<<"$PAGE" | grep -oE '\$[0-9.,]+')" '$1.19' "over the allowance by"
for x in Allowances "Yours to decide" "Still to be checked" "Not firm" "leaves out"; do hasnt p5 "$PAGE" "$x"; done

echo "== p6. The PDF"
SAID="$("$P" export owner "$J" "$T/shed.pdf" 2>&1)" || check p6 no "it was not written"
hasnt p6 "$SAID" "not lettered as written"
is p6 "$("$P" page "$T/shed.pdf" 2>&1 | grep -oE 'page 1 of [0-9]+: .*\(8\.5 by 11 in\)' | grep -oE 'of [0-9]+|\(.*\)' | paste -sd' ')" "of 1 (8.5 by 11 in)" "the PDF is page 1"
refused p6 "$J" "$T/shed.txt" ".pdf"
echo words > "$T/words.pdf"; refused p6 "$J" "$T/words.pdf" "is not a PDF"
cp "$J" "$T/job.pdf"; refused p6 "$T/job.pdf" "$T/job.pdf" "is the job itself"
has p6 "$("$P" export owner "$J" "$T/shed.pdf" 2>&1)" "wrote over"

if command -v pdftotext >/dev/null; then
  "$P" export owner "$J" "$T/shed.pdf" >/dev/null 2>&1
  has p6 "$(pdftotext -raw "$T/shed.pdf" - 2>&1)" "The price covers everything drawn"
  has p6 "$(pdffonts "$T/shed.pdf" 2>&1)" "Helvetica-Bold"
fi

echo "== p7. The sample whole house"
"$P" sixteen "$T/house.json" >/dev/null
J="$T/house.json"; page
PRICE="$(awk '/^  PRICE/ {print $2}' <<<"$("$P" estimate "$J")" | tr -d '~')"
is p7 "$(grep -E '^Price ' <<<"$PAGE" | grep -oE '\$[0-9,.]+')" "${PRICE:-no price in the estimate}" "the Price is"
is p7 "$(added "$PAGE")" "$(plain "$PRICE")" "the rows add up to"
"$P" export owner "$J" "$T/house.pdf" || check p7 no "it was not written"
is p7 "$("$P" page "$T/house.pdf" 2>&1 | grep -oE 'page 1 of [0-9]+')" "page 1 of 1" "the PDF is"
is p7 "$("$P" page "$T/house.pdf" 2>&1 | grep -oE '\(8\.5 by 11 in\)')" "(8.5 by 11 in)" "on one sheet,"
beside p7 house --good-until 2027-01-31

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
is p8 "$(grep -E '^Price ' <<<"$PAGE" | grep -oE '\$[0-9,.]+')" '$3,605.80' "the Price is"
is p8 "$(added "$PAGE")" 3605.80 "the rows add up to"
is p8 "$("$P" vif "$J" | grep -oE '\$[0-9,.]+ cost impact' | head -1)" '$1,980.00 cost impact' "the verify list, in cost, says"
has p8 "$PAGE" '$2,075.46 of this price rests on 2 things'

echo "== p11. Allowances alone: what overhead and profit are said to be (the judge's job)"
J="$T/alone.json"
"$P" new "$J" "A made-up floor (not a real job)" >/dev/null
LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
FT="$(first "$("$P" type "$J" floor "Tile" --thickness "1 in" "${K[@]}")")"
F1="$(first "$("$P" floor "$J" "$LEVEL" "$FT" --points "0,0 10,0 10,10 0,10" "${K[@]}")")"
"$P" set "$J" "$F1" allowance 7.50 "${K[@]}" >/dev/null || exit 1
"$P" set "$J" job-0001 overhead 10 "${K[@]}" >/dev/null; "$P" set "$J" job-0001 profit 8 "${K[@]}" >/dev/null
page
# 100 SF x 7.50 = 750.00; overhead 75.00; profit 8 % of 825.00 = 66.00; price 891.00.
is p11 "$(price "$PAGE")" '$891.00' "the Price is"
is p11 "$(row "$PAGE" "Yours to decide" "Allowance: Floor, Tile")" '$750.00' "the allowance is"
has p11 "$PAGE" "$A201"
for x in "no overhead" "no profit"; do hasnt p11 "$PAGE" "$x"; done

echo "== p12. The roof is the roof"
J="$T/plain.json"
"$P" house "$J" >/dev/null || exit 1
page
has p12 "$(grep -F "Drawn, not priced: " <<<"$PAGE")" "the roof"
for x in "roof slope" "roof edge" "roof ridge" "roof valley"; do hasnt p12 "$PAGE" "$x"; done

echo
if [ "$FAILS" = 0 ]; then echo "demos/proposal.sh: every point passes"; else echo "demos/proposal.sh: $FAILS FAILED"; exit 1; fi
