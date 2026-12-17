#!/usr/bin/env bash
# Four small faults the whole-set trial found, each checked from empty jobs through the command line a person uses
# (DECISIONS.md calls 357 and 361; the figures and the steps are in demos/mends1.md, written before the mends).
# Run from plumbline/:  demos/mends1.sh      PLUMBLINE_BIN=<a folder holding a built plumbline> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. demos/mends1-before.txt is what it
# said on the programs frozen before the mends. n4's first three points (parse_price on its own) are tests in the model
# (crates/world/tests/world_units.rs). Python 3 with openpyxl is used to take a row out of a workbook and to turn its tabs round.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet -p plumbline || exit 1; fi
P="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
pass() { echo "PASS $1: $2"; }
fail() { echo "FAIL $1: $2"; FAILS=$((FAILS + 1)); }
check() { if [ "$2" = yes ]; then pass "$1" "$3"; else fail "$1" "$3"; fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
A=(--status Assumed --source "made-up sheet")

# ---- n1. A saved database comes into a new job in one step ----
echo "== n1"
"$P" new "$T/A.json" "A made-up job (not a real job)" >/dev/null
"$P" import database "$T/A.json" starter >/dev/null; "$P" import assemblies "$T/A.json" starter >/dev/null
"$P" set "$T/A.json" "Range, 30 in" priced_as "Electrical equipment" >/dev/null
"$P" export database "$T/A.json" "$T/db.xlsx" > "$T/n1-out.txt"
check n1a "$(has "$(cat "$T/n1-out.txt")" "Shapes 101, Items 57, Cabinet codes 8, Connections 5, Assemblies 202, Prices 54")" "job A's database written: $(cut -c1-160 "$T/n1-out.txt" | sed 's/^wrote [^:]*: //')"
"$P" new "$T/B.json" "A made-up job (not a real job)" >/dev/null
OUT="$("$P" import database "$T/B.json" "$T/db.xlsx" 2>&1)"; RC=$?
check n1b "$([ $RC = 0 ] && [ "$(has "$OUT" "brought in whole")" = yes ] && echo yes || echo no)" "into a new job: exit $RC, $(head -1 <<<"$OUT" | cut -c1-120)"
"$P" export database "$T/A.json" "$T/fa" >/dev/null; "$P" export database "$T/B.json" "$T/fb" >/dev/null 2>&1
if diff -r "$T/fa" "$T/fb" >/dev/null 2>&1 && [ "$(ls "$T/fa" | wc -l)" = 6 ] && [ "$(ls "$T/fb" 2>/dev/null | wc -l)" = 6 ]; then R=yes; else R=no; fi
check n1c "$R" "the six tables written from B are byte for byte A's"
check n1d "$(has "$("$P" items "$T/B.json" 2>&1 | grep -F "Range, 30 in")" 'priced as "Electrical equipment"')" "B says the range is priced as \"Electrical equipment\""
# The same workbook without the assembly's row: refused whole, the job as it was.
python3 - "$T/db.xlsx" "$T/short.xlsx" "$T/rev.xlsx" <<'PY'
import sys, openpyxl
src, short, rev = sys.argv[1:4]
wb = openpyxl.load_workbook(src)
ws = wb["Assemblies"]
for r in range(ws.max_row, 1, -1):
    if ws.cell(r, 1).value == "Electrical equipment": ws.delete_rows(r)
wb.save(short)
wb = openpyxl.load_workbook(src)
wb._sheets.reverse()
wb.save(rev)
PY
"$P" new "$T/C.json" "A made-up job (not a real job)" >/dev/null; cp "$T/C.json" "$T/C.before"
OUT="$("$P" import database "$T/C.json" "$T/short.xlsx" 2>&1)"; RC=$?
if [ $RC != 0 ] && [ "$(has "$OUT" "Range, 30 in")" = yes ] && [ "$(has "$OUT" 'Electrical equipment')" = yes ] && [ "$(has "$OUT" "the job is as it was")" = yes ] && cmp -s "$T/C.json" "$T/C.before"; then R=yes; else R=no; fi
check n1e "$R" "without the assembly's row: exit $RC, the row and the assembly named, the job as it was, the file unchanged"
# The tabs in the reverse order, of a database that has no item priced as an assembly (so that this holds on the programs as they were),
# and of the workbook that has one (n1g).
"$P" new "$T/E.json" "A made-up job (not a real job)" >/dev/null
"$P" import database "$T/E.json" starter >/dev/null; "$P" import assemblies "$T/E.json" starter >/dev/null
"$P" export database "$T/E.json" "$T/e.xlsx" >/dev/null; "$P" export database "$T/E.json" "$T/fe" >/dev/null
python3 - "$T/e.xlsx" "$T/erev.xlsx" <<'PY'
import sys, openpyxl
wb = openpyxl.load_workbook(sys.argv[1]); wb._sheets.reverse(); wb.save(sys.argv[2])
PY
"$P" new "$T/G.json" "A made-up job (not a real job)" >/dev/null
OUT="$("$P" import database "$T/G.json" "$T/erev.xlsx" 2>&1)"; RC=$?
"$P" export database "$T/G.json" "$T/fg" >/dev/null 2>&1
if [ $RC = 0 ] && diff -r "$T/fe" "$T/fg" >/dev/null 2>&1; then R=yes; else R=no; fi
check n1f "$R" "the tabs in the reverse order come in the same (a database with no item priced as an assembly): exit $RC (holds today, kept)"
"$P" new "$T/D.json" "A made-up job (not a real job)" >/dev/null
OUT="$("$P" import database "$T/D.json" "$T/rev.xlsx" 2>&1)"; RC=$?
"$P" export database "$T/D.json" "$T/fd" >/dev/null 2>&1
if [ $RC = 0 ] && diff -r "$T/fa" "$T/fd" >/dev/null 2>&1; then R=yes; else R=no; fi
check n1g "$R" "the reverse order of job A's own workbook comes in the same: exit $RC"

# ---- n2. The project manager's list does not say "no price" over dollars ----
echo "== n2"
"$P" sixteen "$T/h.json" >/dev/null
"$P" export pm "$T/h.json" "$T/pm.csv" > "$T/pm-out.txt"
SAID="$(cat "$T/pm-out.txt")"
L2="$(sed -n 2p "$T/pm.csv")"
check n2a "$([ "$(has "$L2" 'Cost only: no overhead, no profit."')" = yes ] && echo yes || echo no)" "the second line: $(cut -c1-200 <<<"$L2")"
check n2b "$([ "$(has "$SAID" "at cost, with no overhead or profit")" = yes ] && [ "$(has "$SAID" "no price")" = no ] && [ "$(has "$SAID" "or price")" = no ] && [ "$(has "$L2" "no price")" = no ] && echo yes || echo no)" "the command says: $(head -1 <<<"$SAID" | cut -c1-200)"
"$P" export pm "$T/h.json" "$T/pm.xlsx" > "$T/pmx-out.txt"
PMX="$(python3 - "$T/pm.xlsx" <<'PY'
import sys, openpyxl
ws = openpyxl.load_workbook(sys.argv[1])["Lines"]
print(" | ".join(str(c.value) for row in ws.iter_rows(min_row=1, max_row=3) for c in row if c.value is not None))
PY
)"
check n2c "$([ "$(has "$PMX" "Cost only: no overhead, no profit.")" = yes ] && [ "$(has "$PMX" "no price")" = no ] && echo yes || echo no)" "the workbook's list says the same: $(grep -oE 'Cost only[^|]*' <<<"$PMX" | head -1)"
JOB="$("$P" estimate "$T/h.json" | grep -m1 'Job cost' | grep -oE '\$[0-9,]+\.[0-9]{2}' | head -1 | tr -d '$,')"
SUM="$(python3 - "$T/pm.csv" <<'PY'
import csv, sys
r = list(csv.reader(open(sys.argv[1])))
i = [k for k, x in enumerate(r) if x[:2] == ["Element", "Line"]][0]
s = 0.0
for x in r[i + 1:]:
    if not any(x): break
    s += float(x[7] or 0)
