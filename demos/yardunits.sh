#!/usr/bin/env bash
# The yard's own units and files (call 461 point 5, contract 461S; the rows and the figures by hand are in
# demos/yardunits.md, written before it was built). The sample whole house at the command line; all of it is made up.
# Run from the root:  demos/yardunits.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
all() { for want in "${@:2}"; do [ "$(has "$1" "$want")" = yes ] || { echo no; return; }; done; echo yes; }
told() { grep -E '^  (set|held|not used|the same)' <<<"$OUT" | tr -s ' ' | tr '\n' ';'; }
K=(--status Known --source "a yard's list (made up)")
"$P" sixteen "$T/fresh.json" --assembled >/dev/null 2>&1 || { echo "FAIL: sixteen --assembled"; exit 1; }
bring() { cp "$T/fresh.json" "$T/$1.json"; OUT="$("$P" import prices "$T/$1.json" "$2" "${K[@]}" 2>&1)"; RC=$?; }
# The row of a material in the price list written out: name|unit|price|supplier|how sure|where from.
row() { "$P" export prices "$1" "$T/out.csv" >/dev/null 2>&1; python3 -I -c 'import csv,sys
for r in csv.reader(open(sys.argv[1])):
    if r[0] == sys.argv[2] and not r[3]: print("|".join(r[:6]))' "$T/out.csv" "$2"; }

echo "== y1"
cat > "$T/eight.csv" <<'C'
Item,UOM,Price
Wall sheathing,SHT,22.00
Roof sheathing,sht,24.00
Subfloor,sheets,37.00
Welded wire reinforcing,SQFT,0.30
Batt insulation,Sq. Ft.,1.00
Paint,gallon,48.00
Weather barrier,SF,0.20
"Plate, 2x6",LF,0.90
C
bring eight "$T/eight.csv"
check y1a "$([ $RC = 0 ] && [ "$(all "$OUT" "  set: 6" "  not used: 2" "Wall sheathing: \$21.40/sheet becomes \$22.00/sheet" "Roof sheathing: \$23.60/sheet becomes \$24.00/sheet" "Subfloor: \$36.50/sheet becomes \$37.00/sheet" "Welded wire reinforcing: \$0.28/SF becomes \$0.30/SF" "Batt insulation: \$0.95/SF becomes \$1.00/SF" "Paint: \$46.00/gal becomes \$48.00/gal")" = yes ] && echo yes || echo no)" "exit $RC; $(told) (by hand set 6, not used 2)"
check y1b "$([ "$(all "$OUT" "Weather barrier: priced by the SF; the job buys Weather barrier by the roll" "Plate, 2x6: priced by the LF; the job buys Plate, 2x6 by the piece")" = yes ] && echo yes || echo no)" "the SF against the roll and the LF against the piece are refused by name"
MOVED="$(grep -E '^  the job cost was' <<<"$OUT" | python3 -I -c 'import re,sys; m=re.findall(r"\$([0-9,]+\.\d\d)", sys.stdin.read()); print("%.2f" % (float(m[1].replace(",",""))-float(m[0].replace(",",""))) if len(m)>1 else "none")')"
# 286.49 before call 464: the sheathing is 81.9376 sheets (80.75) and the paint 32.2692 gal (33.0479), on the faces.
# 285.64 before contract 452B2: with 5 % waste the sheathing is 86.0346 sheets and the subfloor 36.75.
# 288.98 before call 511: the batts are 2,291.49 SF, on the outside face (2,253.49).
check y1c "$(python3 -I -c 'import sys; print("yes" if sys.argv[1]!="none" and abs(float(sys.argv[1])-292.14)<=0.10 else "no")' "$MOVED")" "the job cost moved by $MOVED (by hand 292.14, within ten cents)"

echo "== y2"
python3 -I - "$T/nine.xlsx" <<'Y'
import openpyxl, sys
b = openpyxl.Workbook(); s = b.active; s.title = "Quote"
for r in [["Item", "UOM", "Price", "Size"], ["Lap siding", "SQ", 450], ["Soffit", "SF", "$380/SQ"], ["Hardwood flooring", "SY", 72], ["Stud, 2x4", "C", 430, "8 ft"], ["Stud, 2x4", "C", 430, "9 ft"],
          ["Anchor bolt, 1/2 in, with nut and washer", "M", 2500], ["Subfloor", "sheet", "$37.00 / sheet"], ["Gypsum board", "sheet", "13.90 per sheet"], ["Door hardware", "EA", "150 ea"], ["Underlayment", "SQ", 30]]: s.append(r)
b.save(sys.argv[1])
Y
bring nine "$T/nine.xlsx"
check y2a "$([ $RC = 0 ] && [ "$(all "$OUT" "  set: 9" "  not used: 1" "\$450.00/SQ taken as \$4.50/SF" "\$380.00/SQ taken as \$3.80/SF" "\$72.00/SY taken as \$8.00/SF" "\$430.00/C taken as \$4.30/EA" "\$2,500.00/M taken as \$2.50/EA" "Subfloor: \$36.50/sheet becomes \$37.00/sheet" "Gypsum board: \$14.20/sheet becomes \$13.90/sheet" "Door hardware: \$145.00/EA becomes \$150.00/EA" "Underlayment: priced by the SQ; the job buys Underlayment by the roll")" = yes ] && [ "$(grep -c ' taken as ' <<<"$OUT")" = 5 ] && echo yes || echo no)" "exit $RC; $(told) $(grep -c ' taken as ' <<<"$OUT") converted (by hand set 9, not used 1, 5 converted)"
LAP="$(row "$T/nine.json" "Lap siding")"
check y2b "$([ "$LAP" = "Lap siding|SF|4.5||Known|a yard's list (made up) (\$450.00/SQ)" ] && echo yes || echo no)" "$LAP"
OUT="$("$P" import prices "$T/nine.json" "$T/nine.xlsx" "${K[@]}" 2>&1)"
check y2c "$([ "$(has "$OUT" "  set: 0")" = yes ] && [ "$(has "$OUT" " taken as ")" = no ] && echo yes || echo no)" "the same workbook again: $(told)"

echo "== y3"
"$P" export supplier "$T/fresh.json" "$T/quote.csv" >/dev/null 2>&1
python3 -I - "$T/quote.csv" "$T/back.csv" <<'Y'
import csv, sys
want = {"Gypsum board": "13.90 per sheet", "Roof sheathing": "$24.00 / sheet", "Subfloor": "37.00/sht", "Stud, 2x6": "7.00 ea", "Paint": "$48/gallon", "Lap siding": "$450/SQ", "Header": "call for price"}
rows = list(csv.reader(open(sys.argv[1])))
at = next(len(r) for r in rows if r and r[0] == "What to quote") - 1
for r in rows:
    if r and r[0] in want:
        r.extend([""] * (at + 1 - len(r))); r[at] = want[r[0]]
csv.writer(open(sys.argv[2], "w", newline=""), lineterminator="\n").writerows(rows)
Y
bring back "$T/back.csv"
check y3 "$([ $RC = 0 ] && [ "$(all "$OUT" "  set: 8" "  not used: 1" "becomes \$13.90/sheet" "becomes \$24.00/sheet" "becomes \$37.00/sheet" "becomes \$7.00/EA" "becomes \$48.00/gal" "\$450.00/SQ taken as \$4.50/SF" "Header: its price, \"call for price\", is not a figure")" = yes ] && echo yes || echo no)" "exit $RC; $(told) (by hand set 8: the studs are three rows, not used 1)"

echo "== y4"
printf 'Item,UOM,Price\nLap siding,SQ,450\nLap siding,SF,4.60\n' > "$T/two.csv"
bring two "$T/two.csv"
check y4a "$([ "$(all "$OUT" "  set: 0" "  not used: 2" "Lap siding: rows 2 and 3 of this list give it two prices, \$4.50/SF and \$4.60/SF; neither was used")" = yes ] && echo yes || echo no)" "$(told) (by hand none set, both rows named)"
printf 'Item,UOM,Price\nLap siding,SQ,450\nLap siding,SF,4.50\n' > "$T/one.csv"
bring one "$T/one.csv"
check y4b "$([ "$(has "$OUT" "  not used: 0")" = yes ] && [ "$(row "$T/one.json" "Lap siding" | cut -d'|' -f3)" = 4.5 ] && echo yes || echo no)" "$(told) one price said two ways: $(row "$T/one.json" "Lap siding")"

echo "== y5"
printf 'Item,UOM,Price\nStud 2x6 \226 kiln dried,EA,7.00\n' > "$T/old.csv"
bring old "$T/old.csv"
check y5 "$([ "$(has "$OUT" "\"Stud 2x6 – kiln dried\"")" = yes ] && [ "$(has "$OUT" 'u{')" = no ] && echo yes || echo no)" "$(grep -F 'kiln dried' <<<"$OUT" | sed -n 1p)"

echo "== y6"
python3 -I - "$T" <<'Y'
import sys, zipfile
t = sys.argv[1]
old = bytes.fromhex("d0cf11e0a1b11ae1") + bytes(1016) + "Workbook".encode("utf-16-le") + bytes(496)
for n in ("old.xls", "old-as.xlsx"): open(f"{t}/{n}", "wb").write(old)
for n in ("calc.ods", "calc-as.xlsx"):
    with zipfile.ZipFile(f"{t}/{n}", "w") as z:
        z.writestr("mimetype", "application/vnd.oasis.opendocument.spreadsheet"); z.writestr("content.xml", "<x/>")
Y
OK=yes; SAID=""
for f in old.xls old-as.xlsx calc.ods calc-as.xlsx; do
  bring none "$T/$f"; KIND="$("$P" kind "$T/$f" 2>&1)"
  { [ $RC != 0 ] && [ "$(has "$OUT" "save it as XLSX or CSV")" = yes ] && [ "$(has "$KIND" "save it as XLSX or CSV")" = yes ] && cmp -s "$T/none.json" "$T/fresh.json"; } || OK=no
  SAID="$SAID ${KIND#"$T/"};"
done
check y6 "$OK" "$SAID"

echo "== y7"
printf 'Item,Unit,Price/Sq. Ft.\nLap siding,SF,4.50\n' > "$T/head.csv"
bring head "$T/head.csv"; A="$OUT"
printf 'Item,Unit,Price/M\nLap siding,SF,4.50\n' > "$T/headm.csv"
bring headm "$T/headm.csv"
check y7 "$([ "$(has "$A" "Lap siding: \$4.35/SF becomes \$4.50/SF")" = yes ] && [ "$(has "$A" " taken as ")" = no ] && [ $RC != 0 ] && [ "$(has "$OUT" "priced by more than one")" = yes ] && echo yes || echo no)" "$(grep -F 'Lap siding' <<<"$A" | sed -n 1p); \"Price/M\": exit $RC"

[ "$FAILS" = 0 ] && echo "PASS: a yard's own unit words are read, a price by the SQ, the SY, the M or the C is converted and said, and a pair that needs a size is refused" || { echo "FAIL: $FAILS points"; exit 1; }
