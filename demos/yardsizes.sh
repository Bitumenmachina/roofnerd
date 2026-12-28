#!/usr/bin/env bash
# A yard's price by size is kept by size, a price per M or MSF is read, and a held price is still the yard's quote (call
# 533, contract 533D; the job, the steps and the figures by hand are in demos/yardsizes.md, written before it was built).
# Run from the root:  demos/yardsizes.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
all() { for want in "${@:2}"; do [ "$(has "$1" "$want")" = yes ] || { echo no; return; }; done; echo yes; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
A=(--status Assumed --source made-up)
Q=(--status Known --source "a quote (made up)")
# The amounts of the studs' line on each wall of an estimate, and their unit costs.
studs() { grep -E '^  Studs, 2x6 at 16 in ' <<<"$1" | awk '{print $NF}' | tr -d '~' | tr '\n' ' '; }
each() { grep -E '^  Studs, 2x6 at 16 in ' <<<"$1" | grep -oE '\$[0-9.,]+/EA' | tr '\n' ' '; }
job_cost() { grep -E '^  Job cost ' <<<"$1" | grep -oE '\$[0-9,]+\.[0-9]{2}' | sed -n 1p; }
entry() { awk -v n="$2  [" 'index($0, n) == 1 {got=1; print; next} got && /^[^ ]/ {exit} got && /^$/ {exit} got {print}' <<<"$1"; }
# Type on the sheet: `typed <in.csv> <out.csv> name|size|column|text ...` (an empty size: every row of the name; "cut" for a column takes the row out).
typed() { python3 -I - "$@" <<'PY'
import csv, sys
src, dst, *what = sys.argv[1:]
rows = list(csv.reader(open(src)))
head = next(r for r in rows if r and r[0] == "What to quote")
out = []
for r in rows:
    keep = True
    for w in what:
        name, size, column, text = w.split("|")
        if len(r) > 4 and r[0] == name and (not size or r[4].split(";")[0] == size):
            if column == "cut":
                keep = False
            else:
                r.extend([""] * (len(head) - len(r)))
                r[head.index(column)] = text
    if keep:
        out.append(r)
csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(out)
PY
}
ONE="$T/one.json"
"$P" new "$ONE" "A made-up shed (not a real job)" >/dev/null
"$P" import assemblies "$ONE" starter >/dev/null
LEVEL="$(first "$("$P" level "$ONE" Main --elevation "0 ft" --height "9 ft" "${A[@]}")")"
OUTSIDE="$(first "$("$P" type "$ONE" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"
SMALL="$(first "$("$P" type "$ONE" window W3040 --width "3 ft" --height "4 ft" "${A[@]}")")"
WIDE="$(first "$("$P" type "$ONE" window W6040 --width "6 ft" --height "4 ft" "${A[@]}")")"
"$P" set "$ONE" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding" >/dev/null
W1="$(first "$("$P" wall "$ONE" "$LEVEL" "$OUTSIDE" --points "0,0 40,0" --height "9 ft" "${A[@]}")")"
for at in "$SMALL|4 ft" "$WIDE|14 ft" "$WIDE|26 ft"; do "$P" window "$ONE" "$W1" "${at%|*}" --offset "${at#*|}" --sill "3 ft" "${A[@]}" >/dev/null; done
"$P" apply "$ONE" windows Window --source made-up >/dev/null
TWO="$T/two.json"; cp "$ONE" "$TWO"
W2="$(first "$("$P" wall "$TWO" "$LEVEL" "$OUTSIDE" --points "0,20 40,20" --height "12 ft" "${A[@]}")")"
echo "drawn: walls $W1 (9 ft) and $W2 (12 ft)"

echo "== z1"
"$P" export supplier "$TWO" "$T/sheet.csv" >/dev/null 2>&1
ASKED="$(python3 -I -c 'import csv,sys
r=[x for x in csv.reader(open(sys.argv[1])) if len(x)>4]
print(" ".join(x[1]+" at "+x[4].split(";")[0] for x in r if x[0]=="Stud, 2x6"), "|", len(r)-1, "rows |", sum(x[2]=="piece" for x in r), "by the piece")' "$T/sheet.csv")"
check z1 "$([ "$ASKED" = "60 at 9'-0\" wall 35 at 12'-0\" wall | 21 rows | 0 by the piece" ] && echo yes || echo no)" "$ASKED (by hand 60 and 35)"

