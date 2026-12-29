#!/usr/bin/env bash
# The yard's own sheet, filled in, prices every row (call 542, contract 542S; the figures by hand are in demos/sheetback.md,
# written before it was built). Run from the root:  demos/sheetback.sh
# BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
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
job_cost() { grep -E '^  Job cost ' <<<"$1" | grep -oE '\$[0-9,]+\.[0-9]{2}' | sed -n 1p; }
total() { sed -n '/^SUPPLIERS, SIDE BY SIDE/,$p' <<<"$1" | grep -E '^  total ' | sed -n 1p | grep -oE '\$[0-9,]+\.[0-9]{2}' | tr '\n' ' '; }
bring() { "$P" import prices "$1" "$2" --supplier "$3" "${Q[@]}" 2>&1; }
# The sheet filled in: `fill <in.csv> <out.csv or .xlsx> [name|size|price ...]`; a name of * is every row, and a later word is over an earlier.
fill() { python3 -I - "$@" <<'PY'
import csv, sys, openpyxl
src, dst, *what = sys.argv[1:]
rows = list(csv.reader(open(src)))
at = next(i for i, r in enumerate(rows) if r and r[0] == "What to quote")
for r in rows[at + 1:]:
    if len(r) < 5:
        continue
    r.extend([""] * (6 - len(r)))
    for w in what:
        name, size, price = w.split("|")
        if name in ("*", r[0]) and (not size or r[4].split(";")[0] == size):
            r[5] = price
if dst.endswith(".csv"):
    csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(rows)
else:
    book = openpyxl.Workbook()
    for r in rows:
        book.active.append([float(c) if c.replace(".", "", 1).isdigit() else (c or None) for c in r])
    book.save(dst)
PY
}
# A workbook of tabs: `book <out.xlsx> name=<csv text> ...`
book() { python3 -I - "$@" <<'PY'
import csv, io, sys, openpyxl
out, *tabs = sys.argv[1:]
b = openpyxl.Workbook(); b.remove(b.active)
for t in tabs:
    name, text = t.split("=", 1)
    s = b.create_sheet(name)
    for r in csv.reader(io.StringIO(text)):
        s.append(r)
b.save(out)
PY
}

"$P" sixteen "$T/a.json" --assembled >/dev/null & MADE=$!
"$P" sixteen "$T/h.json" >/dev/null
"$P" export supplier "$T/h.json" "$T/h.csv" >/dev/null 2>&1

echo "== b1"
fill "$T/h.csv" "$T/h10.csv" "*||10"
cp "$T/h.json" "$T/y.json"; WAS="$(job_cost "$("$P" estimate "$T/h.json")")"
OUT="$(bring "$T/y.json" "$T/h10.csv" Y)"; EST="$("$P" estimate "$T/y.json")"
check b1a "$(all "$OUT" "42 rows read, 42 set" "  not used: 0" "4'-0\" x 5'-0\": \$10.00/EA, Y's quote, set on its 4 lines; ours stays")" "$(grep 'rows read' <<<"$OUT" | tr -s ' '); $(grep 'not used:' <<<"$OUT" | tr -s ' ') (by hand 42 and 0)"
check b1b "$([ "$(total "$EST" | awk '{print $NF}')" = '$287,429.60' ] && [ "$(job_cost "$EST")" = "$WAS" ] && [ "$WAS" = '$394,705.37' ] && echo yes || echo no)" "ours and Y's totals $(total "$EST"); job cost $WAS, then $(job_cost "$EST") (by hand Y 28,742.96 x 10.00 = \$287,429.60, the cost as it was)"
check b1c "$(has "$OUT" "twice our price or more, or half of it or less; check the unit")" "$(grep 'twice our' <<<"$OUT" | cut -c1-150)"

echo "== b2"
fill "$T/h.csv" "$T/h10.xlsx" "*||10"
cp "$T/h.json" "$T/x.json"; OUT="$(bring "$T/x.json" "$T/h10.xlsx" Y)"
"$P" export estimate "$T/x.json" "$T/x.xlsx" >/dev/null 2>&1
TAB="$(python3 -I - "$T/x.xlsx" <<'PY'
import re, sys, openpyxl
rule = openpyxl.load_workbook(sys.argv[1])["Suppliers"]
shown = openpyxl.load_workbook(sys.argv[1], data_only=True)["Suppliers"]
at = next(r[2] for r in rule.iter_rows() if str(r[0].value or "").startswith("Total of what each has quoted"))
a, b = re.search(r"SUM\(C(\d+):C(\d+)\)", at.value).groups()
print("%.2f %.2f" % (sum(c.value for (c,) in shown[f"C{a}:C{b}"] if isinstance(c.value, (int, float))), shown[at.coordinate].value))
PY
)"
check b2 "$([ "$(has "$OUT" "42 rows read, 42 set")" = yes ] && [ "$TAB" = "287429.60 287429.60" ] && echo yes || echo no)" "$(grep 'rows read' <<<"$OUT" | tr -s ' '); the tab's column adds to, and its total: $TAB (by hand 287,429.60 both)"

