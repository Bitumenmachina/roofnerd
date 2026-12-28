#!/usr/bin/env bash
# A yard's prices are taken as the yard gave them (call 538, contract 538C; the job, the steps and the figures by hand are in
# demos/yardtrue.md, written before it was built): a held price is in no total, a row of another size or of none is not
# used, one size however it is written, and a yard's total on the whole quantities its sheet asks.
# Run from the root:  demos/yardtrue.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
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

# The yard's figure on a row of the side by side, by the words the row begins with: the last on it.
last() { sed -n '/^SUPPLIERS, SIDE BY SIDE/,$p' <<<"$1" | grep -F -- "$2" | sed -n 1p | grep -oE '\$[0-9,]+\.[0-9]{2}( held)?|[0-9]+ of [0-9]+' | tail -1; }
prices() { printf '%s\n' "$2" > "$T/list.csv"; "$P" import prices "$1" "$T/list.csv" "${@:3}" "${Q[@]}" 2>&1; }

echo "== t1"
OAK="$T/oak.json"; cp "$TWO" "$OAK"
prices "$OAK" $'Material,UOM,Price\nGypsum board,sheet,14\nPaint,gal,40' >/dev/null
prices "$OAK" $'Material,UOM,Price\nGypsum board,sheet,15\nPaint,gal,300' --supplier Oak >/dev/null
EST="$("$P" estimate "$OAK" 2>&1)"
check t1a "$([ "$(last "$EST" "  total ")" = '$405.00' ] && [ "$(last "$EST" "lines in the total")" = "2 of 33" ] && echo yes || echo no)" "Oak's total $(last "$EST" "  total ") over $(last "$EST" "lines in the total") (by hand 27 x 15.00 = \$405.00)"
check t1b "$(all "$EST" '$450.00 held' '$720.00 held')" "the held paint is in its column, marked: $(grep -oE '\$[0-9.]+ held' <<<"$EST" | tr '\n' ' ')(by hand 1.5 x 300 and 2.4 x 300)"

echo "== t2"
"$P" export estimate "$OAK" "$T/oak.xlsx" >/dev/null 2>&1
BOOK="$(python3 -I - "$T/oak.xlsx" <<'PY'
import re, sys, openpyxl
rule = openpyxl.load_workbook(sys.argv[1])["Suppliers"]
shown = openpyxl.load_workbook(sys.argv[1], data_only=True)["Suppliers"]
paint = [r[2].value for r in shown.iter_rows() if r[0].value and "Paint" in str(r[0].value) and str(r[0].value).startswith("wall")]
at = next(r[2] for r in rule.iter_rows() if str(r[0].value or "").startswith("Total of what each has quoted"))
a, b = re.search(r"SUM\(C(\d+):C(\d+)\)", at.value).groups()
took = sum(c.value for (c,) in shown[f"C{a}:C{b}"] if isinstance(c.value, (int, float)))
print(" ".join(map(str, paint)), "%.2f" % took, "%.2f" % shown[at.coordinate].value)
PY
)"
check t2 "$([ "$BOOK" = "held held 405.00 405.00" ] && echo yes || echo no)" "the paint's cells, what the SUM takes in, its own figure: $BOOK (by hand held, held, 405.00)"

echo "== t3"
cp "$TWO" "$T/t3.json"; OUT="$(prices "$T/t3.json" $'Item,Size,UOM,Price\nGypsum board,4x12,sheet,19.50\nJoint tape,500 ft roll,roll,8.00\nWall sheathing,4x9 7/16,sheet,26.00\nWeather barrier,9x150,roll,199' --supplier Cedar)"
check t3a "$([ "$(all "$OUT" "  4 rows read, 0 set: 4 not used" "row 2: Gypsum board, 4x12: the job has none of that size; it asks 4x8, 1/2 in" "row 3: Joint tape, 500 ft roll: the job has none of that size; it asks a 250 ft roll" "row 4: Wall sheathing, 4x9 7/16: the job has none of that size; it asks 4x8, 7/16 in" "row 5: Weather barrier, 9x150: the job has none of that size; it asks a 900 SF roll")" = yes ] && [ "$(has "$OUT" "not read")" = no ] && [ -z "$(job_cost "$("$P" estimate "$T/t3.json" 2>&1)")" ] && echo yes || echo no)" "$(grep 'row [0-9]' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"
OUT="$(prices "$T/t3.json" $'Item,Size,UOM,Price\nGypsum board,4\' x 8\',sheet,14' --supplier Cedar)"
check t3b "$(all "$OUT" "1 row read, 1 set" '$14.00/sheet')" "the job's own size, written 4' x 8', is taken: $(grep 'Gypsum' <<<"$OUT" | tr -s ' ')"

echo "== t4"
cp "$TWO" "$T/t4.json"; OUT="$(prices "$T/t4.json" $'What,Item,UOM,Price\n1,"Stud, 2x6",EA,6.00' --supplier Pine)"
check t4 "$([ "$(all "$OUT" "0 set: 1 not used" "row 2: Stud, 2x6: its row says no size; the job asks 9'-0\" wall and 12'-0\" wall")" = yes ] && [ "$(studs "$("$P" estimate "$T/t4.json" 2>&1)")" = "Unknown Unknown " ] && echo yes || echo no)" "$(grep 'row 2' <<<"$OUT" | tr -s ' ')"