print("%.2f" % s)
PY
)"
check n2d "$([ "$SUM" = "$JOB" ] && echo yes || echo no)" "the Amount column adds to $SUM; the job cost the estimate prints is $JOB"

# ---- n3. find-walls says when its box lies off the sheet ----
echo "== n3"
python3 demos/bandwalls.py "$T/sheet.pdf" || { echo "FAIL n3: the sheet was not drawn"; exit 1; }
"$P" new "$T/s.json" "A made-up building (not a real job)" >/dev/null
L=$(made "$("$P" level "$T/s.json" "First floor" --elevation "0 ft" --height "9 ft" "${A[@]}")")
D=$(made "$("$P" drawing "$T/s.json" "$L" "Made-up plan" --file "$T/sheet.pdf" "${A[@]}")")
"$P" calibrate "$T/s.json" "$D" --from "306,402" --to "720,402" --distance "23 ft" "${A[@]}" >/dev/null || { echo "FAIL n3: the scale was not set"; exit 1; }
cp "$T/s.json" "$T/s.before"
found() { grep -oE 'walls found: [0-9]+' <<<"$1" | head -1 | grep -oE '[0-9]+'; }
OUT="$("$P" find-walls "$T/s.json" "$D" --within "700,300" "1100,700" 2>&1)"; RC=$?
if [ $RC = 1 ] && [ "$(wc -l <<<"$OUT")" = 1 ] && [ "$(has "$OUT" "lies off the sheet")" = yes ] && [ "$(has "$OUT" "68 ft by 44 ft")" = yes ] && ! grep -q "straight lines" <<<"$OUT" && ! grep -qE '^\s+wall [0-9]+:' <<<"$OUT" && cmp -s "$T/s.json" "$T/s.before"; then R=yes; else R=no; fi
check n3a "$R" "a box wholly off the sheet: exit $RC, $(wc -l <<<"$OUT") line: $(head -1 <<<"$OUT" | cut -c1-200)"
ALL="$("$P" find-walls "$T/s.json" "$D" 2>&1)"
OUT="$("$P" find-walls "$T/s.json" "$D" --within "2,2" "66,42" 2>&1)"; RC=$?
if [ $RC = 0 ] && [ "$(found "$OUT")" = 14 ] && [ "$(found "$ALL")" = 14 ] && [ "$(has "$OUT" "10 walls read from filled bands")" = yes ] && [ "$(has "$OUT" "lies off the sheet")" = no ] && [ "$(has "$OUT" "runs off the sheet")" = no ]; then R=yes; else R=no; fi
check n3b "$R" "a box on the sheet: exit $RC, $(found "$OUT") walls found (14 with no box), 10 of them from the bands, nothing said of the sheet's edge"
OUT="$("$P" find-walls "$T/s.json" "$D" --within "40,20" "100,60" 2>&1)"; RC=$?
ON="$("$P" find-walls "$T/s.json" "$D" --within "40,20" "68,44" 2>&1)"
RUNS="$(grep -c "runs off the sheet" <<<"$OUT")"
if [ $RC = 0 ] && [ "$RUNS" = 1 ] && [ -n "$(found "$OUT")" ] && [ "$(found "$OUT")" = "$(found "$ON")" ] && [ "$(found "$OUT")" -gt 0 ] && [ "$(has "$ON" "runs off the sheet")" = no ]; then R=yes; else R=no; fi
check n3c "$R" "a box half off: exit $RC, $(found "$OUT") walls found, as the part on the sheet gives ($(found "$ON")); $RUNS line says it runs off the sheet"

