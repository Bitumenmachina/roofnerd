#!/usr/bin/env bash
# The yard's sheet goes out and comes back (DECISIONS.md call 389, M5b; the job, the steps and the figures are in
# demos/yard.md, written before it was built). Two made-up walls drawn from an empty job at the command line; every
# name and price is made up.
# Run from the root:  demos/yard.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. On the program as it was, y0
# fails and the rest is not run.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
pass() { echo "PASS $1: $2"; }
fail() { echo "FAIL $1: $2"; FAILS=$((FAILS + 1)); }
check() { if [ "$2" = yes ]; then pass "$1" "$3"; else fail "$1" "$3"; fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
all() { for want in "${@:2}"; do [ "$(has "$1" "$want")" = yes ] || { echo no; return; }; done; echo yes; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
# The first line of a text, cut short (never `head` under pipefail: call 382).
one() { local x="${1%%$'\n'*}"; echo "${x:0:170}"; }
A=(--status Assumed --source made-up)
Q=(--status Assumed --source "made-up quote")
# One cost line of one thing as the estimate sheet has it, and the lines under it up to the next line: `block <estimate> <path> <line>`.
block() { awk -v t="($2)" -v l="  $3 " '/^[^ ]/ {on=index($0, t) > 0; if (got) exit; next} on && got && /^  [^ ]/ {exit} on && index($0, l) == 1 {got=1} got {print}' <<<"$1"; }
amount_of() { block "$@" | sed -n 1p | grep -oE '\$[0-9,]+\.[0-9]{2}' | tail -n 1; }
# One row of the price list and the lines under it: `entry <list> <name>`.
entry() { awk -v n="$2  [" 'index($0, n) == 1 {got=1; print; next} got && /^[^ ]/ {exit} got && /^$/ {exit} got {print}' <<<"$1"; }
job_cost() { grep -E '^  Job cost ' <<<"$1" | grep -oE '\$[0-9,]+\.[0-9]{2}' | sed -n 1p; }
# A CSV file's rows, one a line, cells parted by "|".
rows() { python3 -I -c 'import csv,sys; [print("|".join(r)) for r in csv.reader(open(sys.argv[1]))]' "$1"; }
# A workbook's first tab, the same way.
book() { python3 -I -c 'import sys, openpyxl
for r in openpyxl.load_workbook(sys.argv[1]).worksheets[0].iter_rows(values_only=True): print("|".join("" if c is None else str(c) for c in r))' "$1"; }
# Type a price into a sheet's cell, by the name in its first column: `typed <in.csv> <out.csv> <column> name=price ...`.
typed() { python3 -I - "$@" <<'PY'
import csv, sys
src, dst, column, *pairs = sys.argv[1:]
want = dict(p.split("=", 1) for p in pairs)
rows = list(csv.reader(open(src)))
head = next(i for i, r in enumerate(rows) if column in r and r and r[0] in ("What to quote", "Material"))
at = rows[head].index(column)
for r in rows[head + 1:]:
    if r and r[0] in want:
        r.extend([""] * (at + 1 - len(r)))
        r[at] = want[r[0]]
csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(rows)
PY
}
# A CSV file made a workbook of one tab.
as_book() { python3 -I -c 'import csv, sys, openpyxl
wb = openpyxl.Workbook(); ws = wb.active; ws.title = "To quote"
for r in csv.reader(open(sys.argv[1])): ws.append(r)
wb.save(sys.argv[2])' "$1" "$2"; }

# The two walls, drawn: `draw <job>`.
draw() {
  local J="$1"
  "$P" new "$J" "Two made-up walls (not a real job)" >/dev/null
  "$P" import assemblies "$J" starter >/dev/null
  LEVEL="$(first "$("$P" level "$J" "Main" --elevation "0 ft" --height "9 ft" "${A[@]}")")"
  LAPT="$(first "$("$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"
  BRICKT="$(first "$("$P" type "$J" wall "Brick, 6 in" --thickness "6 in" "${A[@]}")")"
  "$P" set "$J" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding" >/dev/null
  "$P" set "$J" "Brick, 6 in" priced_as "Exterior wall, 2x6, brick veneer" >/dev/null
  W1="$(first "$("$P" wall "$J" "$LEVEL" "$LAPT" --points "0,0 20,0" --height "9 ft" "${A[@]}")")"
  W2="$(first "$("$P" wall "$J" "$LEVEL" "$BRICKT" --points "0,30 20,30" --height "9 ft" "${A[@]}")")"
}

J="$T/walls.json"
draw "$J"
cp "$J" "$T/drawn.json"
echo "drawn: walls $W1 (lap siding) and $W2 (brick veneer)"

# ---- y0. The sheet to quote has a place for the yard's price ----
echo "== y0"
"$P" export supplier "$J" "$T/quote.csv" >/dev/null 2>&1
"$P" export supplier "$J" "$T/quote.xlsx" >/dev/null 2>&1
SHEET="$(rows "$T/quote.csv")"
HEAD="What to quote|Quantity|Unit|How sure|Note|Unit price"
BODY="$(awk -v h="$HEAD" 'got && !/./ {exit} got {print} $0 == h {got=1}' <<<"$SHEET")"
N="$(grep -c . <<<"$BODY")"
EMPTY="$(grep -cE '\|$' <<<"$BODY")"
check y0a "$([ "$(grep -cxF "$HEAD" <<<"$SHEET")" = 1 ] && [ "$N" = 13 ] && [ "$EMPTY" = 13 ] && [ "$(has "$SHEET" "None of our prices are in this list.")" = yes ] && echo yes || echo no)" "quote.csv: headings $(grep -E '^What to quote' <<<"$SHEET"); $N rows, $EMPTY with an empty Price (by hand 13 and 13: 12, and contract 410C's compound, tape, screws and primer, less the three at 0 LF, Corner board, Header and Sill, named under it: call 464 D)"
BOOK="$(book "$T/quote.xlsx" 2>&1)"
check y0b "$([ "$(grep -cxF "$HEAD" <<<"$BOOK")" = 1 ] && echo yes || echo no)" "quote.xlsx: headings $(grep -E '^What to quote' <<<"$BOOK" | cut -c1-120)"
if [ $FAILS != 0 ]; then echo; echo "yard: y0 fails, and the rest is not run"; exit 1; fi

# ---- y1. The yard's sheet comes back ----
echo "== y1"
typed "$T/quote.csv" "$T/back.csv" "Unit price" "Wall sheathing=19.10" "Gypsum board=13.90" "Lap siding=4.05" "Paint=0" "Brick ties and flashing=0.42"
as_book "$T/back.csv" "$T/back.xlsx"
for back in back.csv back.xlsx; do
  JB="$T/y1-$back.json"; cp "$T/drawn.json" "$JB"
  OUT="$("$P" import prices "$JB" "$T/$back" --supplier "North Yard" "${Q[@]}" 2>&1)"; RC=$?
  echo "$OUT" > "$T/y1-$back.txt"
  TAKEN="$(grep -cE "^    (Wall sheathing|Gypsum board|Lap siding) from North Yard: .*takes North Yard's" <<<"$OUT")"
  check "y1a ($back)" "$([ $RC = 0 ] && [ "$TAKEN" = 3 ] && [ "$(all "$OUT" "Paint: \$0.00 is not taken" "Brick ties and flashing: \$0.42/SF, set on its line" "8 rows North Yard did not quote: nothing is set for them" 'not read: the column "How sure"')" = yes ] && echo yes || echo no)" "exit $RC; $TAKEN quotes taken (by hand 3); $(grep -F 'Paint:' <<<"$OUT" | tr -s ' ' | cut -c1-110); $(grep -F 'did not quote' <<<"$OUT" | tr -s ' ')"
  LIST="$("$P" price "$JB" list 2>&1)"
  BATT="$(entry "$LIST" "Batt insulation")"; PAINT="$(entry "$LIST" "Paint")"; SHEATH="$(entry "$LIST" "Wall sheathing")"
  check "y1b ($back)" "$([ "$(has "$BATT" "North Yard  has not quoted it")" = yes ] && [ "$(all "$PAINT" "estimator   ? no price" "North Yard  has not quoted it")" = yes ] && [ "$(has "$SHEATH" "North Yard  ~ \$19.10/sheet (made-up quote)")" = yes ] && echo yes || echo no)" "the price list: Batt insulation $(grep -F 'North Yard' <<<"$BATT" | tr -s ' '); Paint $(tr '\n' '|' <<<"$PAINT" | tr -s ' ' | cut -c1-120); sheathing $(grep -F 'North Yard' <<<"$SHEATH" | tr -s ' ' | tr '\n' '|')"
  EST="$("$P" estimate "$JB" 2>&1)"
  S="$(amount_of "$EST" "$W1" "Wall sheathing") $(amount_of "$EST" "$W2" "Wall sheathing")"
  G="$(amount_of "$EST" "$W1" "Gypsum board, inside face") $(amount_of "$EST" "$W2" "Gypsum board, inside face")"
  L="$(amount_of "$EST" "$W1" "Lap siding")"
  PA="$(amount_of "$EST" "$W1" "Paint, inside face, two coats")$(amount_of "$EST" "$W2" "Paint, inside face, two coats")"
  check "y1c ($back)" "$([ "$S" = '$112.81 $112.81' ] && [ "$G" = '$86.01 $86.01' ] && [ "$L" = '$801.90' ] && [ "$(job_cost "$EST")" = '$1,275.14' ] && [ -z "$PA" ] && echo yes || echo no)" "sheathing $S (by hand 180 x 1.05 / 32 = 5.90625 sheet x \$19.10 = \$112.81 each), gypsum board $G (180 x 1.10 / 32 = 6.1875 x \$13.90 = \$86.01 each), lap siding $L (180 x 1.10 = 198 x \$4.05 = \$801.90), job cost $(job_cost "$EST") (with 180 SF of brick ties x \$0.42 = \$75.60, by hand \$1,275.14); the paint lines' figures \"$PA\" (by hand none)"
done

# ---- y2. Our own price list under a yard's name ----
echo "== y2"
J2="$T/own.json"; cp "$T/drawn.json" "$J2"
"$P" set "$J2" "Wall sheathing" price '$18.40/sheet' "${A[@]}" >/dev/null
"$P" set "$J2" "Lap siding" price '$4.25/SF' "${A[@]}" >/dev/null
"$P" set "$J2" "Gypsum board" price '$14.75/sheet' "${A[@]}" >/dev/null
check y2a "$([ "$(job_cost "$("$P" estimate "$J2" 2>&1)")" = '$1,241.40' ] && echo yes || echo no)" "the estimator's own prices: job cost $(job_cost "$("$P" estimate "$J2" 2>&1)") (by hand 2 x 108.68 (5.90625 x 18.40) + 841.50 (198 x 4.25) + 2 x 91.27 (6.1875 x 14.75) = \$1,241.40)"
"$P" export prices "$J2" "$T/sent.csv" >/dev/null 2>&1
SENT="$(( $(rows "$T/sent.csv" | grep -c .) - 1 ))"
typed "$T/sent.csv" "$T/own-back.csv" Price "Wall sheathing=19.10" "Batt insulation=0.88"
cp "$J2" "$T/own-before.json"
OUT="$("$P" import prices "$J2" "$T/own-back.csv" --supplier "North Yard" "${Q[@]}" 2>&1)"; RC=$?
echo "$OUT" > "$T/y2-out.txt"
QUOTES="$(grep -cE '^    [A-Z].* from North Yard: ' <<<"$OUT")"
check y2b "$([ $RC = 0 ] && [ "$SENT" = 65 ] && [ "$QUOTES" = 2 ] && [ "$(all "$OUT" "Wall sheathing from North Yard: \$19.10/sheet, a new quote" "Batt insulation from North Yard: \$0.88/SF" "63 rows are the job's own prices, unchanged: not taken as North Yard's")" = yes ] && echo yes || echo no)" "$SENT rows sent (by hand 65: the starter's 54 materials, contract 410C's nine and contract 410D's two); exit $RC; $QUOTES quotes taken (by hand 2); $(grep -F "job's own prices" <<<"$OUT" | tr -s ' ')"
LIST="$("$P" price "$J2" list 2>&1)"
EST="$("$P" estimate "$J2" 2>&1)"
check y2c "$([ "$(has "$(entry "$LIST" "Lap siding")" "North Yard  has not quoted it")" = yes ] && [ "$(has "$(entry "$LIST" "Gypsum board")" "North Yard  has not quoted it")" = yes ] && [ "$(has "$(entry "$LIST" "Wall sheathing")" "estimator   ~ \$18.40/sheet")" = yes ] && [ "$(job_cost "$EST")" = '$1,558.20' ] && echo yes || echo no)" "lap siding: $(grep -F 'North Yard' <<<"$(entry "$LIST" "Lap siding")" | tr -s ' '); sheathing's estimator $(grep -F 'estimator' <<<"$(entry "$LIST" "Wall sheathing")" | tr -s ' ' | cut -c1-60); job cost $(job_cost "$EST") (by hand \$1,241.40 + 360 x \$0.88 = \$1,558.20)"
J2b="$T/own-b.json"; cp "$T/own-before.json" "$J2b"
OUT="$("$P" import prices "$J2b" "$T/own-back.csv" --supplier "North Yard" 2>&1)"; RC=$?
echo "$OUT" > "$T/y2d-out.txt"
LIST2="$("$P" price "$J2b" list 2>&1)"
NY="$(grep -E '^    North Yard +~ ' <<<"$LIST2")"
check y2d "$([ $RC = 0 ] && [ "$(grep -cE '^    [A-Z].* from North Yard: ' <<<"$OUT")" = 2 ] && [ "$(has "$OUT" "2 rows typed over on our price list are taken as North Yard's quotes, Assumed, where from \"North Yard, typed on our price list\"")" = yes ] && [ "$(grep -c . <<<"$NY")" = 2 ] && [ "$(grep -cF '(North Yard, typed on our price list)' <<<"$NY")" = 2 ] && [ "$(has "$NY" "made-up")" = no ] && [ "$(job_cost "$("$P" estimate "$J2b" 2>&1)")" = '$1,558.20' ] && echo yes || echo no)" "without --status and --source: exit $RC; $(grep -F 'typed over' <<<"$OUT" | tr -s ' ' | cut -c1-170); North Yard's rows: $(tr -s ' ' <<<"$NY" | tr '\n' '|' | cut -c1-200); job cost $(job_cost "$("$P" estimate "$J2b" 2>&1)") (by hand \$1,471.34)"
J2c="$T/one-row.json"; cp "$T/own-before.json" "$J2c"
printf 'Material,Bought by,Price,How sure,Where from\nWall sheathing,sheet,19.10,Assumed,made-up\n' > "$T/west.csv"
OUT="$("$P" import prices "$J2c" "$T/west.csv" --supplier "West Yard" 2>&1)"; RC=$?
check y2e "$([ $RC = 0 ] && [ "$(has "$(entry "$("$P" price "$J2c" list 2>&1)" "Wall sheathing")" "West Yard   ~ \$19.10/sheet (made-up)")" = yes ] && echo yes || echo no)" "a supplier's one-row list whose words read as ours: exit $RC; $(grep -F 'West Yard' <<<"$(entry "$("$P" price "$J2c" list 2>&1)" "Wall sheathing")" | tr -s ' ')"

# ---- y3. Two rows, two prices ----
echo "== y3"
J3="$T/east.json"; cp "$T/drawn.json" "$J3"
printf 'Material,Bought by,Price\nBatt insulation,SF,0.85\nBatt insulation,SF,0.95\nPaint,gal,46.00\nPaint,gal,46.00\n' > "$T/east.csv"
OUT="$("$P" import prices "$J3" "$T/east.csv" --supplier "East Yard" "${A[@]}" 2>&1)"; RC=$?
TWO="Batt insulation: rows 2 and 3 of this list give it two prices, \$0.85/SF and \$0.95/SF; neither was used"
LIST="$("$P" price "$J3" list 2>&1)"
check y3 "$([ $RC = 0 ] && [ "$(grep -cF "$TWO" <<<"$OUT")" = 2 ] && [ "$(grep -cE '^    Paint from East Yard: \$46.00/gal' <<<"$OUT")" = 1 ] && [ "$(has "$(entry "$LIST" "Batt insulation")" "East Yard   has not quoted it")" = yes ] && echo yes || echo no)" "exit $RC; $(grep -F 'two prices' <<<"$OUT" | sed -n 1p | tr -s ' '); $(grep -F 'Paint from East Yard' <<<"$OUT" | tr -s ' ' | cut -c1-80)"

# ---- y4. A zero somebody typed on purpose still stands ----
echo "== y4"
J4="$T/zero.json"; cp "$T/drawn.json" "$J4"
OUT="$("$P" set "$J4" Paint price '$0/gal' --status Assumed --source "owner furnishes" 2>&1)"; RC=$?
check y4a "$([ $RC = 0 ] && [ "$(has "$(entry "$("$P" price "$J4" list 2>&1)" "Paint")" "estimator   ~ \$0.00/gal (owner furnishes)")" = yes ] && echo yes || echo no)" "\$0 typed for Paint: exit $RC; $(grep -F estimator <<<"$(entry "$("$P" price "$J4" list 2>&1)" "Paint")" | tr -s ' ')"
"$P" export database "$J4" "$T/d1.xlsx" >/dev/null 2>&1
"$P" export database "$J4" "$T/d1" >/dev/null 2>&1
J4b="$T/empty.json"; "$P" new "$J4b" "An empty made-up job (not a real job)" >/dev/null
OUT="$("$P" import database "$J4b" "$T/d1.xlsx" 2>&1)"; RC=$?
"$P" export database "$J4b" "$T/d2.xlsx" >/dev/null 2>&1
"$P" export database "$J4b" "$T/d2" >/dev/null 2>&1
# The two workbooks are the same in every part but the one that holds the second each was written in (docProps/core.xml):
# byte for byte, this point failed whenever the two were written in two seconds (seen one run in five, 2026-12-19).
# And the job's name at the foot of each page, which is each job's own (contract 461W): every cell is still compared.
same_book() { python3 - "$1" "$2" <<'PY'
import re, sys, zipfile
def parts(p):
    z = zipfile.ZipFile(p)
    return {n: re.sub(rb"(<oddFooter>&amp;L).*?(&amp;Rpage )", rb"\1\2", z.read(n)) for n in z.namelist() if n != "docProps/core.xml"}
a, b = parts(sys.argv[1]), parts(sys.argv[2])
sys.exit(0 if a and a == b else 1)
PY
}
check y4b "$([ $RC = 0 ] && [ "$(has "$(entry "$("$P" price "$J4b" list 2>&1)" "Paint")" "estimator   ~ \$0.00/gal (owner furnishes)")" = yes ] && same_book "$T/d1.xlsx" "$T/d2.xlsx" && diff -r "$T/d1" "$T/d2" >/dev/null && echo yes || echo no)" "into an empty job: exit $RC; Paint $(grep -F estimator <<<"$(entry "$("$P" price "$J4b" list 2>&1)" "Paint")" | tr -s ' '); the workbook $(cmp -s "$T/d1.xlsx" "$T/d2.xlsx" && echo "the same, byte for byte" || echo "differs"); the folder $(diff -r "$T/d1" "$T/d2" >/dev/null && echo "the same" || echo "differs")"
printf 'Material,Bought by,Price\nPaint,gal,0\n' > "$T/zero.csv"
J4c="$T/zero-yard.json"; cp "$T/drawn.json" "$J4c"
OUT="$("$P" import prices "$J4c" "$T/zero.csv" --supplier "East Yard" "${A[@]}" 2>&1)"; RC=$?
check y4c "$([ $RC = 0 ] && [ "$(has "$OUT" "row 2: Paint: \$0.00 is not taken from a list as a price; a price of nothing is set by its name, on purpose")" = yes ] && [ "$(has "$(entry "$("$P" price "$J4c" list 2>&1)" "Paint")" "estimator   ? no price")" = yes ] && echo yes || echo no)" "a yard's row at 0: exit $RC; $(grep -F 'Paint:' <<<"$OUT" | tr -s ' ')"

# ---- y5. A line at $0.00 is counted where the money is read ----
echo "== y5"
EST="$("$P" estimate "$J4" 2>&1)"
NONE="$("$P" estimate "$T/drawn.json" 2>&1)"
"$P" export estimate "$J4" "$T/out.csv" >/dev/null 2>&1
"$P" export estimate "$J4" "$T/out.xlsx" >/dev/null 2>&1
MARK="its price is \$0.00 as entered: nothing is charged for it"
IN_CSV="$(rows "$T/out.csv" | grep -F 'Paint, inside face, two coats' | grep -cF "$MARK")"
IN_BOOK="$(book "$T/out.xlsx" | grep -F 'Paint, inside face, two coats' | grep -cF "$MARK")"
check y5 "$([ "$(grep -cF "2 lines are priced at \$0.00" <<<"$EST")" = 1 ] && [ "$(has "$NONE" "priced at \$0.00")" = no ] && [ "$IN_CSV" = 2 ] && [ "$IN_BOOK" = 2 ] && echo yes || echo no)" "the recap: $(grep -F 'priced at $0.00' <<<"$EST" | tr -s ' '); with none at \$0.00 it says $(grep -cF 'priced at $0.00' <<<"$NONE") such line; the two Paint lines marked in out.csv $IN_CSV, in out.xlsx $IN_BOOK (by hand 2 and 2)"

# ---- y7. Our own list with every row typed over (call 390, Y4) ----
echo "== y7"
J7="$T/all-typed.json"; cp "$T/drawn.json" "$J7"
"$P" set "$J7" "Wall sheathing" price '$18.40/sheet' "${A[@]}" >/dev/null
"$P" export prices "$J7" "$T/all-sent.csv" >/dev/null 2>&1
python3 -I - "$T/all-sent.csv" "$T/all-back.csv" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1])))
for r in rows[1:]:
    r[2] = "19.10" if r[0] == "Wall sheathing" else "1.00"
csv.writer(open(sys.argv[2], "w", newline=""), lineterminator="\n").writerows(rows)
PY
N7="$(( $(rows "$T/all-back.csv" | grep -c .) - 1 ))"
OUT="$("$P" import prices "$J7" "$T/all-back.csv" --supplier "North Yard" 2>&1)"; RC=$?
LIST="$("$P" price "$J7" list 2>&1)"
NY="$(grep -E '^    North Yard ' <<<"$LIST")"
check y7 "$([ $RC = 0 ] && [ "$(has "$OUT" "not used: 0")" = yes ] && [ "$(grep -cE '^    [A-Z].* from North Yard: ' <<<"$OUT")" = "$N7" ] && [ "$(grep -cF '~ ' <<<"$NY")" = "$N7" ] && [ "$(grep -cF '(North Yard, typed on our price list)' <<<"$NY")" = "$N7" ] && [ "$(has "$NY" "made-up")" = no ] && [ "$(has "$(entry "$LIST" "Wall sheathing")" "estimator   ~ \$18.40/sheet")" = yes ] && echo yes || echo no)" "every row typed over: exit $RC; $(grep -cE '^    [A-Z].* from North Yard: ' <<<"$OUT") of $N7 rows taken as North Yard's, $(grep -cF '(North Yard, typed on our price list)' <<<"$NY") \"typed on our price list\"; $(grep -F 'not used:' <<<"$OUT" | tr -s ' '); our sheathing $(grep -F estimator <<<"$(entry "$LIST" "Wall sheathing")" | tr -s ' ' | cut -c1-40)"

# ---- y8. The earlier price stands, and is said; many changed (call 390, Y2, Y3) ----
echo "== y8"
J8="$T/twice.json"; cp "$T/y1-back.csv.json" "$J8"
typed "$T/quote.csv" "$T/second.csv" "Unit price" "Wall sheathing=19.50" "Lap siding=4.15" "Paint=0" "Brick ties and flashing=0.42"
OUT="$("$P" import prices "$J8" "$T/second.csv" --supplier "North Yard" "${Q[@]}" 2>&1)"; RC=$?
check y8 "$([ $RC = 0 ] && [ "$(all "$OUT" "1 of them has North Yard's earlier price; it stands" "2 of North Yard's 4 prices changed" "Wall sheathing from North Yard: \$19.10/sheet becomes \$19.50/sheet" "Lap siding from North Yard: \$4.05/SF becomes \$4.15/SF")" = yes ] && [ "$(has "$(entry "$("$P" price "$J8" list 2>&1)" "Gypsum board")" "North Yard  ~ \$13.90/sheet")" = yes ] && echo yes || echo no)" "the second sheet: exit $RC; $(grep -F 'earlier price' <<<"$OUT" | tr -s ' '); $(grep -F 'prices changed' <<<"$OUT" | tr -s ' ') (by hand 2 of the 4 y1 set)"

# ---- y9. A counter man's unit (call 390, Y6) ----
echo "== y9"
J9="$T/each.json"; cp "$T/drawn.json" "$J9"
EA="$("$P" price "$J9" list 2>&1 | grep -E '  bought by the EA$' | sed -n 1p | sed -E 's/  \[.*//')"
printf 'Material,Bought by,Price\n"%s",each,3.25\n' "$EA" > "$T/each.csv"
OUT1="$("$P" import prices "$J9" "$T/each.csv" --supplier "East Yard" "${A[@]}" 2>&1)"
printf 'Material,Bought by,Price\n"%s",pcs,3.40\n' "$EA" > "$T/pcs.csv"
OUT2="$("$P" import prices "$J9" "$T/pcs.csv" --supplier "East Yard" "${A[@]}" 2>&1)"
check y9 "$([ -n "$EA" ] && [ "$(has "$OUT1" "not used: 0")" = yes ] && [ "$(has "$OUT2" "not used: 0")" = yes ] && [ "$(has "$(entry "$("$P" price "$J9" list 2>&1)" "$EA")" "East Yard   ~ \$3.40/EA")" = yes ] && echo yes || echo no)" "\"$EA\" (bought by the EA) at \"each\" then \"pcs\": $(grep -F "$EA from" <<<"$OUT2" | tr -s ' ' | cut -c1-100)"

# ---- y10. An old sheet, with no Price column (call 390, Y8) ----
echo "== y10"
python3 -I - "$T/quote.csv" "$T/old.csv" <<'PY'
import csv, sys
rows = [r[:5] for r in csv.reader(open(sys.argv[1]))]
csv.writer(open(sys.argv[2], "w", newline=""), lineterminator="\n").writerows(rows)
PY
J10="$T/old.json"; cp "$T/drawn.json" "$J10"
OUT="$("$P" import prices "$J10" "$T/old.csv" --supplier "North Yard" "${Q[@]}" 2>&1)"; RC=$?
check y10 "$([ $RC != 0 ] && [ "$(has "$OUT" "this sheet to quote has no Unit price column: write the sheet again (export supplier) and send that one")" = yes ] && cmp -s "$J10" "$T/drawn.json" && echo yes || echo no)" "exit $RC, the job as it was; $(one "$OUT" | sed "s|$T/||")"

# ---- y11. Quantity 0 in the file (call 390, Y1) ----
echo "== y11"
J11="$T/corner.json"; cp "$T/drawn.json" "$J11"
"$P" set "$J11" "Corner board" price '$2.10/LF' "${A[@]}" >/dev/null
"$P" export estimate "$J11" "$T/corner.csv" >/dev/null 2>&1
ROW="$(rows "$T/corner.csv" | grep -E "^wall 1\|Corner boards\|")"
check y11 "$([ "$(has "$ROW" "0.00")" = yes ] && [ "$(has "$ROW" "the line's quantity is 0, so it comes to nothing")" = yes ] && [ "$(grep -cF 'priced at $0.00' <<<"$("$P" estimate "$J11" 2>&1)")" = 0 ] && echo yes || echo no)" "wall 1's corner boards in the estimate written out: $(cut -c1-170 <<<"$ROW")"

# ---- y12 to y16. The yard's sheet buys whole, once (call 411, contract 411A) ----
# One cell of a sheet to quote, by the row's first cell and the column's heading: `cell <csv or xlsx> <row> <heading>`.
cell() { python3 -I - "$@" <<'PY2'
import csv, sys
path, name, column = sys.argv[1:]
if path.endswith(".xlsx"):
    import openpyxl
    rows = [["" if c is None else str(c) for c in r] for r in openpyxl.load_workbook(path).worksheets[0].iter_rows(values_only=True)]
else:
    rows = list(csv.reader(open(path)))
head = next(i for i, r in enumerate(rows) if r and r[0] == "What to quote")
at = rows[head].index(column) if column in rows[head] else None
for r in rows[head + 1:]:
    if r and r[0] == name:
        print("" if at is None or at >= len(r) else r[at]); break
else:
    print("(no row)")
PY2
}
# A row as Quantity|Unit|Note: `qun <sheet> <row>`.
qun() { echo "$(cell "$1" "$2" Quantity)|$(cell "$1" "$2" Unit)|$(cell "$1" "$2" Note)"; }
SJ="$T/sample.json"
"$P" sixteen "$SJ" --assembled >/dev/null 2>&1
"$P" export supplier "$SJ" "$T/sq.csv" >/dev/null 2>&1
"$P" export supplier "$SJ" "$T/sq.xlsx" >/dev/null 2>&1
echo "== y12"
HEAD411="What to quote|Quantity|Unit|How sure|Note|Unit price"
SECOND411="Quantities only, by what is bought and the unit it is bought by. Quote every row. A quantity marked Assumed can change before the order. None of our prices are in this list."
SQ="$(rows "$T/sq.csv")"; SB="$(book "$T/sq.xlsx" 2>&1)"
SQBODY="$(awk -v h="$HEAD411" 'got && /./ {print} $0 == h {got=1}' <<<"$SQ" | grep -vE '^Not in this list|^\|')"
check y12a "$([ "$(grep -cxF "$HEAD411" <<<"$SQ")" = 1 ] && [ "$(grep -cxF "$HEAD411" <<<"$SB")" = 1 ] && [ "$(sed -n 2p <<<"$SQ")" = "$SECOND411" ] && [ "$(grep -c . <<<"$SQBODY")" = 73 ] && [ "$(grep -cE '\|$' <<<"$SQBODY")" = 73 ] && echo yes || echo no)" "the sample's sheet: headings $(grep -E '^What to quote' <<<"$SQ"); the workbook's $(grep -E '^What to quote' <<<"$SB"); second row \"$(sed -n 2p <<<"$SQ" | cut -c1-150)\"; $(grep -c . <<<"$SQBODY") rows, $(grep -cE '\|$' <<<"$SQBODY") with the last column empty (by hand 73 and 73: 65 before contract 469Y, and three heights of 2x6 studs for one, two of 2x4 and six lengths of rafter; the 65: 59, and by size the 17 window units on six rows for one and the 8 interior doors on two, call 464 D)"
Y0BODY="$(awk -v h="$HEAD411" 'got && !/./ {exit} got {print} $0 == h {got=1}' <<<"$SHEET")"
check y12b "$([ "$(grep -cxF "$HEAD411" <<<"$SHEET")" = 1 ] && [ "$(grep -c . <<<"$Y0BODY")" = 13 ] && [ "$(grep -cE '\|$' <<<"$Y0BODY")" = 13 ] && echo yes || echo no)" "y0's sheet: $(grep -c . <<<"$Y0BODY") rows under the six headings, $(grep -cE '\|$' <<<"$Y0BODY") with the last column empty (by hand 13 and 13, as y0a)"
echo "== y13"
for want in "Weather barrier=3|roll|900 SF roll; includes 10 % waste; 2.8006 roll worked out" "Underlayment=2|roll|1000 SF roll; includes 10 % waste; 1.5496 roll worked out" "Vapor barrier=1|roll|2940 SF roll; 0.3926 roll worked out" "Paint=33|gal|32.2707 gal worked out" "Header=198.33|LF|2x10, 8 ft; 52 cuts from 8 ft, the longest 5'-3\"" "Concrete=25|CY|includes 5 % waste; 24.6816 CY worked out" "Stud, 2x6=10|EA|8'-0\" wall; includes 10 % waste"; do
  name="${want%%=*}"
  for sheet in sq.csv sq.xlsx; do
    got="$(qun "$T/$sheet" "$name")"
    check "y13 ($name, $sheet)" "$([ "$got" = "${want#*=}" ] && echo yes || echo no)" "$name: $got (by hand ${want#*=})"
  done
done
echo "== y14"
JX="$T/existing.json"; cp "$T/drawn.json" "$JX"
"$P" mark "$JX" "$W2" existing --keep --status Known --source made-up >/dev/null 2>&1
"$P" export supplier "$JX" "$T/ex.csv" >/dev/null 2>&1
for want in "Weather barrier=1|roll|900 SF roll; includes 0.22 roll on work existing to remain; includes 10 % waste; 0.44 roll worked out" "Paint=2|gal|includes 0.9 gal on work existing to remain; 1.8 gal worked out" "Stud, 2x6=36|EA|9'-0\" wall; includes 18 EA on work existing to remain; includes 10 % waste" "Brick ties and flashing=180|SF|all of it on work existing to remain" "Lap siding=198|SF|includes 10 % waste"; do
  name="${want%%=*}"; got="$(qun "$T/ex.csv" "$name")"
  check "y14 ($name)" "$([ "$got" = "${want#*=}" ] && [ "$(cell "$T/ex.csv" "$name" Work)" = "" ] && echo yes || echo no)" "$name: $got (by hand ${want#*=}); a Work column: \"$(cell "$T/ex.csv" "$name" Work)\" (by hand none)"
done
echo "== y15"
SJ1="$T/s15a.json"; SJ2="$T/s15b.json"; cp "$SJ" "$SJ1"; cp "$SJ" "$SJ2"
typed "$T/sq.csv" "$T/sq-back.csv" "Unit price" "Stud, 2x6=7.10" "Weather barrier=180.00" "Paint=48.00"
K411=(--status Known --source "a yard's prices on our sheet (made up)")
OUT="$("$P" import prices "$SJ1" "$T/sq-back.csv" "${K411[@]}" 2>&1)"; RC=$?
# The studs a row a size, as the job asks them (call 538).
printf 'Material,Bought by,Price,Size\n"Stud, 2x6",EA,7.10,8 ft\n"Stud, 2x6",EA,7.10,9 ft\n"Stud, 2x6",EA,7.10,10 ft\nWeather barrier,roll,180.00,\nPaint,gal,48.00,\n' > "$T/own3.csv"
OUT2="$("$P" import prices "$SJ2" "$T/own3.csv" "${K411[@]}" 2>&1)"; RC2=$?
E1="$("$P" estimate "$SJ1" 2>&1)"; E2="$("$P" estimate "$SJ2" 2>&1)"
# The studs alone, by hand: 389 x ($7.10 - $6.85) = $97.25 of the Material row.
material411() { grep -E '^  Material ' <<<"$("$P" estimate "$1" 2>&1)" | grep -oE '\$[0-9,]+\.[0-9]{2}' | sed -n 1p | tr -d '$,'; }
SJ4="$T/s15c.json"; cp "$SJ" "$SJ4"
typed "$T/sq.csv" "$T/sq-stud.csv" "Unit price" "Stud, 2x6=7.10"
"$P" import prices "$SJ4" "$T/sq-stud.csv" "${K411[@]}" >/dev/null 2>&1
STUDMOVE="$(python3 -I -c "import sys; print('%.2f' % (float(sys.argv[2]) - float(sys.argv[1])))" "$(material411 "$SJ")" "$(material411 "$SJ4")")"
check y15 "$([ $RC = 0 ] && [ $RC2 = 0 ] && [ "$(all "$OUT" "  set: 5" "  not used: 0")" = yes ] && [ "$(has "$OUT" "row's total")" = no ] && [ "$(has "$OUT2" "  set: 5")" = yes ] && [ "$E1" = "$E2" ] && [ "$STUDMOVE" = 97.25 ] && echo yes || echo no)" "the sheet: exit $RC; $(grep -E '^  (set|not used):' <<<"$OUT" | tr -s ' ' | tr '\n' ';'); the yard's own list: exit $RC2, $(grep -E '^  set:' <<<"$OUT2" | tr -s ' '); the two estimates $([ "$E1" = "$E2" ] && echo "the same" || echo "differ"); the studs alone moved Material $STUDMOVE (by hand 389 x 0.25 = 97.25)"
echo "== y16"
SJ3="$T/s16.json"; cp "$SJ" "$SJ3"
typed "$T/sq.csv" "$T/sq-total.csv" "Unit price" "Weather barrier=525.00"
# Three times the job's price: held unless taken (contract 410Y4, demos/unitprice.md u21); taken here, as it was.
OUT="$("$P" import prices "$SJ3" "$T/sq-total.csv" "${K411[@]}" --take-far 2>&1)"; RC=$?
NOTE411="Weather barrier: \$525.00/roll is 3 times \$175.00: it reads like the row's total; a unit price was wanted"
check y16 "$([ $RC = 0 ] && [ "$(has "$OUT" "Weather barrier: \$175.00/roll becomes \$525.00/roll")" = yes ] && [ "$(grep -cF "  NOTE: $NOTE411" <<<"$OUT")" = 1 ] && echo yes || echo no)" "exit $RC; $(grep -F 'Weather barrier:' <<<"$OUT" | tr -s ' ' | tr '\n' ';' | cut -c1-220) (by hand once: $NOTE411)"

# ---- y17 to y20. Work not new said with its quantity; a row quotes what it can; a counter's units; the count (call 418) ----
echo "== y17"
for want in "Stud, 2x6=36|EA|9'-0\" wall; includes 18 EA on work existing to remain; includes 10 % waste" "Plate, 2x6=10|EA|16 ft; includes 5 EA on work existing to remain; includes 10 % waste" "Wall sheathing=12|sheet|4x8, 7/16 in; includes 5.9063 sheet on work existing to remain; includes 5 % waste; 11.8126 sheet worked out" "Weather barrier=1|roll|900 SF roll; includes 0.22 roll on work existing to remain; includes 10 % waste; 0.44 roll worked out" "Batt insulation=360|SF|includes 180 SF on work existing to remain" "Gypsum board=13|sheet|4x8, 1/2 in; includes 6.1875 sheet on work existing to remain; includes 10 % waste; 12.375 sheet worked out" "Paint=2|gal|includes 0.9 gal on work existing to remain; 1.8 gal worked out" "Brick ties and flashing=180|SF|all of it on work existing to remain" "Lap siding=198|SF|includes 10 % waste"; do
  name="${want%%=*}"; got="$(qun "$T/ex.csv" "$name")"
  check "y17a ($name)" "$([ "$got" = "${want#*=}" ] && echo yes || echo no)" "wall 2 existing: $name: $got (by hand ${want#*=})"
done
JD="$T/demolish.json"; cp "$JX" "$JD"
"$P" mark "$JD" "$W1" demolish --keep --status Known --source made-up >/dev/null 2>&1
"$P" export supplier "$JD" "$T/dm.csv" >/dev/null 2>&1
for want in "Stud, 2x6=36|EA|9'-0\" wall; includes 18 EA on work existing to remain, 18 EA on work to demolish; includes 10 % waste" "Weather barrier=1|roll|900 SF roll; includes 0.22 roll on work existing to remain, 0.22 roll on work to demolish; includes 10 % waste; 0.44 roll worked out" "Lap siding=198|SF|all of it on work to demolish; includes 10 % waste" "Brick ties and flashing=180|SF|all of it on work existing to remain"; do
  name="${want%%=*}"; got="$(qun "$T/dm.csv" "$name")"
  check "y17b ($name)" "$([ "$got" = "${want#*=}" ] && echo yes || echo no)" "wall 1 then to demolish: $name: $got (by hand ${want#*=})"
done
# A row of nothing is not asked for: it is named under the list (call 464 D).
NONE="$(rows "$T/dm.csv" | grep -E '^Not in this list')"
check "y17b (Header)" "$([ "$(rows "$T/dm.csv" | grep -c "^Header|")" = 0 ] && [ "$(has "$NONE" "none on the job: Header; Sill, 2x6; Corner board")" = yes ] && [ "$(has "$NONE" "Not in this list")" = yes ] && echo yes || echo no)" "Header, 0 LF: no row; under the list: $NONE"
echo "== y18"
SM="$T/sample-marked.json"; cp "$SJ" "$SM"
"$P" mark "$SM" wall-0010 existing --keep --status Known --source made-up >/dev/null 2>&1
"$P" mark "$SM" wall-0011 demolish --keep --status Known --source made-up >/dev/null 2>&1
"$P" material "$SM" "Rug pad" SF >/dev/null 2>&1
for room in room-0039 room-0043; do
  "$P" line "$SM" "$room" "Rug pad" "floor_area" --cost-type material >/dev/null 2>&1
  "$P" set "$SM" "$room" made_of "Rug pad" --line "Rug pad" >/dev/null 2>&1
done
"$P" export supplier "$SM" "$T/sm.csv" >/dev/null 2>&1
LEFT="2 of its lines have no quantity and are not in this: living room, office"
for want in "Gypsum board=196|sheet|4x8, 1/2 in; $LEFT; includes 11.1719 sheet on work existing to remain, 9.3242 sheet on work to demolish; includes 10 % waste; 195.6434 sheet worked out" "Paint=29|gal|$LEFT; includes 1.625 gal on work existing to remain, 1.3563 gal on work to demolish; 28.4574 gal worked out" "Hardwood flooring=1219.29|SF|$LEFT; includes 5 % waste" "Base and trim=342.69|LF|$LEFT" "Rug pad=no quantity|SF|2 of its lines have no quantity: living room, office"; do
  name="${want%%=*}"; got="$(qun "$T/sm.csv" "$name")"
  sure="$(cell "$T/sm.csv" "$name" "How sure")"
  # Since contract 469Y a sheet whose thickness the job does not hold is Unknown; since contract 488F2 the starter says the board's, Assumed.
  case "$name" in "Rug pad") want_sure=Unknown ;; *) want_sure=Assumed ;; esac
  check "y18 ($name)" "$([ "$got" = "${want#*=}" ] && [ "$sure" = "$want_sure" ] && echo yes || echo no)" "$name: $got, $sure (by hand ${want#*=}, $want_sure)"
done
check "y18 (no empty brackets)" "$([ "$(grep -cF '()' "$T/sm.csv")" = 0 ] && echo yes || echo no)" "$(grep -cF '()' "$T/sm.csv") rows with empty brackets (by hand 0)"
echo "== y19"
# One material bought by the unit, ordered at so many SF to it to the exact amount, two lines of 600 SF and 250 SF: `stock <unit> <SF to the unit>`.
stock() {
  local J="$T/stock-$1.json"
  "$P" new "$J" "One made-up material (not a real job)" >/dev/null
  "$P" material "$J" "Stock" "$1" >/dev/null
  "$P" set "$J" Stock order "$2 SF/$1" "${A[@]}" >/dev/null
  "$P" line "$J" job-0001 "Stock, deck" "600 SF" --cost-type material "${A[@]}" >/dev/null
  "$P" line "$J" job-0001 "Stock, rail" "250 SF" --cost-type material "${A[@]}" >/dev/null
  "$P" set "$J" job-0001 made_of Stock --line "Stock, deck" >/dev/null
  "$P" set "$J" job-0001 made_of Stock --line "Stock, rail" >/dev/null
  "$P" export prices "$J" "$T/stock.csv" >/dev/null
  python3 -I - "$T/stock.csv" <<'PY3'
import csv, sys
rows = list(csv.reader(open(sys.argv[1])))
at = rows[0].index("Whole ones only")
for r in rows[1:]:
    r[at] = "no"
csv.writer(open(sys.argv[1], "w", newline=""), lineterminator="\n").writerows(rows)
PY3
  "$P" import prices "$J" "$T/stock.csv" >/dev/null 2>&1
  "$P" export supplier "$J" "$T/stock-$1.csv" >/dev/null 2>&1
  qun "$T/stock-$1.csv" Stock
}
for unit in gallon gallons pc pcs bx ctn carton cartons bdl bdls rl rls sht shts; do
  got="$(stock "$unit" 250)"
  # A counted thing has one word on the sheet, the EA (call 533).
  on="$unit"; case "$unit" in pc|pcs) on=EA ;; esac
  # How much is in one, first: it is ordered at 250 SF to the one (call 542).
  in_one=""; case "$unit" in bx) in_one="250 SF box; " ;; carton) in_one="250 SF carton; " ;; rl|rls) in_one="250 SF roll; " ;; esac
  check "y19 ($unit)" "$([ "$got" = "4|$on|${in_one}3.4 $on worked out" ] && echo yes || echo no)" "Stock by the $unit: $got (by hand 2.4 + 1 = 3.4, so 4|$on|${in_one}3.4 $on worked out)"
