#!/usr/bin/env bash
# One job file, five parties: the architect, the builder in the field, a yard, two subcontractors and the homeowner (call 547; the
# figures are worked by hand in demos/five.md). Made up from end to end. Every check is made and the count of those that failed is
# at the end.
# Run from the repository root:  demos/five.sh
set -euo pipefail
cd "$(dirname "$0")/.."
ROOT="$PWD"
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"     # the name kept for this run, not the one of whoever runs it
cd "$T"
BAD=0
fail() { echo "  FAIL: $*"; BAD=$((BAD + 1)); }
one() { tr -s ' \n' '  ' <<<"$1"; }
says() { if grep -qF -- "$1" <<<"$(one "$2")"; then echo "    $1"; else fail "not said: $1"; fi; }
never() { if grep -qF -- "$1" <<<"$(one "$2")"; then fail "said, and should not be: $1"; fi; }
is() { if [ "$2" = "$3" ]; then printf '    %-58s %s\n' "$1" "$2"; else fail "$1: got $2, by hand $3"; fi; }
does() { "$P" "$@" 2>&1 || true; }
cost() { "$P" estimate "$1" | awk '/^  Job cost/ {print $3}'; }
price() { "$P" estimate "$1" | awk '/^  PRICE/ {print $2}'; }
# The words of a page, without its marks.
words() { python3 - "$1" <<'PY'
import html, re, sys
s = open(sys.argv[1], encoding="utf-8").read()
s = re.sub(r"<(script|style).*?</\1>", " ", s, flags=re.S)
print(re.sub(r"\s+", " ", html.unescape(re.sub(r"<[^>]+>", " ", s))))
PY
}

J="$T/house.json"
"$P" sixteen "$J" >/dev/null
is "the house as it starts: job cost" "$(cost "$J")" '~$394,705.37'
is "and its price" "$(price "$J")" '~$468,909.98'

echo "== 1. The architect =="
OUT="$(does export ifc "$J" house.ifc)"
says "3 levels" "$OUT"; says "20 walls" "$OUT"; says "9 doors" "$OUT"; says "17 windows" "$OUT"; says "10 rooms" "$OUT"
if python3 -c "import ifcopenshell" 2>/dev/null; then
  CHK="$(python3 "$ROOT/tools/ifc-check.py" house.ifc 2>&1 || true)"
  says "IFC4: no fault" "$CHK"
  says "3 IfcBuildingStorey, 20 IfcWall, 9 IfcDoor, 17 IfcWindow, 2 IfcSlab that are floors, 10 IfcSpace, 1 IfcRoof" "$CHK"
else
  echo "    (IfcOpenShell is not on this machine: the model is not checked against the schema here)"
fi
"$P" new arch.json "The architect's own job" >/dev/null
OUT="$(does import ifc arch.json house.ifc --status Assumed --source "the architect's model")"
says "20 walls" "$OUT"; says "9 doors" "$OUT"; says "17 windows" "$OUT"; says "10 rooms" "$OUT"
is "nothing of it arrives Known: walls marked Assumed" "$("$P" takeoff arch.json | grep -c '^  ~ walls ')" 3
OUT="$(does plan-set "$J" "first floor" plans.pdf)"
says "1 page, FLOOR PLAN" "$OUT"; says "1/4\" = 1'-0\"" "$OUT"
is "the plan set is a PDF" "$(head -c 5 plans.pdf)" "%PDF-"
says "Hard clashes: 5 (2 Known, 3 to verify)" "$(does clashes "$J")"
does export page "$J" arch.html --for architect >/dev/null
PAGE="$(words arch.html)"
says "For the architect" "$PAGE"
never '394,705.37' "$PAGE"; never '468,909.98' "$PAGE"