echo "== b3"
OUT="$(bring "$T/y.json" "$T/h10.csv" Y)"
check b3a "$(all "$OUT" "42 rows read, 0 set: 42 already in the job" "  set: 0")" "again: $(grep 'rows read' <<<"$OUT" | tr -s ' ')"
fill "$T/h.csv" "$T/h11.csv" "*||11"
OUT="$(bring "$T/y.json" "$T/h11.csv" Z)"; EST="$("$P" estimate "$T/y.json")"
check b3b "$([ "$(has "$OUT" "42 rows read, 42 set")" = yes ] && [ "$(total "$EST" | cut -d' ' -f2,3)" = '$287,429.60 $316,172.56' ] && [ "$(job_cost "$EST")" = "$WAS" ] && echo yes || echo no)" "Y and Z: $(total "$EST" | cut -d' ' -f2,3) (by hand \$287,429.60 and \$316,172.56), job cost $(job_cost "$EST")"

echo "== b4"
M="$T/m.json"; "$P" new "$M" "A made-up small job (not a real job)" >/dev/null
"$P" import assemblies "$M" starter >/dev/null
LEVEL="$(first "$("$P" level "$M" Main --elevation "0 ft" --height "9 ft" "${A[@]}")")"
OUTSIDE="$(first "$("$P" type "$M" wall "2x6 ext" --thickness "6 in" "${A[@]}")")"
D30="$(first "$("$P" type "$M" door D3068 --width "3 ft" --height "6'-8\"" "${A[@]}")")"
W30="$(first "$("$P" type "$M" window W3040 --width "3 ft" --height "4 ft" "${A[@]}")")"
W20="$(first "$("$P" type "$M" window W2030 --width "2 ft" --height "3 ft" "${A[@]}")")"
"$P" set "$M" "2x6 ext" priced_as "Exterior wall, 2x6, lap siding" >/dev/null
W1="$(first "$("$P" wall "$M" "$LEVEL" "$OUTSIDE" --points "0,0 24,0 24,16 0,16 0,0" --height "9 ft" "${A[@]}")")"
"$P" door "$M" "$W1" "$D30" --offset "2 ft" --sill "0 ft" "${A[@]}" >/dev/null
for at in "$W30|8 ft" "$W30|13 ft" "$W20|18 ft"; do "$P" window "$M" "$W1" "${at%|*}" --offset "${at#*|}" --sill "3 ft" "${A[@]}" >/dev/null; done
"$P" apply "$M" windows Window --source made-up >/dev/null; "$P" apply "$M" doors "Entry door" --source made-up >/dev/null
R="$(first "$("$P" roof "$M" "Roof" --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "9 ft" "${A[@]}")")"
"$P" apply "$M" "$R" "Asphalt shingle roof, whole roof" --source made-up >/dev/null
"$P" export supplier "$M" "$T/m.csv" >/dev/null 2>&1
for pair in "500 500 1,500.00" "800 200 1,800.00"; do
  read -r big small by_hand <<<"$pair"
  fill "$T/m.csv" "$T/m-w.csv" "Window unit|3'-0\" x 4'-0\", W3040|$big" "Window unit|2'-0\" x 3'-0\", W2030|$small"
  cp "$M" "$T/mw.json"; OUT="$(bring "$T/mw.json" "$T/m-w.csv" Y)"; EST="$("$P" estimate "$T/mw.json")"
  check "b4 ($big, $small)" "$([ "$(all "$OUT" " 2 set" "x 4'-0\", W3040: \$$big.00/EA, set on its 2 lines" "x 3'-0\", W2030: \$$small.00/EA, set on its line" "  not used: 0")" = yes ] && [ "$(job_cost "$EST")" = "\$$by_hand" ] && [ "$(total "$EST" | awk '{print $NF}')" = "\$$by_hand" ] && echo yes || echo no)" "$(grep 'Window unit,' <<<"$OUT" | sed -n 1,2p | tr -s ' ' | tr '\n' ';') job cost $(job_cost "$EST"), Y's total $(total "$EST" | awk '{print $NF}') (by hand \$$by_hand)"
done