# ---- n4. A unit is taken whatever its letters' case (the first three points are tests in the model) ----
echo "== n4"
K=(--status Known --source "made-up foundation plan")
"$P" new "$T/f.json" "A made-up foundation (not a real job)" >/dev/null
FL=$(made "$("$P" level "$T/f.json" foundation --elevation "-4 ft" --height "4 ft" "${K[@]}")")
FT=$(made "$("$P" type "$T/f.json" footing "footing 20 x 10" --width "20 in" "${K[@]}")")
FF=$(made "$("$P" footing "$T/f.json" "$FL" "$FT" --points "0,0 40,0" --depth "10 in" "${K[@]}")")
"$P" import assemblies "$T/f.json" starter >/dev/null
"$P" apply "$T/f.json" "$FF" "Strip footing, formed, two #4 bars" --source "made-up foundation plan" >/dev/null
BARS="Footing bars, #4, continuous"
"$P" show "$T/f.json" > "$T/f-show.txt"
WEIGHT="$(sed -n "/^ *$FF  /,/^ *[a-z]*-[0-9]*  /p" "$T/f-show.txt" | grep -F "to order: $BARS" | grep -oE '[0-9.]+ lb' | head -1 | cut -d' ' -f1)"
for U in 'LB' 'lb'; do
    cp "$T/f.json" "$T/f-$U.json"
    OUT="$("$P" set "$T/f-$U.json" "$FF" unit_cost "\$1.10/$U" --line "$BARS" "${K[@]}" 2>&1)"; RC=$?
    "$P" show "$T/f-$U.json" > "$T/f-$U.txt"
    EXT="$(sed -n "/^ *$FF  /,/^ *[a-z]*-[0-9]*  /p" "$T/f-$U.txt" | grep -F "extension: $BARS" | grep -oE '[0-9,]+\.[0-9]{2} \$' | head -1 | cut -d' ' -f1 | tr -d ',')"
    WANT="$(python3 -c "print('%.2f' % round($WEIGHT * 1.10 + 1e-9, 2))")"
    check "n4-$U" "$([ $RC = 0 ] && [ "$EXT" = "$WANT" ] && echo yes || echo no)" "\$1.10/$U on the bars: exit $RC; the line's amount is ${EXT:-none}; $WEIGHT lb x 1.10 = $WANT; $(head -1 <<<"$OUT" | cut -c1-120)"