done
got="$(stock SQ 100)"
check "y19 (SQ)" "$([ "$got" = "8.5|SQ|" ] && echo yes || echo no)" "Stock by the SQ: $got (by hand 6 + 2.5 = 8.5, left as worked out)"
echo "== y20"
SAID_CSV="$("$P" export supplier "$SJ" "$T/c20.csv" 2>&1)"; SAID_BOOK="$("$P" export supplier "$SJ" "$T/c20.xlsx" 2>&1)"
NJ="$T/no-cost-type.json"; "$P" sample "$NJ" >/dev/null 2>&1
SAID_NONE="$("$P" export supplier "$NJ" "$T/n20.csv" 2>&1)"
check y20a "$([ "$(has "$SAID_CSV" ", 73 rows to quote")" = yes ] && [ "$(has "$SAID_BOOK" "; 73 rows to quote")" = yes ] && [ "$(has "$SAID_NONE" ", 0 rows to quote")" = yes ] && [ "$(has "$SAID_NONE" "under its headings")" = no ] && [ "$(has "$(rows "$T/n20.csv")" "Not in this list")" = yes ] && echo yes || echo no)" "the sample: $(sed "s|$T/||g" <<<"$SAID_CSV" | cut -c1-170); the workbook: $(sed "s|$T/||g" <<<"$SAID_BOOK" | cut -c1-170); a job of lines with no cost type: $(sed "s|$T/||g" <<<"$SAID_NONE" | cut -c1-170) (by hand 73, 73, 0)"
FMT="$(python3 -I - "$T/c20.xlsx" <<'PY4'
import sys, openpyxl
ws = openpyxl.load_workbook(sys.argv[1]).worksheets[0]
rows = list(ws.iter_rows())
head = next(i for i, r in enumerate(rows) if r[0].value == "What to quote")
for name in ("Paint", "Concrete", "Header"):
    c = next(r for r in rows[head + 1:] if r[0].value == name)[1]
    print(f"{name}={c.value}|{c.number_format}")