echo "== b5"
fill "$T/m.csv" "$T/m10.csv" "*||10"
cp "$M" "$T/m5.json"; OUT="$(bring "$T/m5.json" "$T/m10.csv" Y)"
SIX="$(grep -cE '^    (Casing and trim at the (door|window)|Window unit, .*|Flashing and sealant.*|Window treatment): \$10.00/EA, set on' <<<"$OUT")"
check b5 "$([ "$SIX" = 6 ] && [ "$(has "$OUT" "  not used: 0")" = yes ] && echo yes || echo no)" "$(grep 'rows read' <<<"$OUT" | tr -s ' '); $SIX of the six set (by hand 6)"

echo "== b6"
sed 's/^Batt insulation,/"Batts, R-21",/' "$T/h10.csv" > "$T/renamed.csv"
cp "$T/h.json" "$T/r.json"; OUT="$(bring "$T/r.json" "$T/renamed.csv" Y)"
check b6 "$(all "$OUT" "42 rows read, 41 set: 1 not used" "row 7: the job has no material called \"Batts, R-21\": use the job's name for it, or --add it" "1 row of the sheet to quote is not on it: Batt insulation")" "$(grep 'row 7' <<<"$OUT" | tr -s ' ')"

echo "== b7"
UNDER=""; TAKEN=""
for head in Dimensions Dimension Dim Spec "Pack size"; do
  printf 'Item,%s,UOM,Price\nGypsum board,4x12,sheet,19.50\n' "$head" > "$T/d.csv"; cp "$M" "$T/d.json"
  UNDER="$UNDER$(all "$(bring "$T/d.json" "$T/d.csv" Cedar)" "0 set: 1 not used" "Gypsum board, 4x12: the job has none of that size; it asks 4x8, 1/2 in") "
  printf 'Item,%s,UOM,Price\nGypsum board,4x8,sheet,19.50\n' "$head" > "$T/d.csv"; cp "$M" "$T/d.json"
  TAKEN="$TAKEN$(all "$(bring "$T/d.json" "$T/d.csv" Cedar)" "1 row read, 1 set" '$19.50/sheet') "
done
check b7a "$([ "$UNDER" = "yes yes yes yes yes " ] && echo yes || echo no)" "a 4x12 not used under each of the five heads: $UNDER"
check b7b "$([ "$TAKEN" = "yes yes yes yes yes " ] && echo yes || echo no)" "a 4x8 taken under each: $TAKEN"

echo "== b8"
printf 'Item,UOM,Price,Remarks\nGypsum board,sheet,19.50,4x12\n' > "$T/d.csv"; cp "$M" "$T/d.json"; OUT="$(bring "$T/d.json" "$T/d.csv" Cedar)"
check b8a "$(all "$OUT" "0 set: 1 not used" "row 2: Gypsum board: its size, 4x12, is under \"Remarks\", which is not read: head that column Size")" "$(grep 'row 2' <<<"$OUT" | tr -s ' ')"
printf 'Item,UOM,Price,Remarks\nGypsum board,sheet,19.50,two weeks out\n' > "$T/d.csv"; OUT="$(bring "$T/d.json" "$T/d.csv" Cedar)"
check b8b "$(all "$OUT" "1 row read, 1 set" 'not read: the column "Remarks"')" "$(grep 'rows\? read' <<<"$OUT" | tr -s ' ')"

echo "== b9"
wait "$MADE"
"$P" export supplier "$T/a.json" "$T/a.csv" >/dev/null 2>&1; "$P" export prices "$T/a.json" "$T/ap.csv" >/dev/null 2>&1; "$P" export page "$T/a.json" "$T/a.html" --for supplier >/dev/null 2>&1
"$P" export supplier "$T/a.json" "$T/a.xlsx" >/dev/null 2>&1; "$P" export prices "$M" "$T/mp.csv" >/dev/null 2>&1
SIZES="$(python3 -I - "$T" <<'PY'
import csv, sys, openpyxl
t = sys.argv[1]
want = {"Vapor barrier": ("2940 SF roll", "2940 SF/roll"), "Weather barrier": ("900 SF roll", "900 SF/roll"), "Underlayment": ("1000 SF roll", "1000 SF/roll"), "Underlayment paper": ("500 SF roll", "500 SF/roll"), "Joint tape": ("250 ft roll", "250 ft roll"), "Joint compound": ("4.5 gal pail", "4.5 gal pail"), "Thinset mortar": ("50 lb bag", "50 lb bag"), "Grout": ("25 lb bag", "25 lb bag")}
notes = lambda rows: {r[0]: (r[2], str(r[4] or "").split("; ")[0]) for r in rows if r and r[0] and len(r) > 4}
sheet, book = notes(csv.reader(open(f"{t}/a.csv"))), notes(openpyxl.load_workbook(f"{t}/a.xlsx").active.iter_rows(values_only=True))
prices = {}
for r in csv.reader(open(f"{t}/ap.csv")):
    prices.setdefault(r[0], " ".join(r))
