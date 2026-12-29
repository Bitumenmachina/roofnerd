#!/usr/bin/env bash
# One rate a crew, and how fast the starter's crews go (contract 464L). The figures are worked by hand in demos/crew.md,
# written before it was built. Every job, name and dollar is made up.
# Run from the root:  demos/crew.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
A=(--status Assumed --source made-up)
# What the labor lines of the estimate come to, division by division, added from the job's own CSV: "6=... 7=... all=... none=<lines with no dollars>".
labor() {
  "$P" export estimate "$1" "$T/est.csv" >/dev/null 2>&1; python3 -I - "$T/est.csv" <<'PY'
import csv, sys
from decimal import Decimal as D
rows = list(csv.reader(open(sys.argv[1])))
at = next(i for i, r in enumerate(rows) if r[:3] == ["Element", "Line", "Cost type"])
by, none = {}, 0
for r in rows[at + 1:]:
    if not any(r): break
    if r[2] != "Labor": continue
    if r[6]: by[r[9].split()[0]] = by.get(r[9].split()[0], D(0)) + D(r[6].replace("$", "").replace(",", ""))
    else: none += 1
print(" ".join(f"{k}={by[k]:.2f}" for k in sorted(by, key=int)), f"all={sum(by.values(), D(0)):.2f} none={none}")
PY
}

echo "== c0. The starter's labor rows =="
"$P" new "$T/lib.json" "The starter (not a real job)" >/dev/null
"$P" import assemblies "$T/lib.json" starter >/dev/null
"$P" export assemblies "$T/lib.json" "$T/lib.csv" >/dev/null
GOT="$(python3 -I - "$T/lib.csv" <<'PY'
import csv, sys
rows = list(csv.DictReader(open(sys.argv[1])))
labor = [r for r in rows if r["Cost type"].startswith("Labor")]
rated = [r for r in labor if not r["Ordered at"].startswith("unknown")]
bad = [r["Line"] for r in rated if r["Ordered at: how sure"] != "Assumed" or not r["Ordered at: where from"].startswith("starter, to be confirmed: ") or ", p. " not in r["Ordered at: where from"]]
wage = [r["Line"] for r in labor if r["Unit cost"] != "$?/hr"]
print(len(labor), len(rated), len(bad), len(wage), "; ".join(sorted({r["Line"] for r in labor if r["Ordered at"].startswith("unknown")})))
PY
)"
check c0 "$([ "$GOT" = "61 56 0 0 Lay the insulation and membrane; Set in place; Set the beam; Set the cabinets and tops; Shore the floor above" ] && echo yes || echo no)" "labor rows, with a rate, not sourced, with a wage, and those left Unknown: $GOT (by hand 61 56 0 0 and the five)"

echo "== c1. Wall 4 =="
J="$T/wall.json"
"$P" new "$J" "Wall 4 (not a real job)" >/dev/null
L="$(first "$("$P" level "$J" ground --elevation "0 ft" --height "8 ft" "${A[@]}")")"
W="$(first "$("$P" type "$J" wall "Partition" --thickness "4 1/2 in" "${A[@]}")")"
W4="$(first "$("$P" wall "$J" "$L" "$W" --points "0,0 23.458333333333332,0" --height "8 ft" "${A[@]}")")"
"$P" import assemblies "$J" starter >/dev/null
"$P" apply "$J" "$W4" "Interior partition, 2x4" --source made-up >/dev/null
row() { grep -F "  Frame the partition " <<<"$1" | sed -n 1p; }
BEFORE="$(row "$("$P" estimate "$J")")"
SET="$("$P" crew "$J" "Wood and Plastics" '$55/hr' "${A[@]}" 2>&1)"
AFTER="$(row "$("$P" estimate "$J")")"
check c1 "$([ "$(has "$BEFORE" "~6.2556 hr")" = yes ] && [ "$(has "$BEFORE" "no price")" = yes ] && [ "$(has "$AFTER" "~\$344.06")" = yes ] && [ "$(has "$AFTER" "~\$55.00/hr")" = yes ] && echo yes || echo no)" "before: $BEFORE; ${SET%%$'\n'*}; after: $AFTER (by hand 187.67 / 30 = 6.2556 hr x \$55 = \$344.06)"