PY4
)"
check y20b "$([ "$FMT" = "$(printf 'Paint=33|#,##0\nConcrete=25|#,##0\nHeader=198.33|#,##0.00##')" ] && echo yes || echo no)" "the workbook's Quantity: $(tr '\n' ' ' <<<"$FMT")(by hand Paint=33|#,##0 Concrete=25|#,##0: ready-mix by the whole yard since contract 411D; a fraction as it was, Header=198.33|#,##0.00##)"

# ---- y21. The estimate says what buying whole adds; a line says its waste (call 411 point 5, call 421 point 4; contract 411B) ----
echo "== y21"
EST21="$("$P" estimate "$SJ" 2>&1)"
# The recap from its heading to the divisions: the new row is under the price, in no column of costs (call 424 point 2),
# with each material it is made of under it.
REC21="$(awk '/^THE RECAP/ {on=1; next} on && /^BY DIVISION/ {exit} on' <<<"$EST21")"
UNDER21="$(awk '/^  PRICE /{p=NR} /^  Bought whole /{b=NR} /^  Material /{m=NR} /^  Labor /{l=NR} END{print (p && b>p && l-m==2) ? "under the price" : "elsewhere"}' <<<"$REC21")"
MADE21="$(awk '/^  Bought whole /{on=1; next} on && / worked out$/ {print; next} on {exit}' <<<"$REC21")"
BW="$(grep -E '^  Bought whole ' <<<"$REC21")"
# The recap's columns: the name in 20, the figure in 14 (money.rs).
recap_row() { printf '  %-20s%14s   %s' "$1" "$2" "$3"; }
# Since call 464 (finishes on the faces): seven of the sixteen moved, the sheathing 5.35 -> 1.34, weather barrier 86.82 -> 79.45, board
# 11.32 -> 2.15, compound 4.21 -> 11.28, tape 1.05 -> 2.15, primer 3.70 -> 17.94, paint 43.80 -> 33.62 (582.83 -> 574.51); Material
# 125,222.09 -> 125,257.25, job cost 354,031.94 -> 353,959.81, overhead 35,403.19 -> 35,395.98, profit 31,154.81 -> 31,148.46,
# PRICE 420,589.94 -> 420,504.25 (demos/samplejob.md, call 464).
# Since contract 452B2 (the starter's waste): 574.51 -> 545.03 on 17 materials, the subfloor the new one; Material +1,034.02.
WANT21="$(recap_row "Bought whole" '~+$484.95' "17 materials sold whole; not in the price")"
check y21a "$([ "$BW" = "$WANT21" ] && [ "$UNDER21" = "under the price" ] && [ "$(grep -c . <<<"$MADE21")" = 17 ] && [ "$(sed -n 1p <<<"$MADE21")" = "$(recap_row "" '~+$28.50' "  Gravel base, 4 in: 15 CY, 14.25 worked out")" ] && [ "$(sed -n 2p <<<"$MADE21")" = "$(recap_row "" '~+$206.51' "  Vapor barrier: 1 roll, 0.3926 worked out")" ] && [ "$(sed -n 16p <<<"$MADE21")" = "$(recap_row "" '~+$42.79' "  Underlayment: 2 rolls, 1.5496 worked out")" ] && [ "$(job_cost "$EST21")" = '$355,347.19' ] && [ "$(has "$(grep -E '^  Material ' <<<"$EST21")" '$126,499.31')" = yes ] && [ "$(has "$(grep -E '^  PRICE ' <<<"$EST21")" '$422,152.46')" = yes ] && echo yes || echo no)" "\"$BW\" (by hand \"$WANT21\": gravel 28.50 + slab concrete 6.19 + vapor barrier 206.51 + wrap 34.90 + compound 11.26 + primer 17.91 + paint 33.55 + thinset 2.82 + grout 2.11 + underlayment 42.79 + wall sheathing 20.66 + subfloor 4.61 + board 1.99 + tape 2.15 + paper 5.12 + roof sheathing 13.57 + concrete 50.31; 545.03 before contract 488F2), $UNDER21, $(grep -c . <<<"$MADE21") materials under it (by hand 17, the gravel first at 28.50, the vapor barrier second at 206.51, the subfloor fourteenth at 4.61, the underlayment sixteenth at 42.79); job cost $(job_cost "$EST21") (by hand \$355,347.19: contract 488F2)"
"$P" export estimate "$SJ" "$T/e21.xlsx" >/dev/null 2>&1
"$P" export estimate "$SJ" "$T/e21.csv" >/dev/null 2>&1
BOOK21="$(python3 -I - "$T/e21.xlsx" <<'PY5'
import sys, openpyxl
ws = openpyxl.load_workbook(sys.argv[1])["Recap"]
rows = [[c.value for c in r] for r in ws.iter_rows()]
at = next(i for i, r in enumerate(rows) if r[0] == "Bought whole")
price = next(i for i, r in enumerate(rows) if r[0] == "Price")
print(f"{rows[at][1]}|{rows[at][4]}|{at - price}|{rows[at - 1][0]}")
PY5
)"
check y21a "$([ "$BOOK21" = '484.95|17 materials sold whole; not in the price; as written: Assumed|2|None' ] && [ "$(grep -c 'Bought whole' "$T/e21.csv")" = 0 ] && echo yes || echo no)" "the workbook's Recap: \"$BOOK21\" (by hand 484.95, the words, two rows after the Price with a blank row between); the CSV of lines holds no such row"
"$P" sixteen "$T/plain.json" >/dev/null 2>&1
PLAIN="$("$P" estimate "$T/plain.json" 2>&1)"
# The estimate was a725434ae45676b0 before contract 482E joined it: 482E adds its marks and the line saying what rests on them.
check y21b "$([ "$(sha256sum <<<"$PLAIN" | cut -c1-16)" = e40f1f5c4e8e8aff ] && [ "$(has "$PLAIN" "Bought whole")" = no ] && echo yes || echo no)" "the plain house's printed estimate (sha256 begins) $(sha256sum <<<"$PLAIN" | cut -c1-16), was 9cad1d90dcab7a82"
# y19's Stock, by the roll at 250 SF to it to the exact amount, lines of 600 and 250 SF: `stock21 <job>`.
stock21() {
  "$P" new "$1" "One made-up material (not a real job)" >/dev/null
  "$P" material "$1" "Stock" roll >/dev/null
  "$P" set "$1" Stock order "250 SF/roll exact" "${A[@]}" >/dev/null
  "$P" line "$1" job-0001 "Stock, deck" "600 SF" --cost-type material "${A[@]}" >/dev/null
  "$P" line "$1" job-0001 "Stock, rail" "250 SF" --cost-type material "${A[@]}" >/dev/null
  "$P" set "$1" job-0001 made_of Stock --line "Stock, deck" >/dev/null
  "$P" set "$1" job-0001 made_of Stock --line "Stock, rail" >/dev/null
}
J21="$T/stock21.json"; stock21 "$J21"
NOPRICE="$("$P" estimate "$J21" 2>&1 | grep -E '^  Bought whole ')"
"$P" set "$J21" Stock price 50 "${A[@]}" >/dev/null
PRICED="$("$P" estimate "$J21" 2>&1)"
"$P" material "$J21" "Wrap" roll >/dev/null
"$P" set "$J21" Wrap order "250 SF/roll exact" "${A[@]}" >/dev/null
"$P" line "$J21" job-0001 "Wrap, deck" "100 SF" --cost-type material "${A[@]}" >/dev/null
"$P" set "$J21" job-0001 made_of Wrap --line "Wrap, deck" >/dev/null
MIXED="$("$P" estimate "$J21" 2>&1)"
check y21c "$([ "$NOPRICE" = "$(recap_row "Bought whole" "Unknown" "? 1 material sold whole has a line with no price")" ] && [ "$(grep -E '^  Bought whole ' <<<"$PRICED")" = "$(recap_row "Bought whole" '~+$30.00' "1 material sold whole; not in the price")" ] && [ "$(grep -E '^  Bought whole ' <<<"$MIXED")" = "$(recap_row "Bought whole" '~+$30.00' "1 material sold whole; not in the price; 1 more has a line with no price")" ] && [ "$(has "$(grep -E '^  Material ' <<<"$MIXED")" '~$170.00')" = yes ] && echo yes || echo no)" "no price: \"$NOPRICE\"; at \$50: \"$(grep -E '^  Bought whole ' <<<"$PRICED")\"; with Wrap unpriced: \"$(grep -E '^  Bought whole ' <<<"$MIXED")\" (by hand \$170.00 x (4 / 3.4 - 1) = \$30.00); Material $(grep -E '^  Material ' <<<"$MIXED" | tr -s ' ')"
FLOOR="$(block "$EST21" "room-0039" "Hardwood flooring" | sed -n 2p)"
TILE="$(block "$EST21" "room-0041" "Tile flooring" | sed -n 2p)"
CSVN="$(python3 -I -c 'import csv,sys
for r in csv.reader(open(sys.argv[1])):
    if r[:2] == ["living room", "Hardwood flooring"]: print(r[8])' "$T/e21.csv")"