done
cp "$T/f.json" "$T/f-bad.json"
OUT="$("$P" set "$T/f-bad.json" "$FF" unit_cost '$1.10/LF' --line "$BARS" "${K[@]}" 2>&1)"; RC=$?
# The bars' material has no price, so the price goes to the material and is refused in the price list's words (call 392).
check n4-other "$([ $RC != 0 ] && [ "$(has "$OUT" "it is bought by the lb and priced by the LF")" = yes ] && cmp -s "$T/f-bad.json" "$T/f.json" && echo yes || echo no)" "\$1.10/LF on the bars is refused in the price list's words, the job as it was: exit $RC, $(head -1 <<<"$OUT" | cut -c1-140)"
# A price list whose unit column is in other letters; a row per LF for a material bought by the LB.
"$P" new "$T/p.json" "A made-up job (not a real job)" >/dev/null
printf 'Material,Unit,Price\nMade-up bar,LB,1.10\n' > "$T/p1.csv"
printf 'Material,Unit,Price\nMade-up bar,lb,1.25\n' > "$T/p2.csv"
printf 'Material,Unit,Price\nMade-up bar,LF,1.40\n' > "$T/p3.csv"
"$P" import prices "$T/p.json" "$T/p1.csv" --add --status Assumed --source "made-up list" >/dev/null 2>&1
OUT="$("$P" import prices "$T/p.json" "$T/p2.csv" --status Assumed --source "made-up list" 2>&1)"
check n4-list "$([ "$(has "$OUT" "set: 1")" = yes ] && [ "$(has "$OUT" "not used: 0")" = yes ] && echo yes || echo no)" "a list with the unit as lb sets the price of the material bought by the LB (holds today, kept)"
OUT="$("$P" import prices "$T/p.json" "$T/p3.csv" --status Assumed --source "made-up list" 2>&1)"
check n4-listLF "$([ "$(has "$OUT" "priced by the LF; the job buys Made-up bar by the LB")" = yes ] && echo yes || echo no)" "a row per LF is said not to be used (holds today, kept)"

echo
if [ $FAILS = 0 ]; then echo "mends1: every point passes"; else echo "mends1: $FAILS points fail"; exit 1; fi