echo "== c2. A small house, three entries =="
H="$T/house.json"
"$P" new "$H" "A small house (not a real job)" >/dev/null
"$P" import assemblies "$H" starter >/dev/null
L="$(first "$("$P" level "$H" ground --elevation "0 ft" --height "8 ft" "${A[@]}")")"
O="$(first "$("$P" type "$H" wall "Outside" --thickness "6 in" "${A[@]}")")"
I="$(first "$("$P" type "$H" wall "Partition" --thickness "4 1/2 in" "${A[@]}")")"
S="$(first "$("$P" wall "$H" "$L" "$O" --points "0,0 30,0 30,20 0,20" --closed --height "8 ft" "${A[@]}")")"
X="$(first "$("$P" wall "$H" "$L" "$I" --points "15,0 15,20" --height "8 ft" "${A[@]}")")"
NT="$(first "$("$P" type "$H" window "Window, 3 ft" --width "3 ft" --height "5 ft" "${A[@]}")")"
DT="$(first "$("$P" type "$H" door "Door, 3 ft" --width "3 ft" --height "7 ft" "${A[@]}")")"
N="$(first "$("$P" window "$H" "$S" "$NT" --offset "5 ft" --sill "2 ft" "${A[@]}")")"
D="$(first "$("$P" door "$H" "$X" "$DT" --offset "5 ft" --sill "0 ft" "${A[@]}")")"
FT="$(first "$("$P" type "$H" floor "Floor, 12 in" --thickness "12 in" "${A[@]}")")"
F="$(first "$("$P" floor "$H" "$L" "$FT" --points "0,0 30,0 30,20 0,20" "${A[@]}")")"
R="$(first "$("$P" roof "$H" "Main roof" --points "0,0 30,0 30,20 0,20" --pitch 6:12 --eave-height "8 ft" "${A[@]}")")"
"$P" set "$H" "$R" edge:2 gable "${A[@]}" >/dev/null
"$P" set "$H" "$R" edge:4 gable "${A[@]}" >/dev/null
"$P" set "$H" Outside priced_as "Exterior wall, 2x6, stucco" >/dev/null
"$P" set "$H" Partition priced_as "Interior partition, 2x4" >/dev/null
"$P" set "$H" "Floor, 12 in" priced_as "Framed floor" >/dev/null
"$P" set "$H" "Window, 3 ft" priced_as "Window" >/dev/null
"$P" set "$H" "Door, 3 ft" priced_as "Interior door" >/dev/null
"$P" apply "$H" "roof planes" "Asphalt shingle roof" >/dev/null
"$P" trade "$H" "$N" "Wood and Plastics" --line "Set the window" 2>&1 | sed -n 1p
"$P" trade "$H" "$D" 6 --line "Hang the door" 2>&1 | sed -n 1p
GOT0="$(labor "$H")"
cp "$H" "$T/bare.json"
"$P" crew "$H" 6 '$55/hr' "${A[@]}" 2>&1 | sed -n 1p
"$P" crew "$H" 7 '$48/hr' "${A[@]}" 2>&1 | sed -n 1p
"$P" crew "$H" Finishes '$52/hr' "${A[@]}" 2>&1 | sed -n 1p
GOT="$(labor "$H")"
CREWS="$("$P" crew "$H" 2>&1 | sed -n 1,20p)"
echo "$CREWS"
# Since call 464 the finishes are measured on the faces, so Finishes is 3,359.65 (3,457.21 before). Since call 521 an outside wall's frame,
# sheathing and batts are by the SF to its outside face (call 525): division 6 is 5,594.66 (5,536.00 before), division 7 1,655.78 (1,646.54)
# and all 10,967.59 (10,899.69).
# (The recap reads by division, so the window's and the door's \$357.50 are in division 8, their work's; the crew's own total is 5,952.16.)
check c2 "$([ "$GOT0" = " all=0.00 none=26" ] && [ "$GOT" = "6=5594.66 7=1655.78 8=357.50 9=3359.65 all=10967.59 none=0" ] && [ "$(has "$(grep -F "6 Wood and Plastics" <<<"$CREWS")" "\$5,952.16")" = yes ] && [ "$(has "$(grep -F "7 Thermal" <<<"$CREWS")" "\$1,655.78")" = yes ] && [ "$(has "$(grep -F "9 Finishes" <<<"$CREWS")" "\$3,359.65")" = yes ] && echo yes || echo no)" "before: $GOT0; after three rates: $GOT (by hand 5,952.16 by the carpenters, 357.50 of it in division 8; 1,655.78; 3,359.65; 10,967.59 in all, none left)"