echo "== z2"
typed "$T/sheet.csv" "$T/back.csv" "Stud, 2x6|9'-0\" wall|Unit price|6.00" "Stud, 2x6|12'-0\" wall|Unit price|11.00"
cp "$TWO" "$T/z2.json"; OUT="$("$P" import prices "$T/z2.json" "$T/back.csv" "${Q[@]}" 2>&1)"
EST="$("$P" estimate "$T/z2.json" 2>&1)"
check z2a "$([ "$(studs "$EST")" = '$360.00 $385.00 ' ] && [ "$(each "$EST")" = '$6.00/EA $11.00/EA ' ] && [ "$(job_cost "$EST")" = '$745.00' ] && echo yes || echo no)" "studs $(studs "$EST")at $(each "$EST"), job cost $(job_cost "$EST") (by hand 60 x 6.00 = \$360.00 and 35 x 11.00 = \$385.00, \$745.00)"
check z2b "$([ "$(all "$OUT" "  21 rows read, 2 set: 19 with no price" "Stud, 2x6: 2 prices by size: 9'-0\" wall \$6.00, 12'-0\" wall \$11.00")" = yes ] && echo yes || echo no)" "$(grep -E 'read, |by size' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"

echo "== z3"
LIST="$(entry "$("$P" price "$T/z2.json" list 2>&1)" "Stud, 2x6")"
check z3a "$([ "$(all "$LIST" '$7.8421/EA' "the average of 2 sizes" "9'-0\" wall \$6.00" "12'-0\" wall \$11.00" '$745.00 cost impact')" = yes ] && echo yes || echo no)" "$(grep estimator <<<"$LIST" | tr -s ' ') (by hand 745.00 / 95 = 7.8421)"
check z3b "$([ "$(grep -cE '7\.84|the average of' "$T/z2.json")" = 0 ] && echo yes || echo no)" "no average in the saved job"

echo "== z4"
cp "$T/z2.json" "$T/z4.json"; "$P" remove "$T/z4.json" "$W2" >/dev/null 2>&1
EST="$("$P" estimate "$T/z4.json" 2>&1)"
LIST="$(entry "$("$P" price "$T/z4.json" list 2>&1)" "Stud, 2x6")"
check z4 "$([ "$(studs "$EST")" = '$360.00 ' ] && [ "$(job_cost "$EST")" = '$360.00' ] && [ "$(has "$LIST" 'estimator     $6.00/EA')" = yes ] && [ "$(has "$LIST" average)" = no ] && echo yes || echo no)" "the 12 ft wall out: studs $(studs "$EST"), job cost $(job_cost "$EST"), $(grep estimator <<<"$LIST" | tr -s ' ') (by hand \$360.00 at \$6.00)"

echo "== z5"
"$P" export estimate "$T/z2.json" "$T/est.xlsx" >/dev/null 2>&1 || "$P" export xlsx "$T/z2.json" "$T/est.xlsx" >/dev/null 2>&1
BOOK="$(python3 -I -c 'import sys, openpyxl
s = openpyxl.load_workbook(sys.argv[1], data_only=True).worksheets[0]
print(" ".join("%.2f" % r[6] for r in s.iter_rows(values_only=True) if r[1] and str(r[1]).startswith("Studs, 2x6") and isinstance(r[6], (int, float))))' "$T/est.xlsx" 2>&1)"
check z5 "$([ "$BOOK" = "360.00 385.00" ] && echo yes || echo no)" "the workbook's studs: $BOOK (by hand 360.00 and 385.00)"

echo "== z6"
typed "$T/sheet.csv" "$T/half.csv" "Stud, 2x6|9'-0\" wall|Unit price|6.00"
cp "$TWO" "$T/z6.json"; OUT="$("$P" import prices "$T/z6.json" "$T/half.csv" "${Q[@]}" 2>&1)"
EST="$("$P" estimate "$T/z6.json" 2>&1)"
check z6 "$([ "$(studs "$EST")" = '$360.00 Unknown ' ] && [ "$(has "$EST" "no price for 12'-0\" wall")" = yes ] && [ "$(has "$OUT" "12'-0\" wall")" = yes ] && echo yes || echo no)" "studs $(studs "$EST")(by hand \$360.00 and none: no price for 12'-0\" wall)"