page = open(f"{t}/a.html").read()
bad = [k for k, (size, held) in want.items() if not (sheet[k][1] == book[k][1] == size and held in prices[k] and size in page)]
unsaid = [k for k, (unit, size) in sheet.items() if unit in ("roll", "pail", "bag", "piece") and k not in want]
small = notes(csv.reader(open(f"{t}/m.csv")))
drip = small.get("Drip edge", ("", ""))[1]
print("not as held:", bad or "none", "| no size:", unsaid or "none", "| drip edge:", drip)
PY
)"
check b9a "$([ "$SIZES" = "not as held: none | no size: none | drip edge: 10 ft piece" ] && echo yes || echo no)" "the CSV, the workbook and the page against the price list: $SIZES"
printf 'Item,Size,UOM,Price\nJoint compound,5 gal,pail,18\nDrip edge,10 ft,EA,9\nDrip edge,8 ft,EA,7\n' > "$T/d.csv"; cp "$M" "$T/d.json"; OUT="$(bring "$T/d.json" "$T/d.csv" Cedar)"
check b9b "$(all "$OUT" "Joint compound, 5 gal: the job has none of that size; it asks a 4.5 gal pail" "Drip edge, 8 ft: the job has none of that size; it asks a 10 ft piece" "Drip edge from Cedar: \$9.00/piece")" "$(grep -E 'row [0-9]|Drip edge from' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"
fill "$T/a.csv" "$T/a-back.csv" "Joint tape||5" "Weather barrier||180"
OUT="$(bring "$T/a.json" "$T/a-back.csv" Cedar)"
check b9c "$(all "$OUT" " 2 set" "Joint tape from Cedar: \$5.00/roll" "Weather barrier from Cedar: \$180.00/roll" "  not used: 0")" "come back on its own rows: $(grep 'rows read' <<<"$OUT" | tr -s ' ')"

echo "== b10"
LIST=$'Description,U/M,Your Price\nGypsum board,sheet,14.00'; OTHER=$'Description,U/M,Your Price\nWall sheathing,sheet,21.00'; COVER="Cedar Yard, prices good for 30 days"
book "$T/cover.xlsx" "Cover=$COVER" "Pricing=$LIST"; book "$T/two.xlsx" "Cover=$COVER" "Lumber=$OTHER" "Board=$LIST"; book "$T/none.xlsx" "Cover=$COVER" "Terms=Net 30"
cp "$M" "$T/d.json"; OUT="$(bring "$T/d.json" "$T/cover.xlsx" Cedar)"
check b10a "$(all "$OUT" "1 row read, 1 set" 'read from the sheet "Pricing"' '$14.00/sheet')" "$(grep 'read from' <<<"$OUT" | tr -s ' ')"
cp "$M" "$T/d.json"; OUT="$(bring "$T/d.json" "$T/two.xlsx" Cedar)"; RC=$?
check b10b "$([ $RC != 0 ] && [ "$(all "$OUT" '"Lumber"' '"Board"' "--sheet")" = yes ] && cmp -s "$M" "$T/d.json" && [ "$(all "$("$P" import prices "$T/d.json" "$T/two.xlsx" --sheet Board --supplier Cedar "${Q[@]}" 2>&1)" "1 row read, 1 set")" = yes ] && echo yes || echo no)" "exit $RC: $OUT"
cp "$M" "$T/d.json"; OUT="$(bring "$T/d.json" "$T/none.xlsx" Cedar)"; RC=$?
check b10c "$([ $RC != 0 ] && [ "$(all "$OUT" '"Cover"' '"Terms"' "--sheet")" = yes ] && echo yes || echo no)" "exit $RC: $OUT"

echo "== b11"
cp "$M" "$T/d.json"
printf 'Item,UOM,Price\nGypsum board,sheet,14\nWall sheathing,sheet,21\nJoint tape,roll,5\nJoint compound,pail,20\nPaint,gal,40\nPrimer,gal,30\nBoard screws,lb,6\nBatt insulation,SF,0.9\nLap siding,SF,4\nWeather barrier,roll,170\nDrip edge,piece,9\nIce barrier,roll,80\n' > "$T/d.csv"
OUT="$("$P" import prices "$T/d.json" "$T/d.csv" "${Q[@]}" 2>&1)"
check b11 "$(has "$OUT" "12 prices had none before them: nothing to check them against: Gypsum board; Wall sheathing; Joint tape; Joint compound; Paint; Primer; Board screws; Batt insulation; Lap siding; Weather barrier; and 2 more")" "$(grep 'nothing to check' <<<"$OUT" | tr -s ' ')"

echo
if [ $FAILS = 0 ]; then echo "sheetback: all points pass"; else echo "sheetback: $FAILS points fail"; exit 1; fi