echo "== c3. A rate on the line stands over it =="
"$P" set "$H" "$F" unit_cost '$70/hr' --line "Frame the floor and lay the subfloor" "${A[@]}" >/dev/null
E3="$("$P" estimate "$H" | grep -F -A1 "  Frame the floor and lay the subfloor ")"
"$P" set "$H" "$F" unit_cost unknown --line "Frame the floor and lay the subfloor" --status Unknown --source made-up >/dev/null
E4="$("$P" estimate "$H" | grep -F "  Frame the floor and lay the subfloor ")"
check c3 "$([ "$(has "$E3" "~\$2,000.00")" = yes ] && [ "$(has "$E3" "its own rate stands over the 6 Wood and Plastics crew's \$55.00/hr")" = yes ] && [ "$(has "$E4" "~\$1,571.43")" = yes ] && echo yes || echo no)" "$E3; put back: $E4 (by hand 28.5714 x \$70 = \$2,000.00, said; then \$1,571.43)"

echo "== c4. A price list's row by the hour =="
printf 'Material,Unit,Price\nFinishes,hr,54.00\n"Stud, 2x4",EA,4.00\nHelper,hr,30.00\n' > "$T/list.csv"
cp "$H" "$T/listed.json"
SAID="$("$P" import prices "$T/listed.json" "$T/list.csv" "${A[@]}" 2>&1)"
GOT="$(labor "$T/listed.json")"
check c4 "$([ "$(has "$GOT" "9=3488.83")" = yes ] && [ "$(has "$SAID" "9 Finishes")" = yes ] && [ "$(has "$SAID" "Helper")" = yes ] && [ "$(has "$SAID" "names no trade")" = yes ] && echo yes || echo no)" "$GOT (by hand 9 Finishes 3,488.83); it said: $SAID"

echo "== c5. The table out and back =="
"$P" export crew-rates "$H" "$T/crews.csv" >/dev/null 2>&1
"$P" import crew-rates "$T/bare.json" "$T/crews.csv" >/dev/null 2>&1
"$P" export crew-rates "$T/bare.json" "$T/crews2.csv" >/dev/null 2>&1
ROWS="$( { wc -l < "$T/crews.csv"; } 2>/dev/null )"
GOT="$(labor "$T/bare.json")"
"$P" export database "$H" "$T/db.xlsx" >/dev/null 2>&1
"$P" new "$T/other.json" "Another (not a real job)" >/dev/null
DB="$("$P" import database "$T/other.json" "$T/db.xlsx" 2>&1)"
"$P" export crew-rates "$T/other.json" "$T/crews3.csv" >/dev/null 2>&1
check c5 "$([ "$ROWS" = 17 ] && [ "$GOT" = "6=5594.66 7=1655.78 8=357.50 9=3359.65 all=10967.59 none=0" ] && cmp -s "$T/crews.csv" "$T/crews2.csv" && cmp -s "$T/crews.csv" "$T/crews3.csv" && [ "$(has "$DB" "Crew rates")" = yes ] && echo yes || echo no)" "$ROWS lines (by hand a heading and 16); on a copy with no rates: $GOT; written again the same: $(cmp -s "$T/crews.csv" "$T/crews2.csv" && echo yes || echo no); through the workbook: $(cmp -s "$T/crews.csv" "$T/crews3.csv" && echo yes || echo no)"

echo "== c6. An older job =="
"$P" sixteen "$T/old.json" >/dev/null
SUM="$(sha256sum "$T/old.json" | cut -c1-16) $("$P" estimate "$T/old.json" | sha256sum | cut -c1-16)"
# The estimate was a725434ae45676b0 before contract 482E joined it: 482E adds its marks and the line saying what rests on them.
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 f4e624b8646cd803 before.
check c6 "$([ "$(grep -c crew "$T/old.json")" = 0 ] && [ "$SUM" = "ea720735ebadb007 e40f1f5c4e8e8aff" ] && echo yes || echo no)" "$SUM, nothing of a crew in it (by hand ea720735ebadb007 e40f1f5c4e8e8aff; its estimate bd41f4b088fdafc9 before contract 543K said the level of 44 things whose name both floors have; its file 4ef18e97639121c1 before call 505 moved the roof's eave; its estimate 9cad1d90dcab7a82 before contract 465W3 moved its words and no figure; 945f47204b9a39b0 f4e624b8646cd803 before call 464; 880d9fd3c364b5f7 before call 409)"

echo
[ "$FAILS" = 0 ] && echo "All of demos/crew.md holds." || { echo "$FAILS failed"; exit 1; }
