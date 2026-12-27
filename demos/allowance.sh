#!/usr/bin/env bash
# An allowance stands until the estimator says its thing's lines carry it (DECISIONS.md
# call 462, which changed call 452, W1: until its detail was whole): the
# shed, the steps and the figures are in demos/allowance.md, written before they were
# built. Drawn from an empty job at the command line; every price is made up.
# Run from the root:  demos/allowance.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
# It needs Python 3 with openpyxl.
set -uo pipefail
cd "$(dirname "$0")/.."
python3 -c "import openpyxl" 2>/dev/null || { echo "demos/allowance.sh needs Python 3 with openpyxl, which is not installed"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/shed.json"
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
# A row of the recap: its name and the figure beside it.
row() { awk -v n="  $2 " '/^THE RECAP/ {on=1} on && index($0, n) == 1 {sub(n, ""); print $1 ($1 == "no" ? " " $2 : ""); exit}' <<<"$1"; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4 $2" || check "$1" no "$4 $2, by hand $3"; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
est() { EST="$("$P" estimate "$J" 2>&1)"; }
price_line() { "$P" set "$J" "$1" unit_cost "$3" --line "$2" "${K[@]}" 2>&1; }
K=(--status Known --source made-up)
# The three files written out, each to the job cost.
files() { # $1 the point, $2 the job cost by hand (4320.00)
  local got
  "$P" export estimate "$J" "$T/e.xlsx" >/dev/null && got="$(python3 tools/workbook.py "$T/e.xlsx" 2>&1)"
  if grep -E '^Recap!Job cost' <<<"$got" | tr -d ',$' | grep -qE "(^| )$2( |\$)"; then check "$1" yes "the workbook, worked out again: $(grep -E '^Recap!Job cost' <<<"$got")"; else check "$1" no "the workbook does not come to $2: $(grep -E '^Recap!Job cost' <<<"$got" || tail -2 <<<"$got")"; fi
  "$P" export estimate "$J" "$T/e.csv" >/dev/null
  is "$1" "$(python3 -c 'import csv,sys
rows=list(csv.reader(open(sys.argv[1]))); h=next(i for i,r in enumerate(rows) if "Amount" in r); c=rows[h].index("Amount")
print("%.2f" % sum(float(r[c]) for r in rows[h+1:] if len(r) > c and r[c]))' "$T/e.csv")" "$2" "the CSV's Amount column adds up to"
  "$P" export pm "$J" "$T/pm.csv" >/dev/null
  is "$1" "$(grep -E '^Job cost,' "$T/pm.csv" | head -1 | cut -d, -f2)" "$2" "the PM's budget has the job cost at"
}

"$P" new "$J" "A made-up shed (not a real job)" >/dev/null
python3 - "$T/wall.csv" <<'PY'
import csv, sys
head = ["Assembly", "Goes on", "Cost code", "Code title", "Code scheme", "Code: how sure", "Code: where from", "Line", "Cost type", "Quantity", "Stretch-out", "Stretch-out: how sure", "Stretch-out: where from", "Waste %", "Waste: how sure", "Waste: where from", "Ordered by", "Ordered at", "Whole ones only", "Ordered at: how sure", "Ordered at: where from", "Unit cost", "Unit cost: how sure", "Unit cost: where from", "Made of the element's material", "Off", "Division", "Made of"]
def row(line, kind, order, unit):
    r = dict.fromkeys(head, "")
    r.update({"Assembly": "Siding wall", "Goes on": "Wall", "Code: how sure": "Unknown", "Code: where from": "not coded", "Line": line, "Cost type": kind, "Quantity": "net_area", "Unit cost": "$?/" + unit, "Unit cost: how sure": "Unknown", "Unit cost: where from": "no price entered", "Division": "7"})
    if order:
        r.update({"Ordered by": "hr", "Ordered at": order, "Whole ones only": "no", "Ordered at: how sure": "Known", "Ordered at: where from": "made-up"})
    return [r[h] for h in head]
w = csv.writer(open(sys.argv[1], "w", newline=""))
w.writerows([head, row("Lap siding", "Material", "", "SF"), row("House wrap", "Material", "", "SF"), row("Hang siding", "Labor", "40 SF/hr", "hr")])
PY
"$P" import assemblies "$J" "$T/wall.csv" >/dev/null || exit 1
LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
TYPE="$(first "$("$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${K[@]}")")"
W1="$(first "$("$P" wall "$J" "$LEVEL" "$TYPE" --points "0,0 20,0" --height "9 ft" "${K[@]}")")"
"$P" set "$J" job-0001 overhead 10 "${K[@]}" >/dev/null
"$P" set "$J" job-0001 profit 10 "${K[@]}" >/dev/null

echo "== a1. An allowance alone"
"$P" set "$J" "$W1" allowance 24 "${K[@]}" >/dev/null
est
is a1 "$(row "$EST" "Job cost")" '$4,320.00' "the job cost is"
is a1 "$(row "$EST" "PRICE")" '$5,227.20' "the price is"
files a1 4320.00
is a1 "$(grep -c 'carried in the job cost as an allowance' "$T/e.csv")" 1 "rows of the CSV that are an allowance:"

echo "== a2. Given its assembly, with no prices"
# The wall stands alone, so which side of it is out of doors is Assumed (call 483), and its assembly's lines are of that side (call 511,
# ruling 1): the same 20 ft by 9 ft, 180 SF, and Assumed. Every figure from here that rests on a line says so with ~; none is another.
SAID="$("$P" apply "$J" "$W1" "Siding wall" --source made-up 2>&1)"
est
is a2 "$(row "$EST" "Job cost")" '$4,320.00' "the job cost is"
is a2 "$(row "$EST" "Material")" none "Material is"
is a2 "$(row "$EST" "Labor")" none "Labor is"
has a2 "$EST" "wall 1's allowance of \$4,320.00 stands: 3 lines still to price, none priced so far"
is a2 "$(awk '/^BY DIVISION/ {on=1} on && /^ *[0-9]+ / && !/ none/' <<<"$EST" | wc -l | tr -d ' ')" 0 "divisions with a figure or a line waiting:"
hasnt a2 "$SAID" "no longer carried"

echo "== a3. Some of it priced"
SAID="$(price_line "$W1" "Lap siding" 6; price_line "$W1" "House wrap" 0.50)"
est
is a3 "$(row "$EST" "Job cost")" '$4,320.00' "the job cost is"
is a3 "$(row "$EST" "PRICE")" '$5,227.20' "the price is"
is a3 "$(row "$EST" "Material")" none "Material is"
has a3 "$EST" "wall 1's allowance of \$4,320.00 stands: 1 line still to price, ~\$1,170.00 priced so far"
has a3 "$(grep -F "Lap siding" <<<"$EST" | head -1)" '1,080.00'
is a3 "$(grep -c "in no total: its allowance stands" <<<"$EST")" 3 "lines that say they are in no total:"
hasnt a3 "$SAID" "no longer carried"

echo "== a4. Written out"
files a4 4320.00

echo "== a5. All of it priced"
SAID="$(price_line "$W1" "Hang siding" 60)"
est
is a5 "$(row "$EST" "Job cost")" '$4,320.00' "priced, and nothing said of what carries it: the job cost is"
has a5 "$SAID" "wall 1's allowance of \$4,320.00 stands: every line priced, ~\$1,440.00, ~\$2,880.00 under it"
SAID="$("$P" set "$J" "$W1" carry lines 2>&1)"
est
is a5 "$(row "$EST" "Job cost")" '~$1,440.00' "the job cost is"
is a5 "$(row "$EST" "PRICE")" '~$1,742.40' "the price is"
has a5 "$SAID" "the job cost was \$4,320.00 and is now \$1,440.00"
has a5 "$SAID" "wall 1 is carried by its lines, ~\$1,440.00: ~\$2,880.00 under its allowance of \$4,320.00"
has a5 "$("$P" price "$J")" "the detail is ~\$2,880.00 under the allowance (~-66.67%)"
hasnt a5 "$EST" "stands:"

echo "== a6. Two walls, one whole and one not"
W2="$(first "$("$P" wall "$J" "$LEVEL" "$TYPE" --points "0,10 10,10" --height "9 ft" "${K[@]}")")"
"$P" set "$J" "$W2" allowance 20 "${K[@]}" >/dev/null
"$P" apply "$J" "$W2" "Siding wall" --source made-up >/dev/null
price_line "$W2" "Lap siding" 6 >/dev/null
est
is a6 "$(row "$EST" "Job cost")" '~$3,240.00' "the job cost is"
is a6 "$(row "$EST" "Material")" '~$1,170.00' "Material is"
is a6 "$(row "$EST" "Labor")" '~$270.00' "Labor is"
is a6 "$(row "$EST" "Allowances")" '$1,800.00' "Allowances are"
has a6 "$EST" "wall 2's allowance of \$1,800.00 stands: 2 lines still to price, ~\$540.00 priced so far"
hasnt a6 "$EST" "wall 1's allowance"

echo "== a7. Written out"
files a7 3240.00
cp "$J" "$T/a7.json"

echo "== a8. The rest priced, the labor switched off"
price_line "$W2" "House wrap" 0.50 >/dev/null
SAID="$("$P" labor "$J" "$W2" off --line "Hang siding" 2>&1)"
est
is a8 "$(row "$EST" "Job cost")" '~$3,240.00' "nothing said of what carries wall 2: the job cost is"
has a8 "$SAID" "wall 2's allowance of \$1,800.00 stands: every line priced, ~\$585.00, ~\$1,215.00 under it"
SAID="$("$P" set "$J" "$W2" carry lines 2>&1)"
est
is a8 "$(row "$EST" "Job cost")" '~$2,025.00' "the job cost is"
has a8 "$SAID" "wall 2 is carried by its lines, ~\$585.00: ~\$1,215.00 under its allowance of \$1,800.00"

echo "== a9. What rides on the questions for the field"
# The two walls as they were at a7, everything typed on them scaled off a plan.
J2="$T/field.json"; python3 - "$T/a7.json" "$J2" <<'PY'
import json, sys
job = json.load(open(sys.argv[1]))
def assume(v):
    if isinstance(v, dict):
        if v.get("status") == "Known" and v.get("source") == "made-up": v["status"] = "Assumed"
        for x in v.values(): assume(x)
    elif isinstance(v, list):
        for x in v: assume(x)
assume(job); json.dump(job, open(sys.argv[2], "w"))
PY
VIF="$("$P" vif "$J2" 2>&1)"
has a9 "$VIF" '$3,240.00'
has a9 "$VIF" '$1,800.00'
hasnt a9 "$VIF" '$3,780.00'
hasnt a9 "$VIF" '$2,340.00'

echo
if [ "$FAILS" -gt 0 ]; then echo "FAIL: $FAILS of the checks above"; exit 1; fi
echo "PASS: an allowance stands until its lines carry it"
