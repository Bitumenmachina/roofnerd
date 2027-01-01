#!/usr/bin/env bash
# The verify-in-field list carries the right dollars (DECISIONS.md call 462, part C): the
# recipes and the figures are in demos/riding.md, written before they were built. Drawn
# from empty jobs at the command line; every price is made up.
# Run from the root:  demos/riding.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
# It needs Python 3 with openpyxl.
set -uo pipefail
cd "$(dirname "$0")/.."
python3 -c "import openpyxl" 2>/dev/null || { echo "demos/riding.sh needs Python 3 with openpyxl, which is not installed"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4 $2" || check "$1" no "$4 $2, by hand $3"; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
K=(--status Known --source plan)
A=(--status Assumed --source traced)
p() { "$P" "$@" >/dev/null || { echo "FAIL: $*"; exit 1; }; }
cost() { "$P" estimate "$1" | awk '/^THE RECAP/ {on=1} on && index($0, "  Job cost ") == 1 {print $3; exit}'; }
# The question on a thing, as the list words it: what follows its path on its row.
row() { "$P" vif "$1" | grep -F "[$2] (" | sed -E 's/^.*\] \([a-z ]+\)(, on [^:]+)?: //' | head -1; }
line() { p line "$1" "$2" "$3" "$4" --cost-type material; [ -z "${5:-}" ] || p set "$1" "$2" unit_cost "$5" --line "$3" "${K[@]}"; }
levels() { # $1 the job, the rest how sure its levels are
  local j="$1"; shift
  p new "$j" "Riding (not a real job)"
  p level "$j" ground --elevation "0 ft" --height "9 ft" "$@"
  p level "$j" upper --elevation "9 ft" --height "8 ft" "$@"
}
house_a() {
  levels "$1" "${A[@]}"
  p type "$1" wall "ext 6" --thickness "6 in" "${A[@]}"
  p type "$1" door entry --width "3 ft" --height "7 ft" "${A[@]}"
  p wall "$1" level-0002 type-0004 --points "0,0 20,0" --top level-0003 "${A[@]}"
  p wall "$1" level-0002 type-0004 --points "20,0 20,10" --top level-0003 "${A[@]}"
  p door "$1" wall-0006 type-0005 --offset "5 ft" --sill "0 ft" "${A[@]}"
  line "$1" wall-0006 Siding net_area 6; line "$1" wall-0006 Plate plan_length 2
  line "$1" wall-0007 Siding net_area 6; line "$1" door-0008 "Door casing" "2*height + width" 3
}
# Every cell of every sheet of a workbook, a row a line, its cells parted by a bar.
cells() { python3 -c 'import openpyxl,sys
for s in openpyxl.load_workbook(sys.argv[1]).worksheets:
    for r in s.iter_rows(values_only=True):
        print("|".join("" if c is None else str(c) for c in r))' "$1"; }

echo "== r1. An allowance rides on what its quantity rests on"
J="$T/z.json"; levels "$J" "${A[@]}"
p type "$J" wall w --thickness "6 in" "${K[@]}"
p wall "$J" level-0002 type-0004 --points "0,0 20,0" --top level-0003 "${K[@]}"
p set "$J" wall-0005 allowance 24 "${K[@]}"
is r1 "$(row "$J" level-0002)" '~$4,320.00, 1 line' "on the ground level:"
is r1 "$(row "$J" level-0003)" 'with ground (~$4,320.00, 1 line)' "on the upper level:"
has r1 "$("$P" vif "$J")" 'VIF list (verify in field): 2 items, ~$4,320.00 cost impact on 1 line item, each counted once.'
p measure "$J" level-0002 "level height" "10 ft" --source JM
is r1 "$(cost "$J")" '~$4,800.00' "measured 10 ft, the job cost is"
J="$T/d.json"; levels "$J" "${K[@]}"
p type "$J" wall w --thickness "6 in" "${K[@]}"
p type "$J" door entry --width "3 ft" --height "7 ft" "${A[@]}"
p wall "$J" level-0002 type-0004 --points "0,0 20,0" --top level-0003 "${K[@]}"
p door "$J" wall-0006 type-0005 --offset "5 ft" --sill "0 ft" "${K[@]}"
p set "$J" wall-0006 allowance 10 "${K[@]}"
is r1 "$(row "$J" type-0005)" '~$1,590.00, 1 line' "on the door's type:"   # "with door 1 (...)" before call 564: the door's hand carried its wall
p measure "$J" type-0005 width "4 ft" --source JM
is r1 "$(cost "$J")" '~$1,520.00' "measured 4 ft wide, the job cost is"
J="$T/r.json"; p new "$J" "A roof (not a real job)"
p roof "$J" "Main roof" --points "0,0 30,0 30,20 0,20" --pitch 6:12 --eave-height "8 ft" "${A[@]}"
for plane in $(grep -oE '"plane-[0-9]+"' "$J" | tr -d '"' | sort -u); do p set "$J" "$plane" allowance 2 "${K[@]}"; done
is r1 "$(row "$J" "$(grep -oE 'roof-[0-9]+' "$J" | head -1)")" '~$1,341.64, 4 lines' "on the roof:"
J="$T/b.json"; house_a "$J"
line "$J" wall-0007 "Paint sub" net_area
p set "$J" wall-0007 allowance 20 "${K[@]}"
# (An allowance is on the outside face its lines read, 10.25 x 9 = 92.25 SF at $20: call 543. It was 2,767.50, on 90 SF.)
is r1 "$(row "$J" level-0002 | cut -d, -f1,2)" '~$2,812.50' "beside lines, on the ground level:"
is r1 "$("$P" vif "$J" | grep -E '^  [^ ].*\[' | head -1 | grep -oE 'level-[0-9]+')" level-0002 "the first question is on"

echo "== r2. No dollars on a value that can move none"
J="$T/a.json"; house_a "$J"
p measure "$J" level-0002 elevation same --source JM
p measure "$J" level-0002 "level height" same --source JM
is r2 "$(cost "$J")" '~$1,612.50' "the job cost is"
is r2 "$(row "$J" level-0003)" 'no cost impact' "on the upper level:"
has r2 "$("$P" vif "$J")" 'measure: ~level height'
is r2 "$(row "$J" wall-0006)" '~$1,008.00, 2 lines' "on wall 1:"
is r2 "$(row "$J" door-0008)" '~$1,018.50, 2 lines' "on door 1:"
is r2 "$(row "$J" type-0005)" 'with door 1 (~$1,018.50, 2 lines)' "on the door's type:"
is r2 "$(row "$J" wall-0007)" '~$553.50, 1 line' "on wall 2:"
"$P" export field-sheet "$J" "$T/f.csv" >/dev/null
rides() { python3 -c 'import csv,sys
thing, value = sys.argv[2].split(" ", 1); ref = str(int(thing.rsplit("-", 1)[1])) + " " + value  # by its number since call 464
rows=list(csv.reader(open(sys.argv[1]))); print(next(r[5] for r in rows if len(r) > 9 and r[9] == ref))' "$T/f.csv" "$1"; }
is r2 "$(rides "door-0008 type")" '$1,018.50' "the field sheet, the door's type:"
is r2 "$(rides "door-0008 center, along the wall")" 'no dollars' "the field sheet, its center:"
is r2 "$(rides "door-0008 sill")" 'no dollars' "the field sheet, its sill:"
is r2 "$(rides "type-0005 width")" '$1,018.50' "the field sheet, the type's width:"
cp "$J" "$T/a2.json"
p measure "$T/a2.json" level-0003 "level height" "10 ft" --source JM
p measure "$T/a2.json" door-0008 "center, along the wall" "9 ft" --source JM
p measure "$T/a2.json" door-0008 sill "1 in" --source JM
is r2 "$(cost "$T/a2.json")" '~$1,612.50' "the upper level 10 ft, the center 4 ft over and the sill 1 in up, the job cost is"
cp "$J" "$T/a3.json"; p measure "$T/a3.json" door-0008 type same --source JM
# "no dollars" at once before call 485: its hand is a question of its own now, and the same two lines ride on that until it is said.
is r2 "$(row "$T/a3.json" door-0008)" '~$51.00, 1 line' "its type found as drawn and its hand not said, on door 1:"   # ~$1,018.50, 2 lines before call 564
p set "$T/a3.json" door-0008 hinge first --status Known --source JM; p set "$T/a3.json" door-0008 swing left --status Known --source JM
is r2 "$(row "$T/a3.json" door-0008)" 'no cost impact' "its type found as drawn and its hand said, on door 1:"

echo "== r3. The sheets say their rows share lines"
ONCE='Rows share line items: do not add them up. Each counted once, ~$1,612.50 cost impact on 4 line items.'   # call 565: "$1,612.50 (Assumed) rides on them (4 lines)" before
for what in pm vif field-sheet; do
  "$P" export "$what" "$J" "$T/$what.csv" >/dev/null; "$P" export "$what" "$J" "$T/$what.xlsx" >/dev/null
  has r3 "$(cat "$T/$what.csv")" "$ONCE"; has r3 "$(cells "$T/$what.xlsx")" "$ONCE"
done
has r3 "$("$P" import field-sheet "$J" "$T/field-sheet.csv" 2>&1)" "no value was measured"

echo "== r4. A confirmed clash stays in front of the PM"
J="$T/c.json"; levels "$J" "${K[@]}"
p type "$J" duct 12x8 --width "12 in" --depth "8 in" "${K[@]}"
p type "$J" pipe "2 in" --round "2 in" "${K[@]}"
p run "$J" level-0002 duct type-0004 --points "2,8 22,8" --height "8 ft" "${A[@]}"
p run "$J" level-0002 pipe type-0005 --points "18,2 18,14" --height "8 ft" "${K[@]}"
line "$J" duct-0006 "Duct, hung" true_length 12; line "$J" pipe-0007 "Pipe, hung" true_length 5
for v in type "line on the plan"; do p measure "$J" duct-0006 "$v" same --source JM; done
has r4 "$("$P" vif "$J")" '[pipe-0007] overlap '
# Marked since contract 482E (it read $300.00): the duct its line is on is still to verify.
is r4 "$("$P" vif "$J" | grep '\] overlap ' | sed 's/.*): //')" '~$300.00, 2 lines' "to verify, on the clash:"
p measure "$J" duct-0006 "height above its level" "8 ft" --source JM
SAID="$("$P" vif "$J")"
has r4 "$SAID" 'VIF list (verify in field): nothing.'
has r4 "$SAID" 'Hard clashes, all of it Known: 1. $300.00 cost impact on 2 line items.'
has r4 "$SAID" '[duct-0006] and '
"$P" export pm "$J" "$T/c.csv" >/dev/null; "$P" export pm "$J" "$T/c.xlsx" >/dev/null
has r4 "$(cat "$T/c.csv")" 'Findings, clashes with all of it Known: 1. $300.00 sits on it (2 lines of the estimate, each counted once).'
is r4 "$(python3 -c 'import csv,sys
print(next(("|".join(r[:2]) for r in csv.reader(open(sys.argv[1])) if len(r) > 3 and "clash confirmed" in r[3]), "no such row"))' "$T/c.csv")" '300.00|duct 1 and pipe 1' "the PM's row:"
has r4 "$(cells "$T/c.xlsx")" 'clash confirmed'
"$P" export vif "$J" "$T/v.csv" >/dev/null; "$P" export vif "$J" "$T/v.xlsx" >/dev/null
# Call 566: the row says where, as the clash list does. No wall, floor or room is drawn in this job, so it is from the job's zero: the duct
# along 8 ft north and the pipe along 18 ft east cross at (18, 8), both hung at 8 ft.
is r4 "$(python3 -c 'import csv,sys
print(next(("|".join(r[:4]) for r in csv.reader(open(sys.argv[1])) if r and r[0] == "Finding"), "no such row"))' "$T/v.csv")" "Finding|\$300.00|ground, 18' 0\" E, 8' 0\" N of the job's zero, 8' 0\" up|duct 1 and pipe 1" "the written list's row:"
has r4 "$(cells "$T/v.xlsx")" "Finding|\$300.00|ground, 18' 0\" E, 8' 0\" N of the job's zero, 8' 0\" up|duct 1 and pipe 1|"
p run "$J" level-0003 duct type-0004 --points "2,8 22,8" --height "4 ft" "${A[@]}"
line "$J" duct-0008 "Duct, hung" true_length 12
SAID="$("$P" vif "$J")"
has r4 "$SAID" 'VIF list (verify in field): 1 item, ~$240.00 cost impact on 1 line item, each counted once.'
has r4 "$SAID" '$300.00 cost impact on 2 line items.'

echo "== r5. A Known value shows who measured it, how and when"
J="$T/m.json"; house_a "$J"
"$P" measure "$J" level-0002 "level height" "8'10\"" --source "JM with the laser" --on 2026-12-20 >/dev/null 2>&1 || check r5 no "measure does not take --on"
SHOWN="$("$P" show "$J" level-0002)"
has r5 "$SHOWN" "8' 10\"  (JM with the laser, measured 2026-12-20)"
TODAY="$(date -u +%F)"
p measure "$J" level-0002 elevation same --source "JM on site"
SHOWN="$("$P" show "$J" level-0002)"
has r5 "$SHOWN" "0 ft  (traced; found as drawn (JM on site), measured $TODAY)"
has r5 "$("$P" show "$J")" "level-0002 ground level height: 8' 10\" (JM with the laser, measured 2026-12-20)"
has r5 "$("$P" measure "$J" level-0002 elevation same --source JM --on "last week" 2>&1)" "is not a day"
"$P" check "$J" >/dev/null 2>&1 && check r5 yes "the job reads back as it was saved" || check r5 no "the job does not read back as it was saved"
python3 - "$J" "$T/old.json" <<'PY'
import json, sys
j = json.load(open(sys.argv[1]))
def strip(x):
    if isinstance(x, dict):
        return {k: strip(v) for k, v in x.items() if k != "pl::measured_on"}
    return [strip(v) for v in x] if isinstance(x, list) else x
json.dump(strip(j), open(sys.argv[2], "w"))
PY
SHOWN="$("$P" show "$T/old.json" level-0002)"
has r5 "$SHOWN" "8' 10\"  (JM with the laser)"
has r5 "$SHOWN" "0 ft  (traced; found as drawn (JM on site), no day kept)"
p measure "$J" level-0002 "level height" "8 ft 11 in" --source "RT with a tape" --on 2026-12-22
SHOWN="$("$P" show "$J" level-0002)"
has r5 "$SHOWN" "(RT with a tape, measured 2026-12-22)"
hasnt r5 "$SHOWN" "2026-12-20"

echo
[ "$FAILS" = 0 ] && echo "PASS: every point of demos/riding.md" || { echo "FAIL: $FAILS checks"; exit 1; }
