#!/usr/bin/env bash
# A prior estimate as an estimator keeps it (DECISIONS.md call 543 point 9; contract 543Q): the sheets and the figures are in
# demos/priorkept.md, written before they were built. Every name and price is made up.
# Run from the root:  demos/priorkept.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
A=(--status Assumed --source "old sheet")
# prior FILE [flags]: into a new job; IN is what was said, CMP what `compare` says of it.
prior() {
  rm -f "$T/j.json"; "$P" new "$T/j.json" "Maple (not a real job)" >/dev/null
  IN="$("$P" import prior "$T/j.json" "$@" "${A[@]}" 2>&1)"; CMP="$("$P" compare "$T/j.json" 2>&1)"
}
adds() { has "$1" "$CMP" "the prior estimate's lines add to $2"; }

cat > "$T/kept.csv" <<'CSV'
Maple Street addition
Prepared 3 March
,
Item,Description,Qty,Unit Cost,Total,Notes
DIVISION 03 - CONCRETE,,,,,
1,Footing concrete,12 CY,$185.00,"$2,220.00",
2,Slab on grade,"1,450 SF",$6.25,"$9,062.50",
,Concrete Total,,,"$11,282.50",
DIVISION 06 - WOOD AND PLASTICS,,,,,
3,Wall framing,320 LF,$28.50,"$9,120.00",
4,Blocking,,,$450.00,
,Subtotal,,,"$9,570.00",
DIVISION 07 - THERMAL AND MOISTURE PROTECTION,,,,,
5,Shingles,28 SQ,$325.00,"$9,100.00",
DIVISION 08 - DOORS AND WINDOWS,,,,,
6,Front door,1 EA,"$1,240.00","$1,240.00",
7,Window package,1 LS,TBD,TBD,waiting on the yard
DIVISION 01 - GENERAL REQUIREMENTS,,,,,
8,Dumpsters,1 LS,"$1,500.00","$1,500.00",
9,Portable toilet,1 LS,$500.00,$500.00,
,Subtotal,,,"$33,192.50",
,Overhead 10%,,,"$3,319.25",
,Profit 8%,,,"$2,920.94",
,TOTAL,,,"$39,432.69",
CSV
python3 - "$T" <<'PY'
import csv, re, sys
from openpyxl import Workbook
t = sys.argv[1]
rows = list(csv.reader(open(t + "/kept.csv")))
def fill(ws, rows):
    for r in rows:
        ws.append([None if c == "" else (float(re.sub(r"[$,]", "", c)) if re.fullmatch(r"\$[\d,.]+", c) else c) for c in r])
        for c in ws[ws.max_row]:
            if isinstance(c.value, float): c.number_format = '"$"#,##0.00_);("$"#,##0.00)'
def book(name, tabs):
    wb = Workbook(); wb.remove(wb.active)
    for title, rows in tabs: fill(wb.create_sheet(title), rows)
    wb.save(t + "/" + name)
cover = [["Maple Street addition"], ["Prepared for the owner"]]
one = [["Description", "Total"], ["Framing", "$1000"]]
two = [["Description", "Total"], ["Better windows", "$700"]]
book("kept.xlsx", [("Estimate", rows)])
book("cover.xlsx", [("Cover", cover), ("Takeoff", rows)])
book("none.xlsx", [("Cover", cover), ("Notes", [["Call the yard"]])])
book("both.xlsx", [("Cover", cover), ("Base bid", one), ("Options", two)])
PY

for f in kept.csv kept.xlsx; do
  echo "== q1. $f"; Q="q1 ${f#*.}"
  prior "$T/$f"
  has "$Q" "$IN" "20 lines read, 9 kept to compare: 11 not used"
  hasnt "$Q" "$IN" "is not a figure;"
  has "$Q" "$IN" "Overhead 10%: a markup of \$3,319.25, kept apart from the lines"
  has "$Q" "$IN" "Profit 8%: a markup of \$2,920.94, kept apart from the lines"
  has "$Q" "$IN" "Concrete Total: it is a total of rows above it, not a line (it says \$11,282.50)"
  has "$Q" "$IN" "Window package: its unit cost and its amount are \"TBD\""
  has "$Q" "$IN" "TOTAL says \$39,432.69, what the 9 lines (1 with no figure) and the 2 markups come to"
  adds "$Q" "\$33,192.50, leaving out 1 line with no amount"
  has "$Q" "$CMP" "prior:     12.00 CY at \$185.00: \$2,220.00; Division 3, Concrete"
  has "$Q" "$CMP" "prior:     1,450.00 SF at \$6.25: \$9,062.50; Division 3, Concrete"
  has "$Q" "$CMP" "IN THE PRIOR ESTIMATE AND NOT IN THIS JOB: 9"
  has "$Q" "$CMP" "MARKUPS OF THE PRIOR ESTIMATE, in no sum of its lines: 2, \$6,240.19"
done

echo "== q2. Overhead and profit"
printf 'Description,Total\nFraming,1000\nSubtotal,1000\nOverhead,100\nProfit,80\nGrand Total,1180\n' > "$T/m.csv"; prior "$T/m.csv"
has q2 "$IN" "5 lines read, 1 kept to compare: 4 not used"; adds q2 "\$1,000.00"
has q2 "$CMP" "IN THE PRIOR ESTIMATE AND NOT IN THIS JOB: 1"
sed -i 's/1180/1190/' "$T/m.csv"; prior "$T/m.csv"; has q2 "$IN" "and the 1 line and 2 markups read add to \$1,180.00: \$10.00 apart"
printf 'Description,Total\nOverhead garage door,1200\nPermit fee,300\nBond beam,900\nProperty tax search,75\n' > "$T/w.csv"; prior "$T/w.csv"
has q2 "$IN" "4 lines read, 4 kept to compare"; adds q2 "\$2,475.00"

