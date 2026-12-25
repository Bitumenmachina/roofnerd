#!/usr/bin/env bash
# A workbook comes to what was written in it once a spreadsheet works it again (call 462 part F,
# contract 462W): the wall and the figures are in demos/recalc.md, written before they were built.
# Drawn from an empty job at the command line; every name and price is made up.
# Run from the root:  demos/recalc.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
# It needs Python 3 with openpyxl, and LibreOffice (soffice).
set -uo pipefail
cd "$(dirname "$0")/.."
python3 -c "import openpyxl" 2>/dev/null || { echo "demos/recalc.sh needs Python 3 with openpyxl, which is not installed"; exit 2; }
command -v soffice >/dev/null || { echo "demos/recalc.sh needs LibreOffice (soffice), which is not installed"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source made-up)
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4 $2" || check "$1" no "$4 $2, by hand $3"; }

# LibreOffice told to work every formula again as it opens a workbook.
mkdir -p "$T/office/user"
cat > "$T/office/user/registrymodifications.xcu" <<'XCU'
<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry" xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
<item oor:path="/org.openoffice.Office.Calc/Formula/Load"><prop oor:name="OOXMLRecalcMode" oor:op="fuse"><value>0</value></prop></item>
</oor:items>
XCU
recalc() { # $1 a workbook; its worked-again copy is $T/again/<name>
  mkdir -p "$T/again"; rm -f "$T/again/$(basename "$1")"
  soffice "-env:UserInstallation=file://$T/office" --headless --convert-to xlsx --outdir "$T/again" "$1" >/dev/null 2>&1
  [ -f "$T/again/$(basename "$1")" ] || { echo "FAIL: LibreOffice wrote no workbook from $1"; exit 1; }
}
# The figure or word in the column headed $3 of the row of sheet $2 whose first cell is $4.
under() { python3 -I -c '
import sys, openpyxl
book, sheet, head, first = sys.argv[1:]
rows = list(openpyxl.load_workbook(book, data_only=True)[sheet].iter_rows(values_only=True))
at = next(r.index(head) for r in rows if head in r)
v = next(r[at] for r in rows if r and r[0] == first)
print("%.2f" % v if isinstance(v, (int, float)) else v)
' "$T/again/$1" "$2" "$3" "$4" 2>&1 | tail -1; }
# The workbook as written, then as LibreOffice works it again, each passed by the second hand.
both() { # $1 the point, $2 the job
  "$P" export estimate "$2" "$T/$1.xlsx" >/dev/null || { check "$1" no "it was not written"; return; }
  local got
  if got="$(python3 tools/workbook.py "$T/$1.xlsx" 2>&1)"; then check "$1" yes "as written: $(grep 'formulas worked out' <<<"$got")"; else check "$1" no "as written: $(tail -1 <<<"$got")"; fi
  recalc "$T/$1.xlsx"
  if got="$(python3 tools/workbook.py "$T/again/$1.xlsx" 2>&1)"; then check "$1" yes "worked again: $(grep 'formulas worked out' <<<"$got")"; else check "$1" no "worked again: $(tail -1 <<<"$got")"; fi
}
total() { under "$1.xlsx" Suppliers "$2" "Total of what each has quoted"; }

# The wall: its job in $1, the wall's path in W.
wall() {
  "$P" new "$1" "Made-up wall" >/dev/null
  local level type
  level="$("$P" level "$1" Main --elevation "0 ft" --height "9 ft" "${K[@]}" | grep -oE '[a-z]+-[0-9]{4}' | head -1)"
  type="$("$P" type "$1" wall "Out 6" --thickness "6 in" "${K[@]}" | grep -oE '[a-z]+-[0-9]{4}' | head -1)"
  W="$("$P" wall "$1" "$level" "$type" --points "0,0 20,0" --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]{4}' | head -1)"
}
made() { # $1 the job, $2 the line, $3 the quantity, $4 the material
  "$P" line "$1" "$W" "$2" "$3" --cost-type material >/dev/null && "$P" set "$1" "$W" made_of "$4" --line "$2" >/dev/null
}
price() { "$P" set "$1" "$2" price "$3" "${K[@]}" >/dev/null; }
quote() { "$P" set "$1" "$2" price "$3" --supplier "$4" "${K[@]}" >/dev/null; }

echo "== r1: a yard that has quoted none of the lines listed =="
J="$T/r1.json"; wall "$J"
"$P" material "$J" Board SF >/dev/null; "$P" material "$J" Lath SF >/dev/null
price "$J" Board '$0.50/SF'; quote "$J" Board '$0.55/SF' "North Yard"; quote "$J" Board '$0.45/SF' "East Yard"
price "$J" Lath '$0.20/SF'; quote "$J" Lath '$0.25/SF' "West Yard"
made "$J" Wallboard net_area Board
both r1 "$J"
is r1 "$(total r1 Generic)" 90.00 "Generic"
is r1 "$(total r1 'East Yard')" 81.00 "East Yard"
is r1 "$(total r1 'North Yard')" 99.00 "North Yard"
is r1 "$(total r1 'West Yard')" "no quote" "West Yard"
python3 -I -c '
import sys, openpyxl
b = openpyxl.load_workbook(sys.argv[1]); s = b["Suppliers"]
head = next(r for r in s.iter_rows() if any(c.value == "West Yard" for c in r))
col = next(c.column for c in head if c.value == "West Yard")
s.cell(head[0].row + 1, col).value = 70
b.save(sys.argv[2])
' "$T/r1.xlsx" "$T/typed.xlsx"
recalc "$T/typed.xlsx"
is r1 "$(total typed 'West Yard')" 70.00 "West Yard, a price typed into its cell:"

echo "== r2: a yard that has quoted some of the lines =="
J="$T/r2.json"; cp "$T/r1.json" "$J"
"$P" material "$J" Casing LF >/dev/null
price "$J" Casing '$2.00/LF'; quote "$J" Casing '$1.50/LF' "West Yard"
"$P" line "$J" "$W" Trim "40 LF" --cost-type material "${K[@]}" >/dev/null; "$P" set "$J" "$W" made_of Casing --line Trim >/dev/null
both r2 "$J"
is r2 "$(total r2 Generic)" 170.00 "Generic"
is r2 "$(total r2 'East Yard')" 81.00 "East Yard"
is r2 "$(total r2 'North Yard')" 99.00 "North Yard"
is r2 "$(total r2 'West Yard')" 60.00 "West Yard"

echo "== r3: no line has a generic price =="
J="$T/r3.json"; wall "$J"
"$P" material "$J" Board SF >/dev/null; quote "$J" Board '$0.55/SF' "North Yard"
"$P" set "$J" Board price unknown --status Unknown --source made-up >/dev/null
made "$J" Wallboard net_area Board
both r3 "$J"
is r3 "$(total r3 Generic)" "no figure" "Generic"
is r3 "$(total r3 'North Yard')" 99.00 "North Yard"

# r4 and r5: a labor line priced and switched off.
hang() { # 180 SF at 40 SF an hour is 4.5 hr
  "$P" line "$1" "$W" Hang net_area >/dev/null
  "$P" set "$1" "$W" order "40 SF/hr" --line Hang "${K[@]}" >/dev/null
  "$P" cost-type "$1" "$W" labor --line Hang >/dev/null
  "$P" set "$1" "$W" unit_cost '$60/hr' --line Hang "${K[@]}" >/dev/null
  # Priced before it is switched off: 4.5 x 60.
  is "$2" "$("$P" estimate "$1" | grep -m1 ' Hang ' | grep -oF '$270.00')" '$270.00' "Hang, before it is switched off:"
  "$P" labor "$1" "$W" off --line Hang >/dev/null
}
recap() { under "$1.xlsx" Recap Amount "$2"; }

echo "== r4: a labor line switched off under an allowance =="
J="$T/r4.json"; wall "$J"
"$P" set "$J" "$W" allowance 24 "${K[@]}" >/dev/null
hang "$J" r4
both r4 "$J"
is r4 "$(recap r4 Labor)" none "Recap Labor"
is r4 "$(recap r4 Allowances)" 4320.00 "Recap Allowances"
is r4 "$(recap r4 'Job cost')" 4320.00 "Recap Job cost"

echo "== r5: the only labor line switched off, no allowance =="
J="$T/r5.json"; wall "$J"
hang "$J" r5
both r5 "$J"
is r5 "$(recap r5 Labor)" none "Recap Labor"
is r5 "$(recap r5 'Job cost')" none "Recap Job cost"

echo
if [ "$FAILS" = 0 ]; then echo "PASS: every workbook comes to what was written in it, worked again by LibreOffice"; else echo "FAIL: $FAILS points"; exit 1; fi