echo "== 2. The builder, in the field =="
says "VIF list (verify in field): 90 items, ~\$26,766.89" "$(does vif "$J")"
HP="$("$P" vif "$J" | sed -n 's/^  heat pump \[\(equipment-[0-9]*\)\].*/\1/p' | head -1)"
OUT="$(does measure "$J" "$HP" "what it is" same --source "RK on site")$(does measure "$J" "$HP" size same --source "RK on site")"
says "heat pump: what it is found as drawn" "$OUT"; says "heat pump: size found as drawn" "$OUT"
says 'the price is $468,909.98, as it was' "$OUT"
says "VIF list (verify in field): 89 items, ~\$18,966.89" "$(does vif "$J")"
CLASH="$("$P" clashes "$J" | grep -m1 'first-floor trunk, west, piece 2 of 3 \[duct-[0-9]*\] and soil stack')"
is "the trunk and the stack: a question" "$(cut -c1-4 <<<"$CLASH")" "  ~ "
DUCT="$(sed -n 's/.*\[\(duct-[0-9]*\)\].*/\1/p' <<<"$CLASH")"; PIPE="$(sed -n 's/.*\[\(pipe-[0-9]*\)\].*/\1/p' <<<"$CLASH")"
TYPE="$("$P" show "$J" "$DUCT" | sed -n 's/.*type  *Duct.*(\(type-[0-9]*\)).*/\1/p' | head -1)"
for t in "$DUCT" "$PIPE"; do for f in "line on the plan" type; do "$P" measure "$J" "$t" "$f" same --source "RK on site" >/dev/null; done; done
OUT="$(does measure "$J" "$TYPE" width same --source "RK with the tape")$(does measure "$J" "$TYPE" depth same --source "RK with the tape")"
says "width is 16 in, found as drawn" "$OUT"; says "depth is 8 in, found as drawn" "$OUT"
OUT="$(does clashes "$J")"
says "Hard clashes: 5 (3 Known, 2 to verify)" "$OUT"
is "the trunk and the stack: a finding" "$(grep -m1 'first-floor trunk, west, piece 2 of 3' <<<"$OUT" | cut -c1-4)" "    "
says "VIF list (verify in field): 85 items, ~\$18,698.44" "$(does vif "$J")"
is "the price has not moved" "$(price "$J")" '~$468,909.98'
OUT="$(does export estimate "$J" estimate.xlsx)"
says "3 sheets: Estimate, Recap, Divisions" "$OUT"
BOOK="$(python3 "$ROOT/tools/workbook.py" estimate.xlsx 2>&1 || true)"
says "Divisions!The sixteen divisions = 394705.37" "$BOOK"
never "does not come to" "$BOOK"
does export database "$J" database.xlsx >/dev/null
cp "$J" back.json; OUT="$(does import database back.json database.xlsx)"
says "no row refused" "$OUT"
if cmp -s "$J" back.json; then echo "    my database out and back: the job file is what it was"; else fail "the job file differs after its own database came back"; fi

echo "== 3. The supplier =="
OUT="$(does export supplier "$J" quote.csv)"
says "42 rows to quote" "$OUT"; says "with none of our prices" "$OUT"
is "dollar signs in the sheet to quote" "$(grep -c '\$' quote.csv || true)" 0
python3 - <<'PY'
import csv
rows = list(csv.reader(open("quote.csv", encoding="utf-8-sig")))
for r in rows:
    if r and r[0] == "Corner boards, 5/4 x 6 cedar": r[5] = "7.25"
    if r and r[0] == "Cedar lap siding, installed": r[5] = "9.10"
csv.writer(open("quoted.csv", "w", newline="", encoding="utf-8")).writerows(rows)
PY
OUT="$(does import prices "$J" quoted.csv --supplier "Hollis Yard" --status Known --source "Hollis Yard, quote of this week")"
says "42 rows read, 2 set: 40 with no price" "$OUT"
says 'Corner boards, 5/4 x 6 cedar: $7.25/LF, Hollis Yard'"'"'s quote, set on its 8 lines; ours stays' "$OUT"
says "40 rows Hollis Yard did not quote" "$OUT"
says 'the job cost is as it was: $394,705.37' "$OUT"
OUT="$("$P" price "$J" list | grep -A3 '^Corner boards, 5/4 x 6 cedar')"
says 'Hollis Yard $7.25/LF' "$OUT"; says '$928.00 cost impact' "$OUT"
SOUTH="$("$P" show "$J" | sed -n 's/^ *\(wall-[0-9]*\)  *south wall .*/\1/p' | head -1)"
[ -n "$SOUTH" ] || SOUTH="$("$P" estimate "$J" | sed -n 's/.*south wall.*(\(wall-[0-9]*\)).*/\1/p' | head -1)"
does set "$J" "$SOUTH" "unit cost" 7.25 --line "Corner boards, 5/4 x 6 cedar" --status Known --source "Hollis Yard, quote of this week" >/dev/null
is "the yard's corner boards taken on the south wall: job cost" "$(cost "$J")" '~$394,719.37'
is "and the price" "$(price "$J")" '~$468,926.61'