echo "== q3. Totals by their sum"
printf 'Description,Total\nDemolition by hand,1200\nTotal demolition,5000\nTotal station rental,300\nConcrete\nFootings,2000\nSlab,3000\nConcrete Total,5000\n' > "$T/t.csv"; prior "$T/t.csv"
has q3 "$IN" "Total demolition: named like a total, kept as a line"; has q3 "$IN" "Total station rental: named like a total, kept as a line"
hasnt q3 "$IN" "Concrete Total: named like"; adds q3 "\$11,500.00"
printf 'Description,Qty,Unit cost,Total\nFootings,,,2000\nSlab,,,3000\nConcrete,,,5000\n' > "$T/c.csv"; prior "$T/c.csv"
has q3 "$IN" "Concrete: its \$5,000.00 is the sum of the 2 rows above it: taken as their total, not counted twice"; adds q3 "\$5,000.00"
sed -i 's/^Concrete.*/Concrete,100,50,5000/' "$T/c.csv"; prior "$T/c.csv"
has q3 "$IN" "Concrete: its \$5,000.00 is also the sum of the 2 rows above it"; adds q3 "\$10,000.00"
printf 'Description,Total\nFootings,2000\nTOTAL,9000\n' > "$T/b.csv"; prior "$T/b.csv"
has q3 "$IN" "TOTAL says \$9,000.00, and the 1 line read add to \$2,000.00: \$7,000.00 apart"; adds q3 "\$2,000.00"

echo "== q4. A credit"
printf 'Description,Unit Cost,Total\nFraming,,"1,000.00"\n"Credit, windows by owner","","($500.00)"\n"Credit, stock lumber",,-$500\n' > "$T/n.csv"; prior "$T/n.csv"
has q4 "$IN" "3 lines read, 3 kept to compare"; adds q4 "\$0.00"
printf 'Description,Total\nFraming,"1,000.00"\nCredit," $ (250.00)"\n' > "$T/n.csv"; prior "$T/n.csv"; adds q4 "\$750.00"

echo "== q5, q6. Nothing read, and what is wrong with a cell"
printf 'Description,Total\nCarpet,"3,20"\nTile,"1,450 SF"\nPaint,12k\nTrim,about 9\n' > "$T/r.csv"; prior "$T/r.csv"
has q5 "$IN" "no row of the estimate could be read as a line"
has q6 "$IN" "row 2: Carpet: \"3,20\" has a comma that does not part thousands; if it is the decimal mark, write a point (3.20)"
has q6 "$IN" "row 3: Tile: \"1,450 SF\" has \"SF\" after its figure; write the figure alone"
has q6 "$IN" "row 4: Paint: \"12k\" has \"k\" after its figure"
has q5 "$IN" "and 1 more"; hasnt q6 "$IN" "9.05"

echo "== q7. Divisions"
printf 'Description,Division,Total\nFootings,03,1\nSlab,3,10\nTrim,Wood and Plastics,100\nDucts,15 Mechanical,1000\nBoard,09 29 00,10000\nPanel,26 05 00,20000\nOdds,Misc,50000\n' > "$T/d.csv"; prior "$T/d.csv"
for want in "\$1.00; Division 3, Concrete" "\$10.00; Division 3, Concrete" "\$100.00; Division 6, Wood and Plastics" "\$1,000.00; Division 15, Mechanical" "\$10,000.00; Division 9, Finishes"; do has q7 "$CMP" "$want"; done
has q7 "$IN" "row 7: Panel: its division, \"26 05 00\", is none of the sixteen; kept as written"
has q7 "$IN" "row 8: Odds: its division, \"Misc\", is none of the sixteen; kept as written"
printf 'Description,Total\n3. Framing\nStuds,10\nDIVISION 26 - POWER\nPanel,20\n' > "$T/h.csv"; prior "$T/h.csv"
hasnt q7 "$CMP" "Division 3"; has q7 "$IN" "DIVISION 26 - POWER: a heading, and none of the sixteen divisions; the lines under it have none"

echo "== q8. A workbook with a cover"
prior "$T/cover.xlsx"; has q8 "$IN" 'sheet "Takeoff"'; adds q8 "\$33,192.50"
has q8 "$("$P" kind "$T/cover.xlsx" 2>&1)" 'a prior estimate (the sheet "Takeoff")'
prior "$T/none.xlsx"; has q8 "$IN" 'none of its sheets ("Cover", "Notes") reads as an estimate'
prior "$T/both.xlsx"; has q8 "$IN" '2 of its sheets read as an estimate ("Base bid", "Options"): name the one with --sheet'
has q8 "$("$P" kind "$T/both.xlsx" 2>&1)" 'a prior estimate (name the sheet: "Base bid", "Options")'
prior "$T/both.xlsx" --sheet "Base bid"; adds q8 "\$1,000.00"

echo
if [ "$FAILS" = 0 ]; then echo "PASS: a prior estimate as an estimator keeps it: quantities with their unit, markups apart, totals by their sum, credits, divisions, a workbook with a cover"; else echo "FAIL: $FAILS"; exit 1; fi