check y21d "$([ "$FLOOR" = '      made of "Hardwood flooring", includes 5% waste' ] && [ "$TILE" = '      made of "Tile flooring", includes 10% waste' ] && [ "$CSVN" = 'made of "Hardwood flooring"; includes 5 % waste' ] && echo yes || echo no)" "under the living room's floor: \"$FLOOR\"; the bath's tile: \"$TILE\"; the CSV's Note: \"$CSVN\""
for want in "Hardwood flooring=2053.69|SF|includes 5 % waste" "Tile flooring=176.02|SF|includes 10 % waste" "Gypsum board=222|sheet|4x8, 1/2 in; includes 10 % waste; 221.8599 sheet worked out" "Concrete=25|CY|includes 5 % waste; 24.6816 CY worked out" "Paint=33|gal|32.2707 gal worked out"; do
  name="${want%%=*}"; got="$(qun "$T/c20.csv" "$name")"
  check "y21d ($name)" "$([ "$got" = "${want#*=}" ] && echo yes || echo no)" "the yard's sheet: $name: $got (by hand ${want#*=})"
done
JW="$T/waste.json"; cp "$SJ" "$JW"
OVER="$("$P" set "$JW" room-0039 waste 60 --line "Hardwood flooring" "${A[@]}" 2>&1 | sed -n 1p)"
HALF="$("$P" set "$JW" room-0039 waste 50 --line "Hardwood flooring" "${A[@]}" 2>&1 | sed -n 1p)"
"$P" set "$JW" room-0039 waste 60 --line "Hardwood flooring" "${A[@]}" >/dev/null 2>&1
SIXTY="$(block "$("$P" estimate "$JW" 2>&1)" "room-0039" "Hardwood flooring" | sed -n 1p | grep -oE '[0-9.]+ SF')"
check y21e "$([ "$OVER" = 'set room-0039 waste = 60% (Assumed): over half again; check it' ] && [ "$HALF" = 'set room-0039 waste = 50% (Assumed)' ] && [ "$SIXTY" = '983.55 SF' ] && echo yes || echo no)" "\"$OVER\"; \"$HALF\"; the floor at 60 %: $SIXTY (by hand 614.7188 x 1.6 = 983.5501 SF, shown 983.55)"

# ---- y22. Sheets rounded once on the job; paper by the roll; ready-mix by the whole yard; a note said once (contract 411D) ----
echo "== y22"
LIVING="$(block "$EST21" "room-0039" "Ceiling board" | sed -n 1p | grep -oE '[0-9.]+ sheet')"
for want in "Gypsum board=222|sheet|4x8, 1/2 in; includes 10 % waste; 221.8599 sheet worked out" "Wall sheathing=87|sheet|4x8, 7/16 in; includes 5 % waste; 86.0346 sheet worked out" "Roof sheathing=49|sheet|4x8, 7/16 in; includes 10 % waste; 48.4248 sheet worked out" "Subfloor=38|sheet|4x8, 23/32 in; includes 5 % waste; 37.8738 sheet worked out"; do
  name="${want%%=*}"; got="$(qun "$T/c20.csv" "$name")"
  check "y22a ($name)" "$([ "$got" = "${want#*=}" ] && echo yes || echo no)" "the yard's sheet: $name: $got (by hand ${want#*=})"
done
check y22a "$([ "$LIVING" = "21.1310 sheet" ] && echo yes || echo no)" "the living room's ceiling board on the estimate: $LIVING (by hand 614.7188 x 1.10 / 32 = 21.1310 sheet; it read 22.00)"
PAPER="$(qun "$T/c20.csv" "Underlayment paper")"
check y22b "$([ "$PAPER" = "4|roll|500 SF roll; 3.9117 roll worked out" ] && [ "$(cell "$T/c20.csv" "Underlayment paper" "How sure")" = Assumed ] && echo yes || echo no)" "Underlayment paper: $PAPER, $(cell "$T/c20.csv" "Underlayment paper" "How sure") (by hand the seven lines at four places, 3.9117 roll, 4 to buy, Assumed)"
for want in "Concrete=25|CY|includes 5 % waste; 24.6816 CY worked out" "Gravel base, 4 in=15|CY|14.25 CY worked out" "Concrete, 4 in slab=15|CY|includes 5 % waste; 14.9625 CY worked out" "Header=198.33|LF|2x10, 8 ft; 52 cuts from 8 ft, the longest 5'-3\"" "Hardwood flooring=2053.69|SF|includes 5 % waste" "Board screws=17.43|lb|"; do
  name="${want%%=*}"; got="$(qun "$T/c20.csv" "$name")"
  check "y22c ($name)" "$([ "$got" = "${want#*=}" ] && echo yes || echo no)" "the yard's sheet: $name: $got (by hand ${want#*=})"
done
for want in "Joint tape=10|roll|250 ft roll; 9.5518 roll worked out" "Joint compound=14|pail|4.5 gal pail; 13.4822 pail worked out"; do
  name="${want%%=*}"; got="$(qun "$T/c20.csv" "$name")"
  check "y22f ($name)" "$([ "$got" = "${want#*=}" ] && echo yes || echo no)" "the yard's sheet: $name: $got (by hand ${want#*=}: 6,454.11 SF of board at 0.00148 roll/SF and 0.002088889 pail/SF, the lines at four places)"
done
TAPE10="$(block "$EST21" "wall-0010" "Joint tape" | sed -n 1p | grep -oE '[0-9.]+ roll')"
check y22f "$([ "$TAPE10" = "0.4810 roll" ] && echo yes || echo no)" "the south wall's tape on the estimate: $TAPE10 (by hand 324.99 x 0.00148 = 0.4810 roll)"
R22="$(grep -E '^  (Material|Job cost|Overhead|Profit|PRICE|Bought whole) ' <<<"$EST21")"
check y22d "$([ "$(all "$R22" '~$126,499.31   475 lines' '~$355,347.19' '~$35,534.72' '~$31,270.55' '~$422,152.46')" = yes ] && [ "$(grep -E '^  Bought whole ' <<<"$EST21")" = "$(recap_row "Bought whole" '~+$484.95' "17 materials sold whole; not in the price")" ] && [ "$(grep -c . <<<"$SQBODY")" = 73 ] && echo yes || echo no)" "the recap: $(tr -s ' ' <<<"$R22" | tr '\n' ';') (by hand Material \$126,499.31, job cost \$355,347.19, overhead \$35,534.72, profit \$31,270.55, PRICE \$422,152.46, Bought whole ~+\$484.95 on 17, contract 488F2); $(grep -c . <<<"$SQBODY") rows to quote (73)"
RAFTER="$(cell "$T/c20.csv" "Rafter, 2x8" Note)"; BOLT="$(cell "$T/c20.csv" "Anchor bolt, 1/2 in, with nut and washer" Note)"; JOIST="$(cell "$T/c20.csv" "Joist, 2x10" Note)"
check y22e "$([ "$RAFTER" = "8 ft" ] && [ -z "$BOLT" ] && [ "$JOIST" = "over 20 ft: ask the yard; longest 28'-6\"" ] && echo yes || echo no)" "Rafter: \"$RAFTER\"; Anchor bolt: \"$BOLT\"; Joist: \"$JOIST\""
WRAP="$(python3 -I -c 'import sys, openpyxl
ws = openpyxl.load_workbook(sys.argv[1]).worksheets[0]
head = next(r for r in range(1, ws.max_row + 1) if ws.cell(r, 1).value == "What to quote")
col = [c.value for c in ws[head]].index("Note") + 1
cells = [ws.cell(r, col) for r in range(head + 1, ws.max_row + 1) if ws.cell(r, col).value]
print("%d of %d" % (sum(1 for c in cells if c.alignment.wrap_text), len(cells)))' "$T/c20.xlsx" 2>&1)"
check y22e "$(awk '{exit !($1 == $3 && $1 > 0)}' <<<"$WRAP" && echo yes || echo no)" "the workbook's Note cells set to wrap: $WRAP"

# ---- y23. The slab's yards exact on the line; a roof plane's sheathing takes its waste (contract 410D points 5 and 6) ----
echo "== y23"
SG="$(block "$EST21" "floor-0009" "Gravel base, 4 in" | sed -n 1p | tr -s ' ')"; SC="$(block "$EST21" "floor-0009" "Concrete, 4 in slab" | sed -n 1p | tr -s ' ')"
check y23a "$([ "$(all "$SG" "14.25 CY" '$541.50')" = yes ] && [ "$(all "$SC" "14.9625 CY" '$2,468.81')" = yes ] && echo yes || echo no)" "the slab's gravel: \"$SG\"; its concrete: \"$SC\" (by hand 1,154.25 / 81 = 14.25 CY, \$541.50 at \$38; 1,154.25 x 1.05 / 81 = 14.9625 CY, \$2,468.81 at \$165)"
P1="$(block "$EST21" "plane-0073" "Roof sheathing")"; P2="$(block "$EST21" "plane-0074" "Roof sheathing")"
check y23b "$([ "$(all "$(sed -n 1p <<<"$P1")" "15.5651 sheets" '~$367.34')" = yes ] && [ "$(all "$(sed -n 1p <<<"$P2")" "8.6473 sheets" '~$204.08')" = yes ] && [ "$(has "$P1" "includes 10% waste")" = yes ] && echo yes || echo no)" "plane 1: \"$(sed -n 1p <<<"$P1" | tr -s ' ')\", \"$(sed -n 2p <<<"$P1" | tr -s ' ')\"; plane 2: \"$(sed -n 1p <<<"$P2" | tr -s ' ')\" (by hand 452.8038 x 1.10 / 32 = 15.5651 sheet ~\$367.34; 251.5576 x 1.10 / 32 = 8.6473 sheet ~\$204.08; includes 10 % waste)"

# ---- y24 to y31. The yard's rows and the subs' by size (contract 469Y); read by demos/yard.py ----
echo "== y24 to y31"
B="$T/by-size"; mkdir "$B"; JB="$B/small.json"; KB=(--status Known --source "made-up plan"); AB=(--status Assumed --source "made-up plan")
{
  "$P" new "$JB" "Made-up small house (not a real job)"
  "$P" import assemblies "$JB" starter
} >/dev/null 2>&1
new_type() { first "$("$P" type "$JB" "$@")"; }
new_wall() { first "$("$P" wall "$JB" "$1" "$WT" --points "$2" --height "$3" "${KB[@]}")"; }
new_line() { "$P" line "$JB" "$1" "$2" "$3" --cost-type "$4" --division "$5" "${@:6}" >/dev/null; }
L1="$(first "$("$P" level "$JB" "First floor" --elevation "0 ft" --height "9 ft" "${KB[@]}")")"
L2="$(first "$("$P" level "$JB" "Second floor" --elevation "10 ft" --height "8 ft" "${KB[@]}")")"
WT="$(new_type wall "Wall, 6 in" --thickness "6 in" "${KB[@]}")"
WALL1="$(new_wall "$L1" "0,0 20,0" "9 ft")"; WALL2="$(new_wall "$L2" "0,0 12,0" "8 ft")"; WALL3="$(new_wall "$L1" "0,30 44,30" "9 ft")"
for w in "$WALL1" "$WALL2"; do "$P" apply "$JB" "$w" "Exterior wall, 2x6, lap siding" --source made-up >/dev/null 2>&1; done
new_line "$WALL1" "Base and trim" "20 LF" subcontract 6 "${KB[@]}"; new_line "$WALL1" "Sill plate, treated, 2x6" plan_length material 6
new_line "$WALL3" "Wall framing, 2x6 at 16 in" net_area subcontract 6
new_line "$WALL3" "Headers, two 2x10" "2 * header_length" material 6
CASEMENT="$(new_type window Casement --width "3 ft" --height "5 ft" "${KB[@]}")"; PICTURE="$(new_type window Picture --width "8 ft" --height "4 ft" "${AB[@]}")"
HALL="$(new_type door "Hall door" --width "3 ft" --height "6 ft 8 in" "${KB[@]}")"; CLOSET="$(new_type door "Closet door" --width "2 ft 8 in" --height "6 ft 8 in" "${KB[@]}")"
POCKET="$(new_type door "Pocket door" --width "2 ft 8 in" --height "6 ft 8 in" --operation pocket "${KB[@]}")"
new_opening() { local at; at="$(first "$("$P" "$1" "$JB" "$WALL3" "$2" --offset "$3" --sill "$4" "${@:6}")")"; new_line "$at" "$5" 1 material 8 --status Known --source "made-up count"; }
new_opening window "$CASEMENT" "2 ft" "2 ft" "Window unit" "${KB[@]}"; new_opening window "$CASEMENT" "7 ft" "2 ft" "Window unit" "${KB[@]}"
new_opening window "$CASEMENT" "12 ft" "2 ft" "Window unit" "${AB[@]}"; new_opening window "$PICTURE" "19 ft" "2 ft" "Window unit" "${KB[@]}"
new_opening door "$HALL" "27 ft" "0 ft" "Interior door, prehung" --hinge first --swing left "${KB[@]}"
new_opening door "$CLOSET" "32 ft" "0 ft" "Interior door, prehung" "${KB[@]}"; new_opening door "$POCKET" "38 ft" "0 ft" "Interior door, prehung" "${KB[@]}"
FT="$(new_type floor "Floor, 12 in" --thickness "12 in" "${KB[@]}")"
FLOOR="$(first "$("$P" floor "$JB" "$L2" "$FT" --points "0,0 20,0 20,12 9,12 9,18 0,18" "${KB[@]}")")"
FLOOR2="$(first "$("$P" floor "$JB" "$L2" "$FT" --points "0,60 30,60 30,82 0,82" "${KB[@]}")")"
for f in "$FLOOR" "$FLOOR2"; do "$P" apply "$JB" "$f" "Framed floor" --source made-up >/dev/null 2>&1; done
new_line "$FLOOR" "Plywood underlayment, 23/32 in" plan_area material 6
"$P" set "$JB" "$FLOOR" order "32 SF/sheet" --line "Plywood underlayment, 23/32 in" --status Known --source "a 4 ft by 8 ft sheet" >/dev/null
"$P" roof "$JB" "Roof" --points "0,40 24,40 24,56 0,56" --pitch 6:12 --eave-height "8 ft" "${KB[@]}" >/dev/null
"$P" apply "$JB" roofs "Asphalt shingle roof, whole roof" --source made-up >/dev/null; "$P" apply "$JB" hips "Hip, rafter and cap" --source made-up >/dev/null
COPPER="$(new_type pipe "Copper, type L" --round "3/4 in" "${KB[@]}")"; DRAIN="$(new_type pipe "PVC drain" --round "3 in" "${KB[@]}")"
ROUND="$(new_type duct "Round duct, 6 in" --round "6 in" "${KB[@]}")"; TRUNK="$(new_type duct Trunk --width "12 in" --depth "8 in" "${KB[@]}")"
new_run() { local at; at="$(first "$("$P" run "$JB" "$1" "$2" "$3" --points "$4" --height "$5" "${KB[@]}")")"; new_line "$at" "$6" true_length subcontract 15; }
new_run "$L1" pipe "$COPPER" "2,2 12,2" "8 ft" "Piping, installed"; new_run "$L1" pipe "$COPPER" "2,4 10,4" "8 ft" "Piping, installed"
new_run "$L2" pipe "$COPPER" "2,2 14,2" "7 ft" "Piping, installed"; new_run "$L1" pipe "$DRAIN" "2,6 8,6" "7 ft" "Piping, installed"
new_run "$L1" duct "$ROUND" "2,8 12,8" "8 ft" "Ductwork, installed"; new_run "$L2" duct "$ROUND" "2,8 16,8" "7 ft" "Ductwork, installed"
new_run "$L1" duct "$TRUNK" "0,12 20,12" "7 ft" "Ductwork, installed"
"$P" sixteen "$B/sample.json" >/dev/null; "$P" sixteen "$B/assembled.json" --assembled >/dev/null
# The three jobs' sheets, side by side.
for j in small sample assembled; do
  (
    "$P" export estimate "$B/$j.json" "$B/$j-est.csv"
    for x in csv xlsx; do "$P" export supplier "$B/$j.json" "$B/$j-yard.$x"; for d in 6 15; do "$P" export subcontractor "$B/$j.json" "$B/$j-sub$d.$x" --division $d; done; done
    "$P" export page "$B/$j.json" "$B/$j-yard.html" --for supplier
    for d in 6 15; do "$P" export page "$B/$j.json" "$B/$j-sub$d.html" --for subcontractor --division $d; done
  ) >/dev/null 2>&1 &
done
wait
SAID="$(python3 -I demos/yard.py "$B" 2>&1)" || true
echo "$SAID"
FAILS=$((FAILS + $(grep -c '^FAIL' <<<"$SAID" || true)))
[ "$(grep -c '^PASS\|^FAIL' <<<"$SAID")" = 51 ] || fail "y24 to y30" "the reading stopped short: $(tail -n 1 <<<"$SAID")"
# The job's own price written on every row of the sheet and brought in: the money is as it was, to the cent.
python3 -I - "$B/assembled-est.csv" "$B/assembled-yard.csv" "$B/filled.csv" <<'PY'
import csv, re, sys
est = list(csv.reader(open(sys.argv[1], encoding="utf-8-sig")))
held = {}
for r in est[1:]:
    if len(r) < 9 or r[2] != "Material" or not r[5]: continue
    made = re.search(r'made of "((?:[^"\\]|\\.)*)"', r[8])
    held.setdefault(made[1] if made else r[1], set()).add(r[5])
# What is held at two prices is left empty: one row's price would not say whose it is.
price = {what: each.pop() for what, each in held.items() if len(each) == 1}
sheet = list(csv.reader(open(sys.argv[2], encoding="utf-8-sig")))
head = next(i for i, r in enumerate(sheet) if r[0] == "What to quote")
for r in sheet[head + 1:]:
    if len(r) == 6 and price.get(r[0]): r[5] = price[r[0]]
csv.writer(open(sys.argv[3], "w", newline=""), lineterminator="\n").writerows(sheet)
PY
WAS="$(job_cost "$("$P" estimate "$B/assembled.json")")"
OUT="$("$P" import prices "$B/assembled.json" "$B/filled.csv" --status Known --source "the same prices (made up)" 2>&1)"; RC=$?
IS="$(job_cost "$("$P" estimate "$B/assembled.json")")"
check y31 "$([ $RC = 0 ] && [ -n "$WAS" ] && [ "$WAS" = "$IS" ] && [ "$(has "$OUT" "neither was used")" = no ] && echo yes || echo no)" "the job's own price on every row, brought in: exit $RC; job cost $WAS before, $IS after"

# ---- y32 to y38. A yard prices each size, and the job hears it (contract 469Y2) ----
echo "== y32 to y38"
YH=(--status Assumed --source "Tinners Yard (made up)")
# Cells typed on the sheet, by the name and the size its Note begins with: `at_size <in.csv> <out.csv> "name|size|column=text" ...`.
at_size() { python3 -I - "$@" <<'PY'
import csv, sys
src, dst, *cells = sys.argv[1:]
rows = list(csv.reader(open(src, encoding="utf-8-sig")))
head = next(i for i, r in enumerate(rows) if r and r[0] == "What to quote")
for c in cells:
    where, text = c.split("=", 1)
    name, size, column = where.split("|")
    hit = [r for r in rows[head + 1:] if len(r) > 5 and r[0] == name and r[4].split(";")[0] == size]
    assert hit, "no row of " + where
    for r in hit: r[rows[head].index(column)] = text
csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(rows)
PY
}
# A sheet brought into a fresh copy of a job: `sizes_in <job> <sheet> [flags]`; the reply in $OUT, its exit in $RC, the job in $JN.
sizes_in() { JN="$B/new.json"; cp "$1" "$JN"; OUT="$("$P" import prices "$JN" "$2" "${@:3}" 2>&1)"; RC=$?; }
once() { [ "$(grep -cF -- "$2" <<<"$1")" = 1 ] && echo yes || echo no; }
S8="Stud, 2x6|8'-0\" wall"; S9="Stud, 2x6|9'-0\" wall"; S10="Stud, 2x6|10'-0\" wall"
stud_dollars() { "$P" export estimate "$1" "$B/new.csv" >/dev/null 2>&1; python3 -I -c 'import csv, sys
print("+".join(sorted((r[6] for r in csv.reader(open(sys.argv[1], encoding="utf-8-sig")) if len(r) > 8 and "made of \"Stud, 2x6\"" in r[8]), key=lambda x: float(x or 0))))' "$B/new.csv"; }

at_size "$B/small-yard.csv" "$B/two.csv" "$S8|Unit price=6.85" "$S9|Unit price=7.14"
sizes_in "$JB" "$B/two.csv" "${YH[@]}"
LINES="$(stud_dollars "$JN")"; COST="$(job_cost "$("$P" estimate "$JN" 2>&1)")"
"$P" export prices "$JN" "$B/list.csv" >/dev/null 2>&1; HELD="$(rows "$B/list.csv" | grep -F 'Stud, 2x6|' || true)"
# Each size at its own price, and no average stored (call 533).
check y32 "$([ $RC = 0 ] && [ "$(once "$OUT" "    Stud, 2x6: 2 prices by size: 8'-0\" wall \$6.85, 9'-0\" wall \$7.14")" = yes ] && [ "$(all "$OUT" "  set: 2" "  not used: 0")" = yes ] && [ "$LINES" = "75.35+128.52" ] && [ "$COST" = '$203.87' ] && [ "$(all "$HELD" "Stud, 2x6|EA|6.85|" "Stud, 2x6|EA|7.14|" "|8'-0\" wall" "|9'-0\" wall")" = yes ] && [ "$(has "$HELD" "7.03")" = no ] && echo yes || echo no)" "exit $RC; $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' ' | tr '\n' ';') the lines $LINES, job cost $COST (by hand 11 x 6.85 = 75.35 and 18 x 7.14 = 128.52, 203.87); held: $HELD"

at_size "$B/assembled-yard.csv" "$B/three.csv" "$S8|Unit price=6.85" "$S9|Unit price=7.60" "$S10|Unit price=8.45"
sizes_in "$B/assembled.json" "$B/three.csv" "${YH[@]}"; COST="$(job_cost "$("$P" estimate "$JN" 2>&1)")"
check y33a "$([ $RC = 0 ] && [ "$(once "$OUT" "    Stud, 2x6: 3 prices by size: 8'-0\" wall \$6.85, 9'-0\" wall \$7.60, 10'-0\" wall \$8.45")" = yes ] && [ "$COST" = '$355,787.84' ] && echo yes || echo no)" "exit $RC; $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' '); job cost $COST (by hand 68.50 + 1,482.00 + 1,554.80 = 3,105.30; 355,347.19 + 3,105.30 - 2,664.65 = 355,787.84)"
sizes_in "$B/assembled.json" "$B/three.csv" --supplier "Tinners Yard (made up)" --status Assumed --source "made-up quote"; COST="$(job_cost "$("$P" estimate "$JN" 2>&1)")"
"$P" export prices "$JN" "$B/list.csv" >/dev/null 2>&1; HELD="$(rows "$B/list.csv" | grep -F 'Stud, 2x6|' | grep -F 'Tinners' || true)"
check y33b "$([ $RC = 0 ] && [ "$(once "$OUT" "    Stud, 2x6 from Tinners Yard (made up): 3 prices by size: 8'-0\" wall \$6.85, 9'-0\" wall \$7.60, 10'-0\" wall \$8.45")" = yes ] && [ "$COST" = '$355,347.19' ] && [ "$(all "$HELD" "Stud, 2x6|EA|6.85|Tinners Yard (made up)|Assumed|" "Stud, 2x6|EA|7.6|Tinners Yard (made up)|Assumed|" "Stud, 2x6|EA|8.45|Tinners Yard (made up)|Assumed|")" = yes ] && echo yes || echo no)" "as the yard's quote: exit $RC; job cost $COST (by hand as it was); held: $HELD"

at_size "$B/small-yard.csv" "$B/blank.csv" "$S8|Unit price=6.85"
sizes_in "$JB" "$B/blank.csv" "${YH[@]}"; LINES="$(stud_dollars "$JN")"
check y34 "$([ $RC = 0 ] && [ "$(once "$OUT" "    Stud, 2x6: 1 price by size: 8'-0\" wall \$6.85; no price for 9'-0\" wall")" = yes ] && [ "$(all "$OUT" "  set: 1" "  not used: 0")" = yes ] && [ "$LINES" = "+75.35" ] && echo yes || echo no)" "exit $RC; $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' '); the lines' dollars \"$LINES\" (by hand 11 x 6.85 = 75.35 on the 8 ft wall and none on the 9 ft)"

at_size "$B/small-yard.csv" "$B/one.csv" "$S8|Unit price=7.00" "$S9|Unit price=7.00"
sizes_in "$JB" "$B/one.csv" "${YH[@]}"; COST="$(job_cost "$("$P" estimate "$JN" 2>&1)")"
check y35 "$([ $RC = 0 ] && [ "$(once "$OUT" "    Stud, 2x6:")" = yes ] && [ "$(all "$OUT" "    Stud, 2x6: \$7.00/EA" "  set: 2" "  the same as the job already has: 0" "  not used: 0")" = yes ] && [ "$COST" = '$203.00' ] && echo yes || echo no)" "exit $RC; $(grep -E 'Stud, 2x6|set: |the same' <<<"$OUT" | tr -s ' ' | tr '\n' ';') job cost $COST (by hand 29 x 7.00 = 203.00)"

at_size "$B/two.csv" "$B/twelve.csv" "$S8|Quantity=12"
sizes_in "$JB" "$B/twelve.csv" "${YH[@]}"; COST="$(job_cost "$("$P" estimate "$JN" 2>&1)")"
check y36 "$([ $RC = 0 ] && [ "$(once "$OUT" "  NOTE: Stud, 2x6, 8'-0\" wall: asked 11, quoted on 12 EA: the quantity is the job's; the price is taken")" = yes ] && [ "$(once "$OUT" "quoted on")" = yes ] && [ "$(has "$OUT" "2 prices by size: 8'-0\" wall \$6.85, 9'-0\" wall \$7.14")" = yes ] && [ "$COST" = '$203.87' ] && echo yes || echo no)" "exit $RC; $(grep -F 'quoted on' <<<"$OUT" | tr -s ' '); job cost $COST (by hand 203.87, by the job's 11)"

cp "$JB" "$B/taller.json"; "$P" measure "$B/taller.json" "$WALL2" height "10 ft" --source made-up >/dev/null 2>&1
sizes_in "$B/taller.json" "$B/two.csv" "${YH[@]}"
check y37 "$([ $RC = 0 ] && [ "$(once "$OUT" "Stud, 2x6, 8'-0\" wall: the job has none of that size")" = yes ] && [ "$(once "$OUT" "    Stud, 2x6: 1 price by size: 9'-0\" wall \$7.14; no price for 10'-0\" wall")" = yes ] && [ "$(has "$OUT" "  set: 1")" = yes ] && echo yes || echo no)" "exit $RC; $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"

# The sheet as it went out before the rows were by size: one row a material, and a window's or a door's size in its old words.
python3 -I - "$B/small-yard.csv" "$B/before.csv" <<'PY'
import csv, sys
rows, out, had = list(csv.reader(open(sys.argv[1], encoding="utf-8-sig"))), [], {}
price = {"3' 0\" × 5' 0\"": "300", "8' 0\" × 4' 0\"": "420", "3' 0\" × 6' 8\"": "310", "2' 8\" × 6' 8\"": "240"}
for r in rows:
    if len(r) > 5 and r[0] in ("Stud, 2x6", "Window unit", "Interior door, prehung"):
        if r[0] == "Stud, 2x6": note, at = "includes 10 % waste", "7.00"
        else:
            note = r[4].split(";")[0].split(",")[0].replace("'-", "' ").replace(" x ", " × "); at = price[note]
        if (r[0], note) in had:
            first = had[r[0], note]; first[1] = "%g" % (float(first[1]) + float(r[1])); continue
        r[4], r[5] = note, at; had[r[0], note] = r
    out.append(r)
csv.writer(open(sys.argv[2], "w", newline=""), lineterminator="\n").writerows(out)
PY
SENT="$(rows "$B/before.csv" | grep -E '^(Stud, 2x6|Window unit|Interior door, prehung)\|' | cut -d'|' -f2 | tr '\n' ' ')"
sizes_in "$JB" "$B/before.csv" "${YH[@]}"; COST="$(job_cost "$("$P" estimate "$JN" 2>&1)")"
check y38 "$([ $RC = 0 ] && [ "$SENT" = "29 3 1 1 2 " ] && [ "$(all "$OUT" "Stud, 2x6: its row says no size; the job asks 8'-0\" wall and 9'-0\" wall" "  set: 4" "  not used: 1")" = yes ] && [ "$(has "$OUT" "quoted on")" = no ] && [ "$COST" = '$2,110.00' ] && echo yes || echo no)" "rows of $SENT; exit $RC; $(grep -E 'set: |not used: |none of that size' <<<"$OUT" | tr -s ' ' | tr '\n' ';') job cost $COST (by hand 900 + 420 + 310 + 480 = 2,110.00, and the studs not used: no size)"

# ---- y39 to y44. What two judges found at the yard's counter (contract 469Y2, added) ----
echo "== y39 to y44"
AY="$B/assembled-yard.csv"; NY=(--supplier "North Yard" --status Assumed --source "made-up quote")
quote_of() { "$P" export prices "$JN" "$B/list.csv" >/dev/null 2>&1; rows "$B/list.csv" | grep -F "$1|" | grep -F "North Yard" || true; }
at_size "$AY" "$B/one.csv" "$S8|Unit price=9"
sizes_in "$B/assembled.json" "$B/one.csv" "${NY[@]}"; HELD="$(quote_of "Stud, 2x6")"
check y39 "$([ $RC = 0 ] && [ "$(once "$OUT" "    Stud, 2x6 from North Yard: 1 price by size: 8'-0\" wall \$9.00; no price for 9'-0\" wall and 10'-0\" wall")" = yes ] && [ "$(has "$OUT" "  set: 1")" = yes ] && [ "$(has "$OUT" "earlier price")" = no ] && [ "$(once "$HELD" "Stud, 2x6|EA|9|North Yard|Assumed|")" = yes ] && [ "$(grep -c . <<<"$HELD")" = 1 ] && echo yes || echo no)" "exit $RC; $(grep -E 'Stud, 2x6|set: |earlier' <<<"$OUT" | tr -s ' ' | tr '\n' ';') North Yard's quote on the studs: \"$HELD\" (by hand the one size it priced, at \$9.00)"

R="$(rows "$AY" | grep -E '^(Header|Ridge board, 2x10)\|')"
check y40 "$([ "$(all "$R" "Header|198.33|LF|Assumed|2x10, 8 ft; 52 cuts from 8 ft, the longest 5'-3\"" "Ridge board, 2x10|12|LF|Known|12 ft; 1 piece")" = yes ] && echo yes || echo no)" "$(tr '\n' ';' <<<"$R") (by hand 2 x (92.6667 + 6.5) = 198.33; 2 x 26 = 52)"

R="$(rows "$AY" | grep -E 'to verify on site|hand not said')"; NOTES="$(rows "$AY" | grep -cE 'say which way|less 6.3 ft|a count is whole|not in this count' || true)"
check y41 "$([ "$(grep -c '|Assumed|' <<<"$R")" = 5 ] && [ "$(grep -c . <<<"$R")" = 5 ] && [ "$NOTES" = 0 ] && echo yes || echo no)" "$(grep -c '|Assumed|' <<<"$R") of $(grep -c . <<<"$R") rows to verify read Assumed (by hand 5 of 5); $NOTES rows with a working note (by hand 0)"

W="Window unit"
at_size "$AY" "$B/windows.csv" "$W|5'-0\" x 5'-0\"|Unit price=1200" "$W|4'-0\" x 5'-0\"|Unit price=1000" "$W|3'-0\" x 4'-0\"|Unit price=800" "$W|4'-0\" x 4'-0\"|Unit price=900" "$W|4'-0\" x 3'-6\"|Unit price=850" "$W|5'-0\" x 4'-6\"|Unit price=1150"
sizes_in "$B/assembled.json" "$B/windows.csv" "${NY[@]}"; COST="$(job_cost "$("$P" estimate "$JN" 2>&1)")"; HELD="$(quote_of "Window unit")"
check y42 "$([ $RC = 0 ] && [ "$(once "$OUT" "    Window unit from North Yard: 6 prices by size: 3'-0\" x 4'-0\" \$800.00, 4'-0\" x 3'-6\" \$850.00, 4'-0\" x 4'-0\" \$900.00, 4'-0\" x 5'-0\" \$1,000.00, 5'-0\" x 4'-6\" \$1,150.00, 5'-0\" x 5'-0\" \$1,200.00")" = yes ] && [ "$(has "$OUT" "  not used: 0")" = yes ] && [ "$(grep -cF "Window unit|EA|" <<<"$HELD")" = 6 ] && [ "$(all "$HELD" "Window unit|EA|800|North Yard|Assumed|" "Window unit|EA|1200|North Yard|Assumed|")" = yes ] && [ "$COST" = '$355,347.19' ] && echo yes || echo no)" "exit $RC; $(grep -E 'Window unit|not used: ' <<<"$OUT" | tr -s ' ' | tr '\n' ';') job cost $COST; held: $HELD (by hand six prices, each at its size; the job cost as it was)"

Q="$(for n in "Hardwood flooring" "Board screws" "Bar, #4" "Lap siding"; do rows "$AY" | grep -F "$n|" | cut -d'|' -f2; done | tr '\n' ' ')"
LONG="$(rows "$AY" | cut -d'|' -f2 | grep -cE '^[0-9]+\.[0-9]{3,}$' || true)"
check y43 "$([ "$Q" = "2053.69 17.43 510.35 2085.05 " ] && [ "$LONG" = 0 ] && echo yes || echo no)" "$Q(by hand 2053.6852, 17.4251, 510.352 and 2085.05 to two places); $LONG rows with more (by hand 0)"

at_size "$AY" "$B/slip.csv" "$S8|Unit price=68.50" "$S9|Unit price=7.60" "$S10|Unit price=8.45"
sizes_in "$B/assembled.json" "$B/slip.csv" "${YH[@]}"
check y44 "$([ $RC = 0 ] && [ "$(once "$OUT" "    Stud, 2x6: 3 prices by size: 8'-0\" wall \$68.50, 9'-0\" wall \$7.60, 10'-0\" wall \$8.45")" = yes ] && [ "$(once "$OUT" "Stud, 2x6, 8'-0\" wall at \$68.50/EA is over 3 times 9'-0\" wall at \$7.60/EA: was a row's total typed?")" = yes ] && echo yes || echo no)" "exit $RC; $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' ' | tr '\n' ';') (by hand 68.50 is over 3 x 7.60 = 22.80)"

# ---- y6. Nothing else moved ----
echo "== y6"
KIND="$("$P" kind "$T/back.csv" 2>&1)"
"$P" sixteen "$T/h.json" >/dev/null 2>&1
SUM="$(sha256sum "$T/h.json" | cut -c1-16)"
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
check y6 "$([ "$(has "$KIND" "back.csv: a price list")" = yes ] && [ "$SUM" = ea720735ebadb007 ] && echo yes || echo no)" "$(one "$KIND" | sed "s|$T/||"); the sample whole house (sha256 begins) $SUM, was ea720735ebadb007"

echo
if [ $FAILS = 0 ]; then echo "yard: every point passes"; else echo "yard: $FAILS points fail"; exit 1; fi