echo "== 4. The subcontractors =="
OUT="$(does copy "$J" plumber.json --for "Reyes Plumbing")"
says "it has 247 things and 432 lines, with sizes and quantities" "$OUT"
says "it has no hours, no costs, no markup, no other party's prices" "$OUT"
is "our cost or our price, anywhere in the plumber's file" "$(grep -c '394719\|394,719\|468926\|468,926' plumber.json || true)" 0
"$P" me "Lena Reyes" plumbing >/dev/null
STACK="$("$P" show plumber.json | sed -n 's/^ *\(pipe-[0-9]*\)  *soil stack .*/\1/p' | head -1)"; [ -n "$STACK" ] || STACK="$PIPE"
does set plumber.json "$STACK" "unit cost" 11.00 --line "Piping, installed" --status Known --source "Reyes Plumbing, price of this week" >/dev/null
"$P" me none >/dev/null
OUT="$(does compare "$J" plumber.json)"
says 'unit cost: $9.50/LF; in the copy $11.00/LF' "$OUT"
says "Lena Reyes, plumbing" "$OUT"
says 'job cost $394,719.37 now, $394,739.02 with this taken' "$OUT"
says "lines: 0 added, 0 removed, 0 changed, 0 both changed, 1 priced" "$OUT"
OUT="$(does take "$J" plumber.json --all)"
says "left for you: the job's own price stands" "$OUT"
says 'the job cost is as it was: $394,719.37' "$OUT"
OUT="$(does take "$J" plumber.json --use-copy "$STACK: Piping, installed, unit cost")"
says 'the job cost was $394,719.37 and is now $394,739.02' "$OUT"
OUT="$(does taken "$J")"
says 'unit cost: $11.00/LF (Reyes Plumbing, price of this week, Lena Reyes, plumbing' "$OUT"
says 'was $9.50/LF' "$OUT"
is "the price with the plumber's" "$(price "$J")" '~$468,949.95'
OUT="$(does export subcontractor "$J" request.csv --division 16)"
says "with none of our prices" "$OUT"
is "dollar signs in the bid request" "$(grep -c '\$' request.csv || true)" 0
python3 - <<'PY'
import csv
rows = list(csv.reader(open("request.csv", encoding="utf-8-sig")))
for r in rows:
    if r and r[0] == "Total": r[1] = "5,150.00"
    if r and r[0] == "Bid by": r[1] = "Volt Electric"
csv.writer(open("bid.csv", "w", newline="", encoding="utf-8")).writerows(rows)
PY
OUT="$(does import bid "$J" bid.csv --from "Volt Electric")"
says 'their bid: $5,150.00, their Total' "$OUT"
says 'the Estimate: ~$4,707.09, 25 lines; their bid is $442.91 over' "$OUT"
BID="$(sed -n 's/^\(bid-[0-9]*\): Volt Electric.*/\1/p' <<<"$OUT" | head -1)"
OUT="$(does award "$J" "$BID" --status Known --source "signed this week")"
says 'in the price: $5,150.00 in place of our ~$4,707.09, 25 lines' "$OUT"
says 'the price was ~$468,949.95 and is ~$469,476.13' "$OUT"
EST="$("$P" estimate "$J")"
is "job cost, by hand 394,739.02 - 4,707.09 + 5,150.00" "$(awk '/^  Job cost/ {print $3}' <<<"$EST")" '~$395,181.93'
is "overhead at 10%" "$(awk '/^  Overhead at 10%/ {print $4}' <<<"$EST")" '~$39,518.19'
is "profit at 8% on cost and overhead" "$(awk '/^  Profit at 8%/ {print $4}' <<<"$EST")" '~$34,776.01'
is "the price" "$(awk '/^  PRICE/ {print $2}' <<<"$EST")" '~$469,476.13'

echo "== 5. The homeowner =="
PROP="$("$P" proposal "$J" --good-until 2027-01-31 2>/dev/null)"
is "the Price on the proposal" "$(awk '/^Price / {print $2; exit}' <<<"$PROP")" '$469,476.13'
is "Electrical, the bid with overhead and profit folded in" "$(awk '/^  Electrical  .*\$/ {print $NF}' <<<"$PROP")" '$6,118.20'
is "its parts add up to its Price" "$(awk '/^The work, by part/ {on=1; next} on && /^  ---/ {on=0} on && /\$/ {v=$NF; gsub(/[$,]/, "", v); s+=v} END {printf "%.2f", s}' <<<"$PROP")" "469476.13"
says "Price good until January 31, 2027" "$PROP"
for w in "job cost" "Job cost" "Overhead" "overhead" "Profit" "profit" "395,181.93" "39,518.19" "34,776.01"; do never "$w" "$PROP"; done
does export page "$J" owner.html --for owner --good-until 2027-01-31 >/dev/null
PAGE="$(words owner.html)"
says "For the homeowner" "$PAGE"; says 'Price $469,476.13' "$PAGE"
for w in "job cost" "Job cost" "Overhead" "Profit" "395,181.93" "39,518.19" "34,776.01"; do never "$w" "$PAGE"; done
does export owner "$J" owner.pdf --good-until 2027-01-31 >/dev/null
is "the homeowner's page is a PDF too" "$(head -c 5 owner.pdf)" "%PDF-"

echo "== One file =="
says "Reyes Plumbing" "$(does taken "$J")"
says "Volt Electric" "$(does bids "$J")"
says "Hollis Yard" "$("$P" price "$J" list | grep -A3 '^Corner boards, 5/4 x 6 cedar')"
says "RK on site" "$("$P" show "$J" "$HP")"

echo
if [ "$BAD" = 0 ]; then echo "five: every check holds"; else echo "five: $BAD FAIL"; exit 1; fi