echo "== t5"
SPELT=""
for way in "9'|12'" "9 ft|12 ft" "9'-0\"\"|12'-0\"\"" "108 in|144 in" "9'-0\"\" wall|12'-0\"\" wall"; do
  cp "$TWO" "$T/t5.json"
  prices "$T/t5.json" "$(printf 'SKU,Item Description,Size,U/M,Price Each\n1,"Stud, 2x6","%s",EA,6.20\n2,"Stud, 2x6","%s",EA,10.90' "${way%|*}" "${way#*|}")" --supplier Birch >/dev/null
  SPELT="$SPELT$(studs "$("$P" estimate "$T/t5.json" 2>&1)")"
done
check t5a "$([ "$SPELT" = '$372.00 $381.50 $372.00 $381.50 $372.00 $381.50 $372.00 $381.50 $372.00 $381.50 ' ] && echo yes || echo no)" "five spellings: $SPELT(by hand 60 x 6.20 and 35 x 10.90, five times)"
OUT="$(prices "$T/t5.json" $'Item,Size,UOM,Price\n"Stud, 2x6",10 ft,EA,8' --supplier Birch)"
check t5b "$(has "$OUT" "Stud, 2x6, 10 ft: the job has none of that size; it asks 9'-0\" wall and 12'-0\" wall")" "$(grep 'row 2' <<<"$OUT" | tr -s ' ')"

echo "== t6"
LONG="$T/long.json"; "$P" new "$LONG" "Another made-up shed (not a real job)" >/dev/null
"$P" import assemblies "$LONG" starter >/dev/null
L2="$(first "$("$P" level "$LONG" Main --elevation "0 ft" --height "9 ft" "${A[@]}")")"
O2="$(first "$("$P" type "$LONG" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"
"$P" set "$LONG" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding" >/dev/null
"$P" wall "$LONG" "$L2" "$O2" --points "0,0 140,0" --height "9 ft" "${A[@]}" >/dev/null
"$P" wall "$LONG" "$L2" "$O2" --points "0,20 115,20" --height "12 ft" "${A[@]}" >/dev/null
"$P" export supplier "$LONG" "$T/long.csv" >/dev/null 2>&1
ASKED="$(grep '^Wall sheathing,' "$T/long.csv" | cut -d, -f2)"
typed "$T/long.csv" "$T/longback.csv" "Wall sheathing||Unit price|20.00"
"$P" import prices "$LONG" "$T/longback.csv" --supplier Pine "${Q[@]}" >/dev/null 2>&1
EST="$("$P" estimate "$LONG" 2>&1)"
check t6 "$([ "$ASKED" = 87 ] && [ "$(last "$EST" "  total ")" = '$1,740.00' ] && [ "$(job_cost "$EST")" = '$1,732.51' ] && [ "$(has "$EST" "on the whole quantities its sheet asks")" = yes ] && echo yes || echo no)" "asked $ASKED, Pine's total $(last "$EST" "  total "), job cost $(job_cost "$EST") (by hand 87 x 20.00 = \$1,740.00 and 826.88 + 905.63 = \$1,732.51)"

echo "== t7"
"$P" export supplier "$TWO" "$T/sheet.csv" >/dev/null 2>&1
typed "$T/sheet.csv" "$T/back.csv" "Stud, 2x6|9'-0\" wall|Unit price|6.00" "Stud, 2x6|12'-0\" wall|Unit price|11.00"
cp "$TWO" "$T/t7.json"; OUT="$("$P" import prices "$T/t7.json" "$T/back.csv" --supplier Pine "${Q[@]}" 2>&1)"
check t7 "$([ "$(has "$OUT" "  21 rows read, 2 set: 19 with no price")" = yes ] && grep -qx '  set: 2' <<<"$OUT" && [ "$(has "$OUT" 'the column "Note"')" = no ] && echo yes || echo no)" "$(grep -E 'rows read|^  set|not read' <<<"$OUT" | tr -s ' ' | tr '\n' ';') (by hand 2 + 19 = 21)"

echo "== t8"
QUOTED="$("$P" estimate "$OAK" 2>&1)"; NONE="$("$P" estimate "$TWO" 2>&1)"
check t8 "$([ "$(has "$QUOTED" generic)" = no ] && grep -qE '^ +ours +Oak$' <<<"$QUOTED" && [ "$(has "$NONE" generic)" = no ] && ! grep -qE '^ +ours' <<<"$NONE" && echo yes || echo no)" "the columns: $(grep -E '^ +(ours|generic) ' <<<"$QUOTED" | tr -s ' '); with no yard's quote: $(sed -n '/^SUPPLIERS, SIDE/,$p' <<<"$NONE" | sed -n 2p | tr -s ' ')"

echo
if [ $FAILS = 0 ]; then echo "yardtrue: all points pass"; else echo "yardtrue: $FAILS points fail"; exit 1; fi