echo "== z7"
printf 'Material,UOM,Price,Per\n"Gypsum board",sheet,440,MSF\n"Stud, 2x6",EA,6900,M\nPaint,gal,4600,pallet\n' > "$T/per.csv"
cp "$ONE" "$T/z7.json"; OUT="$("$P" import prices "$T/z7.json" "$T/per.csv" --supplier Elk "${Q[@]}" 2>&1)"
COST="$(job_cost "$("$P" estimate "$T/z7.json" 2>&1)")"
check z7a "$([ "$(all "$OUT" '$440.00 per MSF is $14.08/sheet' '$6,900.00 per M is $6.90/EA')" = yes ] && [ "$(has "$OUT" 'not read: the column "Per"')" = no ] && [ "$COST" = '$559.20' ] && echo yes || echo no)" "$(grep -F ' per M' <<<"$OUT" | tr -s ' ' | tr '\n' ';') job cost $COST (by hand 10.3125 x 14.08 + 60 x 6.90 = \$559.20)"
check z7b "$([ "$(has "$OUT" '    row 4: Paint: its Per, "pallet"')" = yes ] && echo yes || echo no)" "$(grep -F 'row 4' <<<"$OUT" | tr -s ' ')"

echo "== z8"
printf 'Material,UOM,Price\n"Gypsum board",sheet,14\n' > "$T/ours.csv"; printf 'Material,UOM,Price\n"Gypsum board",sheet,40\n' > "$T/pine.csv"
cp "$ONE" "$T/z8.json"; "$P" import prices "$T/z8.json" "$T/ours.csv" "${Q[@]}" >/dev/null 2>&1
OUT="$("$P" import prices "$T/z8.json" "$T/pine.csv" --supplier Pine "${Q[@]}" 2>&1)"
LIST="$(entry "$("$P" price "$T/z8.json" list 2>&1)" "Gypsum board")"; EST="$("$P" estimate "$T/z8.json" 2>&1)"
check z8a "$([ "$(all "$OUT" "  held: 1" "Gypsum board from Pine: \$40.00/sheet is 2.9 times the job's \$14.00/sheet")" = yes ] && [ "$(all "$LIST" 'estimator     $14.00/sheet' 'Pine          $40.00/sheet' "held: 2.9 times the job's \$14.00/sheet")" = yes ] && [ "$(has "$LIST" "has not quoted")" = no ] && echo yes || echo no)" "$(tr -s ' ' <<<"$LIST" | tr '\n' ';')"
check z8b "$([ "$(has "$EST" '$412.50 held')" = yes ] && [ "$(job_cost "$EST")" = '$144.38' ] && echo yes || echo no)" "side by side: $(grep -E 'Gypsum board.*\$144.38 ' <<<"$EST" | tail -1 | tr -s ' '); job cost $(job_cost "$EST") (by hand 10.3125 x 40 = \$412.50; 10.3125 x 14 = \$144.38)"

echo "== z9"
typed "$T/sheet.csv" "$T/short.csv" "Gypsum board||Unit price|14.00" "Gypsum board||Quantity|30" "Paint||cut|"
cp "$TWO" "$T/z9.json"; OUT="$("$P" import prices "$T/z9.json" "$T/short.csv" --supplier Pine "${Q[@]}" 2>&1)"
check z9 "$([ "$(all "$OUT" "1 row of the sheet to quote is not on it: Paint" "Gypsum board: asked 27, quoted on 30 sheet")" = yes ] && [ "$(has "$OUT" 'not read: the column "Quantity"')" = no ] && echo yes || echo no)" "$(grep -E 'not on it|asked ' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"

echo "== z10"
printf 'Material,UOM,Price\n"Plate, 2x6",EA,9.60\n"Gypsum board",sheet,14.00 ea\n' > "$T/words.csv"
cp "$ONE" "$T/z10.json"; OUT="$("$P" import prices "$T/z10.json" "$T/words.csv" "${Q[@]}" 2>&1)"
check z10 "$([ "$(all "$OUT" "  2 rows read, 2 set" "Plate, 2x6: \$9.60/piece" "EA read as piece" "ea read as sheet")" = yes ] && echo yes || echo no)" "$(grep -F 'read as' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"

echo
if [ $FAILS = 0 ]; then echo "yardsizes: all points pass"; else echo "yardsizes: $FAILS points fail"; exit 1; fi
