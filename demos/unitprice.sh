#!/usr/bin/env bash
# A price on the yard's sheet says per what, and a row's total typed for it is said (DECISIONS.md call 410 point 4,
# contract 410Y; the steps and the figures are in demos/unitprice.md, written before it was built). The sample whole
# house priced from the starter, at the command line; every name and price is made up.
# Run from the root:  demos/unitprice.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. On the program as it was, u1,
# u2's note, u3's notes, u6 and u7 fail; u2's taking and figures, u3, u4 and u5's figures pass (they must not move).
# Contract 410Y2 adds u8 to u12: the far-price notes widened, a sheet with both price columns, a formula with no figure
# saved, the job cost at the end of the reply. Contract 410Y3 adds u13 to u20: headings by rule, a figure under the column
# not read, where the money moved, a price with none before it, the quantity a yard changed, a row made of no material.
# Contract 410D: the sample's Material and job cost are $17.90 more than at contract 411D (the slab's gravel and concrete exact
# on the line, each plane's sheathing with 10 %; demos/samplejob.md round 9): every figure here built on them moves by it.
# Contract 452B2: $1,018.09 more again, the starter's waste on five materials (demos/samplejob.md round 10).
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
# The first line of a text, cut short (never `head` under pipefail: call 382).
one() { local x="${1%%$'\n'*}"; echo "${x:0:170}"; }
# A row of the recap: `recap <estimate> <row>`, and its first dollar figure.
recap() { awk '/^THE RECAP/ {on=1; next} on' <<<"$1" | grep -E "^  $2 " | sed -n 1p; }
dollars() { grep -oE '\$[0-9,]+\.[0-9]{2}' <<<"$1" | sed -n 1p | tr -d '$,'; }
moved() { python3 -I -c "import sys; print('%.2f' % (float(sys.argv[2]) - float(sys.argv[1])))" "$1" "$2"; }
# A CSV file's rows, one a line, cells parted by "|".
rows() { python3 -I -c 'import csv,sys; [print("|".join(r)) for r in csv.reader(open(sys.argv[1]))]' "$1"; }
# A workbook's first tab, the same way.
book() { python3 -I -c 'import sys, openpyxl
for r in openpyxl.load_workbook(sys.argv[1]).worksheets[0].iter_rows(values_only=True): print("|".join("" if c is None else str(c) for c in r))' "$1"; }
# Type a price into the sheet's last column (the yard's price, whatever it is headed), by the name in the first column:
# `typed <in.csv> <out.csv> name=price ...`. `HEADED=<words>` also writes those words as that column's heading.
typed() { HEADED="${HEADED:-}" python3 -I - "$@" <<'PY'
import csv, os, sys
src, dst, *pairs = sys.argv[1:]
want = dict(p.split("=", 1) for p in pairs)
rows = list(csv.reader(open(src)))
head = next(i for i, r in enumerate(rows) if r and r[0] == "What to quote")
at = len(rows[head]) - 1
if os.environ["HEADED"]:
    rows[head][at] = os.environ["HEADED"]
for r in rows[head + 1:]:
    if r and r[0] in want:
        r.extend([""] * (at + 1 - len(r)))
        r[at] = want[r[0]]
csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(rows)
PY
}
K=(--status Known --source "a yard's prices on our sheet (made up)")
# Bring a typed sheet into a fresh copy of the job: `bring <name> <sheet> [flags]`; the reply in $OUT, its exit in $RC,
# the copy at $T/<name>.json.
bring() { local n="$1" s="$2"; shift 2; cp "$T/fresh.json" "$T/$n.json"; OUT="$("$P" import prices "$T/$n.json" "$s" "$@" 2>&1)"; RC=$?; echo "$OUT" > "$T/$n.txt"; }
material() { dollars "$(recap "$("$P" estimate "$1" 2>&1)" "Material")"; }

# Call 464 (finishes on the faces) moved the sample's job cost by -72.13 (354,031.94 -> 353,959.81: material +35.16, labor
# -314.09, subcontract +206.80), its sheathing from 80.75 to 81.9376 sheets (+48.44 -> +49.18 at 22.00) and the shed's lap
# siding from 576 to 594 SF (the walls' outside faces, 20.5 and 12.5 LF x 9).
J="$T/fresh.json"
"$P" sixteen "$J" --assembled >/dev/null 2>&1 || { echo "FAIL: sixteen --assembled"; exit 1; }
BEFORE="$(material "$J")"
echo "the sample, priced from the starter: Material \$$BEFORE (by hand \$126,499.31: contract 410C's 125,222.09 and call 464's +35.16 on the faces, contract 452B2's +1,034.02, contract 488F2a's +36.11, contract 488F2's +171.93)"
"$P" export supplier "$J" "$T/quote.csv" >/dev/null 2>&1
"$P" export supplier "$J" "$T/quote.xlsx" >/dev/null 2>&1

# ---- u1. The column says per what ----
echo "== u1"
SHEET="$(rows "$T/quote.csv")"
HEAD="What to quote|Quantity|Unit|How sure|Note|Unit price"
BODY="$(awk -v h="$HEAD" 'got && /./ {print} $0 == h {got=1}' <<<"$SHEET" | grep -vE '^Not in this list|^\|')"
N="$(grep -c . <<<"$BODY")"; EMPTY="$(grep -cE '\|$' <<<"$BODY")"
BOOK="$(book "$T/quote.xlsx" 2>&1)"
check u1 "$([ "$(grep -cxF "$HEAD" <<<"$SHEET")" = 1 ] && [ "$N" = 73 ] && [ "$EMPTY" = 73 ] && [ "$(grep -cxF "$HEAD" <<<"$BOOK")" = 1 ] && echo yes || echo no)" "quote.csv: $(grep -E '^What to quote' <<<"$SHEET"); $N rows, $EMPTY with the last column empty (by hand 73 and 73: 65 before contract 469Y made the 2x6 studs three rows, the 2x4 two and the 2x8 rafters six; the windows in 6 sizes and the doors in 2 since call 464: contract 410C's nine materials more, the steel ridge beam off); quote.xlsx: $(grep -E '^What to quote' <<<"$BOOK")"

# before.csv is the sheet a yard had before contract 469Y: the studs and rafters that now stand a row a size are on one row,
# their pieces added up and no size said. The points that ask of a row's total or count the rows read it (u2, u5, u8a, u11,
# u15, u21 to u28); every other reads quote.csv, the sheet as it is written now, and its figures stand (contract 469Y2).
one_row_each() { python3 -I - "$1" <<'PY'
import csv, sys, openpyxl
name = sys.argv[1]
wide = lambda n: str(n).startswith(("Stud, ", "Rafter, "))
if name.endswith(".csv"):
    out, had = [], {}
    for r in csv.reader(open(name)):
        if len(r) > 4 and wide(r[0]):
            if r[0] in had:
                had[r[0]][1] = "%g" % (float(had[r[0]][1]) + float(r[1])); continue
            r[4] = ""; had[r[0]] = r
        out.append(r)
    csv.writer(open(name, "w", newline=""), lineterminator="\n").writerows(out)
else:
    book = openpyxl.load_workbook(name); ws = book.active; had, gone = {}, []
    for r in ws.iter_rows():
        if len(r) > 4 and wide(r[0].value):
            if r[0].value in had:
                had[r[0].value][1].value += r[1].value; gone.append(r[0].row); continue
            r[4].value = None; had[r[0].value] = r
    for at in reversed(gone): ws.delete_rows(at)
    book.save(name)
PY
}
cp "$T/quote.csv" "$T/before.csv"; one_row_each "$T/before.csv"
SHEET="$(rows "$T/before.csv")"

# ---- u2. A row's total typed as the price ----
echo "== u2"
STUDS="$(grep -E '^Joist, 2x10\|' <<<"$SHEET" | cut -d'|' -f1-3)"
typed "$T/before.csv" "$T/total.csv" "Joist, 2x10=793.60"
# Contract 410Y4: a far price is held; u2, u3, u5, u8 and u9 bring theirs in with --take-far, and hold as they did.
bring total "$T/total.csv" "${K[@]}" --take-far
TOTAL_NOTE="Joist, 2x10: \$793.60/EA is 32 times \$24.80: it reads like the row's total; a unit price was wanted"
AFTER="$(material "$T/total.json")"
check u2a "$([ "$STUDS" = "Joist, 2x10|32|EA" ] && [ $RC = 0 ] && [ "$(all "$OUT" "Joist, 2x10: \$24.80/EA becomes \$793.60/EA" "  set: 1" "  not used: 0")" = yes ] && [ "$(moved "$BEFORE" "$AFTER")" = 24601.60 ] && [ "$AFTER" = 151100.91 ] && echo yes || echo no)" "$STUDS; exit $RC; $(grep -F 'Joist, 2x10:' <<<"$OUT" | sed -n 1p | tr -s ' '); Material \$$BEFORE to \$$AFTER, moved $(moved "$BEFORE" "$AFTER") (by hand 32 x 768.80 = 24,601.60, to 151,100.91)"
check u2b "$([ "$(grep -cF "  NOTE: $TOTAL_NOTE" <<<"$OUT")" = 1 ] && echo yes || echo no)" "the note: $(grep -F 'NOTE: Joist' <<<"$OUT" | tr -s ' ') (by hand once: $TOTAL_NOTE)"
bring yard "$T/total.csv" --supplier "Cedar Flats Lumber (made up)" --status Assumed --source "made-up quote" --take-far
check u2c "$([ $RC = 0 ] && [ "$(has "$OUT" "Joist, 2x10 from Cedar Flats Lumber (made up): \$24.80/EA becomes \$793.60/EA")" = yes ] && [ "$(grep -cF "  NOTE: $TOTAL_NOTE" <<<"$OUT")" = 1 ] && [ "$(material "$T/yard.json")" = "$BEFORE" ] && echo yes || echo no)" "as Cedar Flats': exit $RC; $(grep -F 'Joist, 2x10 from' <<<"$OUT" | tr -s ' '); the note $(grep -cF "NOTE: $TOTAL_NOTE" <<<"$OUT") time(s); Material \$$(material "$T/yard.json") (by hand \$$BEFORE: the estimator's \$24.80 stands)"

# ---- u3. A row typed at a tenth, and at ten times ----
echo "== u3"
typed "$T/quote.csv" "$T/tenth.csv" "Underlayment=9.50" "Paint=460"
bring tenth "$T/tenth.csv" "${K[@]}" --take-far
LESS="Underlayment: \$9.50/roll was \$95.00/roll: half of it or less; check the unit"
MORE="Paint: \$460.00/gal was \$46.00/gal: twice it or more; check the unit"
check u3a "$([ $RC = 0 ] && [ "$(all "$OUT" "Underlayment: \$95.00/roll becomes \$9.50/roll" "Paint: \$46.00/gal becomes \$460.00/gal" "  set: 2" "  not used: 0")" = yes ] && echo yes || echo no)" "exit $RC; $(grep -E '^    (Underlayment|Paint):' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"
check u3b "$([ "$(grep -cxF "  NOTE: $LESS" <<<"$OUT")" = 1 ] && [ "$(grep -cxF "  NOTE: $MORE" <<<"$OUT")" = 1 ] && [ "$(grep -F "NOTE: " <<<"$OUT" | grep -vc "have no price: nothing is set for them")" = 2 ] && [ "$(has "$OUT" "row's total")" = no ] && echo yes || echo no)" "the notes: $(grep -F 'NOTE:' <<<"$OUT" | tr -s ' ' | tr '\n' ';') (by hand the two, once each, beside the count of rows left empty, and no row's total)"
typed "$T/quote.csv" "$T/tenth-only.csv" "Underlayment=9.50"
bring tenth-only "$T/tenth-only.csv" "${K[@]}" --take-far
U="$(material "$T/tenth-only.json")"
check u3c "$([ "$(moved "$BEFORE" "$U")" = -132.50 ] && [ "$U" = 126366.81 ] && echo yes || echo no)" "Underlayment alone at \$9.50: Material \$$U, moved $(moved "$BEFORE" "$U") (by hand 14.72 - 147.22 = -132.50, to 126,366.81)"

# ---- u4. A true new unit price is not said ----
echo "== u4"
typed "$T/quote.csv" "$T/true.csv" "Wall sheathing=22.00"
bring true "$T/true.csv" "${K[@]}"
S="$(material "$T/true.json")"
check u4 "$([ $RC = 0 ] && [ "$(has "$OUT" "Wall sheathing: \$21.40/sheet becomes \$22.00/sheet")" = yes ] && [ "$(grep -F "NOTE: " <<<"$OUT" | grep -vc "have no price: nothing is set for them")" = 0 ] && [ "$(moved "$BEFORE" "$S")" = 51.62 ] && [ "$S" = 126550.93 ] && echo yes || echo no)" "exit $RC; $(grep -F 'Wall sheathing:' <<<"$OUT" | tr -s ' '); notes but the rows left empty: $(grep -F "NOTE: " <<<"$OUT" | grep -vc "have no price: nothing is set for them") (by hand 0); Material \$$S, moved $(moved "$BEFORE" "$S") (by hand 86.0346 x 0.60, line by line, = 51.62, to 126,550.93)"

# ---- u5. "Price" and "Unit price" land the same ----
echo "== u5"
FOUR=("Joist, 2x10=793.60" "Underlayment=9.50" "Paint=460" "Wall sheathing=22.00")
mkdir -p "$T/unit" "$T/plain"
HEADED="Unit price" typed "$T/before.csv" "$T/unit/back.csv" "${FOUR[@]}"
HEADED="Price" typed "$T/before.csv" "$T/plain/back.csv" "${FOUR[@]}"
bring unit "$T/unit/back.csv" "${K[@]}" --take-far; R1="$(sed "s|$T/unit/||" <<<"$OUT")"; C1=$RC
bring plain "$T/plain/back.csv" "${K[@]}" --take-far; R2="$(sed "s|$T/plain/||" <<<"$OUT")"; C2=$RC
E1="$("$P" estimate "$T/unit.json" 2>&1)"; E2="$("$P" estimate "$T/plain.json" 2>&1)"
check u5 "$([ $C1 = 0 ] && [ $C2 = 0 ] && [ "$R1" = "$R2" ] && [ "$E1" = "$E2" ] && [ "$(has "$R1" "  set: 4")" = yes ] && echo yes || echo no)" "headed \"Unit price\" and \"Price\": exits $C1 and $C2; the replies $([ "$R1" = "$R2" ] && echo "the same" || echo "differ"); the estimates $([ "$E1" = "$E2" ] && echo "the same" || echo "differ"); Material \$$(material "$T/unit.json") and \$$(material "$T/plain.json")"

# ---- u6. The rows above the headings are counted ----
echo "== u6"
check u6 "$([ "$(has "$R1" "  not read: 3 rows above the headings")" = yes ] && echo yes || echo no)" "$(grep -F 'above the headings' <<<"$R1" | tr -s ' ') (by hand 3: the title, the note, the blank row)"

# ---- u7. Two small ones ----
echo "== u7"
typed "$T/quote.csv" "$T/bad.csv" 'Paint=$0.27 SF'
bring bad "$T/bad.csv" "${K[@]}"
check u7a "$([ $RC = 0 ] && [ "$(has "$OUT" "Paint: its price, \"\$0.27 SF\", is not a figure; write a price as dollars, like \$4.25/gal")" = yes ] && [ "$(has "$OUT" "4.25/SF")" = no ] && cmp -s "$T/bad.json" "$T/fresh.json" && echo yes || echo no)" "exit $RC; $(grep -F 'Paint:' <<<"$OUT" | tr -s ' '); the job $(cmp -s "$T/bad.json" "$T/fresh.json" && echo "as it was" || echo "changed")"
EST="$("$P" estimate "$J" 2>&1)"
PROFIT="$(recap "$EST" "Profit")"
check u7b "$([ "$(has "$(tr -s ' ' <<<"$PROFIT")" "Profit at 8% ~\$31,270.55 on cost and overhead")" = yes ] && [ "$(dollars "$PROFIT")" = 31270.55 ] && echo yes || echo no)" "the recap: $(tr -s ' ' <<<"$PROFIT") (by hand (355,347.19 + 35,534.72) x 8% = 31,270.55)"

# ---- Contract 410Y2: u8 to u12 (demos/unitprice.md, "Contract 410Y2") ----
# The notes of a reply but the count of the rows left empty.
notes() { grep -F "NOTE: " <<<"$1" | grep -v "have no price: nothing is set for them"; }
# One sheet typed and brought in: `one_in <name> name=price ...`; the reply in $OUT, Material in $M.
# `TAKE=--take-far one_in ...` takes a far price (contract 410Y4).
one_in() { local n="$1"; shift; typed "$T/${FROM:-quote}.csv" "$T/$n.csv" "$@"; bring "$n" "$T/$n.csv" "${K[@]}" ${TAKE:-}; M="$(material "$T/$n.json")"; }

# ---- u8. A row's total, rounded ----
echo "== u8"
DOORS="$(grep -E '^Interior door, prehung\|' <<<"$SHEET" | cut -d'|' -f1-3 | tr '\n' ';')"
TAKE=--take-far one_in doors "Interior door, prehung=2500"
WANT="Interior door, prehung: \$2,500.00/EA was \$310.00/EA: twice it or more; check the unit"
check u8a "$([ "$DOORS" = "Interior door, prehung|4|EA;Interior door, prehung|4|EA;" ] && [ $RC = 0 ] && [ "$(has "$OUT" "Interior door, prehung: \$310.00/EA becomes \$2,500.00/EA")" = yes ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = 17520.00 ] && [ "$M" = 144019.31 ] && echo yes || echo no)" "$DOORS; exit $RC; the notes: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand once: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 8 x 2,190.00 = 17,520.00, to 144,019.31)"
FROM=before TAKE=--take-far one_in dollar "Joist, 2x10=793.00"
WANT="Joist, 2x10: \$793.00/EA is about 32 times \$24.80: it reads like the row's total; a unit price was wanted"
check u8b "$([ $RC = 0 ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = 24582.40 ] && [ "$M" = 151081.71 ] && echo yes || echo no)" "joists at 793.00: the notes: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand once: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 32 x 768.20 = 24,582.40, to 151,081.71)"

# ---- u9. Twice and half, and between ----
echo "== u9"
TAKE=--take-far one_in nine "Stud, 2x6=67.82"
WANT="Stud, 2x6: \$67.82/EA was \$6.85/EA: twice it or more; check the unit"
check u9a "$([ $RC = 0 ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = 23717.33 ] && [ "$M" = 150216.64 ] && echo yes || echo no)" "studs at 67.82: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 389 x 60.97 = 23,717.33, to 150,216.64)"
TAKE=--take-far one_in slip "Stud, 2x6=0.69"
WANT="Stud, 2x6: \$0.69/EA was \$6.85/EA: half of it or less; check the unit"
check u9b "$([ $RC = 0 ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = -2396.24 ] && [ "$M" = 124103.07 ] && echo yes || echo no)" "studs at 0.69: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 389 x -6.16 = -2,396.24, to 124,103.07)"
one_in up "Stud, 2x6=13.00"; N1="$(notes "$OUT")"; M1="$M"; R1C=$RC
one_in down "Stud, 2x6=3.77"; N2="$(notes "$OUT")"; M2="$M"; R2C=$RC
check u9c "$([ $R1C = 0 ] && [ $R2C = 0 ] && [ -z "$N1" ] && [ -z "$N2" ] && [ "$(moved "$BEFORE" "$M1")" = 2392.35 ] && [ "$(moved "$BEFORE" "$M2")" = -1198.12 ] && echo yes || echo no)" "studs at 13.00 (1.90 times) and 3.77 (0.55 times): notes \"$N1\" and \"$N2\" (by hand none); Material moved $(moved "$BEFORE" "$M1") and $(moved "$BEFORE" "$M2") (by hand 2,392.35 and -1,198.12)"

# ---- u10. A sheet with both columns ----
echo "== u10"
python3 -I -c '
import csv, sys
rows = list(csv.reader(open(sys.argv[1])))
h = next(i for i, r in enumerate(rows) if r and r[0] == "What to quote")
p = rows[h].index("Unit price")
rows[h].append("Price")
for r in rows[h + 1:]:
    if r and r[0] in ("Stud, 2x6", "Wall sheathing"):
        r.extend([""] * (p + 2 - len(r)))
        r[p], r[p + 1] = {"Stud, 2x6": ("6.50", "2528.50"), "Wall sheathing": ("22.00", "1848.00")}[r[0]]
csv.writer(open(sys.argv[2], "w", newline=""), lineterminator="\n").writerows(rows)
' "$T/quote.csv" "$T/both.csv"
bring both "$T/both.csv" "${K[@]}"; M="$(material "$T/both.json")"
check u10 "$([ $RC = 0 ] && [ "$(all "$OUT" "Stud, 2x6: \$6.85/EA becomes \$6.50/EA" "Wall sheathing: \$21.40/sheet becomes \$22.00/sheet" "  set: 4" "  not read: the column \"Price\"")" = yes ] && [ "$(has "$OUT" "the column \"Unit price\"")" = no ] && [ -z "$(notes "$OUT")" ] && [ "$(moved "$BEFORE" "$M")" = -84.53 ] && [ "$M" = 126414.78 ] && echo yes || echo no)" "exit $RC; $(grep -E '^    (Stud, 2x6|Wall sheathing):' <<<"$OUT" | tr -s ' ' | tr '\n' ';') $(grep -E 'the column "(Unit price|Price)"' <<<"$OUT" | tr -s ' ' | tr '\n' ';') notes: \"$(notes "$OUT")\"; Material \$$M, moved $(moved "$BEFORE" "$M") (by hand -136.15 + 51.62 = -84.53, to 126,414.78)"

# ---- u11. A formula with no figure saved ----
echo "== u11"
# The yard's sheet as a workbook, each CSV row a row of it; the studs' price the formula =24.5*1 (saved with no figure, as
# openpyxl saves one), the sheathing's the figure 22. `SAVED=1` then writes the figure 24.5 into the file beside the formula.
workbook() { SAVED="${SAVED:-}" python3 -I -c '
import csv, os, sys, zipfile, openpyxl
rows = list(csv.reader(open(sys.argv[1])))
wb = openpyxl.Workbook(); ws = wb.active
for r in rows:
    ws.append([None if c == "" else (int(c) if c.isdigit() else c) for c in r])
p = next(r for r in rows if r and r[0] == "What to quote").index("Unit price")
for row in ws.iter_rows():
    if row[0].value == "Joist, 2x10": row[p].value = "=24.5*1"
    if row[0].value == "Wall sheathing": row[p].value = 22
wb.save(sys.argv[2])
if os.environ["SAVED"]:
    z = zipfile.ZipFile(sys.argv[2]); parts = {n: z.read(n) for n in z.namelist()}; z.close()
    sheet = parts["xl/worksheets/sheet1.xml"].decode()
    assert sheet.count("<f>24.5*1</f><v></v>") == 1, "the formula as openpyxl writes it"
    parts["xl/worksheets/sheet1.xml"] = sheet.replace("<f>24.5*1</f><v></v>", "<f>24.5*1</f><v>24.5</v>").encode()
    with zipfile.ZipFile(sys.argv[2], "w", zipfile.ZIP_DEFLATED) as out:
        for n, b in parts.items(): out.writestr(n, b)
' "$T/before.csv" "$1"; }
workbook "$T/unsaved.xlsx"; SAVED=1 workbook "$T/saved.xlsx"
JOISTROW="$(python3 -I -c 'import openpyxl,sys; print(next(r[0].row for r in openpyxl.load_workbook(sys.argv[1]).active.iter_rows() if r[0].value == "Joist, 2x10"))' "$T/unsaved.xlsx")"
bring unsaved "$T/unsaved.xlsx" "${K[@]}"; M="$(material "$T/unsaved.json")"
WANT="    row $JOISTROW: Joist, 2x10: its price is a formula with no figure saved: open the workbook, save it, and bring it in again"
check u11a "$([ $RC = 0 ] && [ "$JOISTROW" = 54 ] && [ "$(all "$OUT" "$WANT" "  set: 1" "  not used: 1" "  NOTE: 63 rows have no price: nothing is set for them")" = yes ] && [ "$(has "$OUT" "worked out to was read")" = no ] && [ "$(moved "$BEFORE" "$M")" = 51.62 ] && echo yes || echo no)" "exit $RC; the joists' row $JOISTROW (by hand 54): $(grep -F 'Joist, 2x10' <<<"$OUT" | tr -s ' '); $(grep -E 'set: |not used: |rows have no price' <<<"$OUT" | tr -s ' ' | tr '\n' ';') $(grep -F 'formula' <<<"$OUT" | grep -v 'Joist, 2x10' | tr -s ' ' | tr '\n' ';') Material moved $(moved "$BEFORE" "$M") (by hand 51.62)"
bring saved "$T/saved.xlsx" "${K[@]}"; M="$(material "$T/saved.json")"
check u11b "$([ $RC = 0 ] && [ "$(all "$OUT" "Joist, 2x10: \$24.80/EA becomes \$24.50/EA" "  set: 2" "  not read: 1 cell holds a formula: what it last worked out to was read, not the formula")" = yes ] && [ "$(moved "$BEFORE" "$M")" = 42.02 ] && echo yes || echo no)" "the figure saved: exit $RC; $(grep -F 'Joist, 2x10' <<<"$OUT" | tr -s ' '); $(grep -F 'formula' <<<"$OUT" | tr -s ' '); Material moved $(moved "$BEFORE" "$M") (by hand 32 x -0.30 + 51.62 = 42.02)"

# ---- u12. The job cost before and after ----
echo "== u12"
# Contract 410Y3 point 3: the reply now ends with the line under the job-cost line (it ended with the job-cost line).
LAST="$(grep . "$T/true.txt" | tail -n 2 | tr '\n' '#')"
check u12a "$([ "$LAST" = "  the job cost was \$355,347.19 and is now \$355,398.81#  moved most: Wall sheathing +\$51.62#" ] && echo yes || echo no)" "u4's reply ends: $LAST (by hand 355,347.19 + 51.62 = 355,398.81, all of it the sheathing's)"
LAST="$(grep . "$T/yard.txt" | tail -n 1)"
check u12b "$([ "$LAST" = "  the job cost is as it was: \$355,347.19" ] && echo yes || echo no)" "as Cedar Flats' (u2): it ends: $LAST"
bring none "$T/quote.csv" "${K[@]}"
check u12c "$([ $RC = 0 ] && [ "$(has "$OUT" "  set: 0")" = yes ] && [ "$(has "$OUT" "the job cost")" = no ] && echo yes || echo no)" "every row empty: exit $RC; $(grep -F 'set: ' <<<"$OUT" | tr -s ' '); a line of the job cost: $(has "$OUT" "the job cost") (by hand no)"

# ---- Contract 410Y3: u13 to u20 (demos/unitprice.md, "Contract 410Y3") ----
# A sheet made from the yard's: `made <out.csv> [last=<heading>] [add=<heading>] "<what>=<last>[|<added>[|<quantity>]]" ...`:
# the last column's heading written over, a column added after it, and each named row's cells typed.
made() { python3 -I - "$T/${FROM:-quote}.csv" "$@" <<'PY'
import csv, sys
src, dst, *args = sys.argv[1:]
rows = list(csv.reader(open(src)))
h = next(i for i, r in enumerate(rows) if r and r[0] == "What to quote")
last = len(rows[h]) - 1
added = None
want = {}
for a in args:
    if a.startswith("last="): rows[h][last] = a[5:]
    elif a.startswith("add="): rows[h].append(a[4:]); added = last + 1
    else:
        name, cells = a.split("=", 1); want[name] = cells.split("|")
q = rows[h].index("Quantity")
for r in rows[h + 1:]:
    if r and r[0] in want:
        cells = want[r[0]]
        r.extend([""] * (last + 2 - len(r)))
        r[last] = cells[0]
        if len(cells) > 1 and added is not None: r[added] = cells[1]
        if len(cells) > 2 and cells[2]: r[q] = cells[2]
csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(rows)
PY
}
# The line under the job-cost line, and the job-cost line.
# The words were "most of it:" (contract 410Y4 point 6: "moved most:").
most() { grep -E '^  moved most: ' <<<"$1"; }
costline() { grep -E '^  the job cost ' <<<"$1"; }

# ---- u13. "Unit price ($)" beside "Price" ----
echo "== u13"
made "$T/m1.csv" 'last=Unit price ($)' add=Price "Interior door, prehung=312|2496"
bring m1 "$T/m1.csv" "${K[@]}"
check u13 "$([ $RC = 0 ] && [ "$(all "$OUT" "Interior door, prehung: \$310.00/EA becomes \$312.00/EA" "  set: 1" "  not read: the column \"Price\"")" = yes ] && [ -z "$(notes "$OUT")" ] && [ "$(costline "$OUT")" = "  the job cost was \$355,347.19 and is now \$355,363.19" ] && [ "$(most "$OUT")" = "  moved most: Interior door, prehung +\$16.00" ] && echo yes || echo no)" "exit $RC; $(grep -F 'Interior door, prehung:' <<<"$OUT" | tr -s ' '); $(grep -F 'the column' <<<"$OUT" | tr -s ' ' | tr '\n' ';') notes \"$(notes "$OUT")\"; $(costline "$OUT"); $(most "$OUT") (by hand 8 x 2.00 = +16.00, to 355,363.19)"

# ---- u14. A per-one heading alone ----
echo "== u14"
mkdir -p "$T/a" "$T/b"
made "$T/a/one.csv" 'last=Unit price ($)' "Interior door, prehung=312"
made "$T/b/one.csv" 'last=Price/EA' "Interior door, prehung=312"
bring a "$T/a/one.csv" "${K[@]}"; RA="$(sed "s|$T/a/||" <<<"$OUT")"; CA=$RC
bring b "$T/b/one.csv" "${K[@]}"; RB="$(sed "s|$T/b/||" <<<"$OUT")"; CB=$RC
check u14 "$([ $CA = 0 ] && [ $CB = 0 ] && [ "$RA" = "$RB" ] && [ "$(has "$RA" "Interior door, prehung: \$310.00/EA becomes \$312.00/EA")" = yes ] && [ "$(most "$RA")" = "  moved most: Interior door, prehung +\$16.00" ] && echo yes || echo no)" "\"Unit price (\$)\" and \"Price/EA\": exits $CA and $CB; the replies $([ "$RA" = "$RB" ] && echo "the same" || echo "differ"); $(one "$(grep -F 'Interior door' <<<"$RA" | tr -s ' ')"); $(one "$(grep -E 'sheet to quote|not a price list' <<<"$RA$RB")")"

# ---- u15. A figure under the column not read ----
echo "== u15"
FROM=before made "$T/m6.csv" add=Price "Interior door, prehung=|2496" "Stud, 2x6=|7.00"
bring m6 "$T/m6.csv" "${K[@]}"
M6NOTE="3 rows have a figure under \"Price\" and none under \"Unit price\": not read; a unit price was wanted"
check u15 "$([ $RC = 0 ] && [ "$(has "$OUT" "  set: 0")" = yes ] && [ "$(grep -cxF "  NOTE: $M6NOTE" <<<"$OUT")" = 1 ] && [ "$(has "$OUT" "  NOTE: 62 rows have no price: nothing is set for them")" = yes ] && [ "$(has "$OUT" "the job cost")" = no ] && echo yes || echo no)" "exit $RC; $(grep -E 'set: |NOTE' <<<"$OUT" | tr -s ' ' | tr '\n' ';') (by hand set 0, the note once, 62 rows with no price, no job cost line)"

# ---- u16. Four materials moved ----
echo "== u16"
FOURM=("Interior door, prehung=312" "Stud, 2x6=6.50" "Wall sheathing=22.00" "Underlayment=100.00")
made "$T/four.csv" "${FOURM[@]}"
bring four "$T/four.csv" "${K[@]}"; M="$(material "$T/four.json")"
check u16a "$([ $RC = 0 ] && [ "$(has "$OUT" "  set: 6")" = yes ] && [ "$(costline "$OUT")" = "  the job cost was \$355,347.19 and is now \$355,286.40" ] && [ "$(most "$OUT")" = "  moved most: Stud, 2x6 -\$136.15; Wall sheathing +\$51.62; Interior door, prehung +\$16.00" ] && [ "$(grep . <<<"$OUT" | tail -n 1)" = "$(most "$OUT")" ] && [ "$M" = 126438.52 ] && echo yes || echo no)" "exit $RC; $(costline "$OUT"); $(most "$OUT"); the last line: $(grep . <<<"$OUT" | tail -n 1); Material \$$M (by hand -136.15 + 51.62 + 16.00 + 7.74 = -60.79: 355,286.40 and 126,438.52)"
bring fouryard "$T/four.csv" --supplier "Cedar Flats Lumber (made up)" --status Assumed --source "made-up quote"
check u16b "$([ $RC = 0 ] && [ "$(costline "$OUT")" = "  the job cost is as it was: \$355,347.19" ] && [ -z "$(most "$OUT")" ] && echo yes || echo no)" "as Cedar Flats': $(costline "$OUT"); a line \"most of it\": $(most "$OUT" | grep -c .) (by hand none)"

# ---- u17. A price with none before it ----
echo "== u17"
cp "$T/fresh.json" "$T/np.json"
"$P" set "$T/np.json" "Interior door, prehung" price unknown --status Unknown --source "made up: to be quoted" >/dev/null 2>&1
made "$T/np.csv" "Interior door, prehung=312"
OUT="$("$P" import prices "$T/np.json" "$T/np.csv" "${K[@]}" 2>&1)"; RC=$?
check u17 "$([ $RC = 0 ] && [ "$(has "$OUT" "Interior door, prehung: \$312.00/EA")" = yes ] && [ "$(grep -cxF "  NOTE: 1 price had none before it: nothing to check it against: Interior door, prehung" <<<"$OUT")" = 1 ] && [ "$(costline "$OUT")" = "  the job cost was \$352,867.19 (8 lines left out of it) and is now \$355,363.19" ] && [ "$(most "$OUT")" = "  moved most: Interior door, prehung +\$2,496.00" ] && echo yes || echo no)" "exit $RC; $(grep -F 'Interior door, prehung:' <<<"$OUT" | tr -s ' '); $(notes "$OUT" | tr -s ' ' | tr '\n' ';') $(costline "$OUT"); $(most "$OUT") (by hand 352,867.19 + 8 x 312.00 = 355,363.19)"

# ---- u18. The quantity the yard changed ----
echo "== u18"
# On a material of one row; then on the studs, on one of their three rows, by its size (contract 469Y2).
QNOTE="Wall sheathing: asked 87, quoted on 100 sheet: the quantity is the job's; the price is taken"
made "$T/qty.csv" "Wall sheathing=22.00||100"
bring qty "$T/qty.csv" "${K[@]}"
"$P" export supplier "$T/qty.json" "$T/qty-again.csv" >/dev/null 2>&1
AGAIN="$(rows "$T/qty-again.csv" | grep -E '^Wall sheathing\|' | cut -d'|' -f1-3)"
check u18a "$([ $RC = 0 ] && [ "$(grep -cxF "  NOTE: $QNOTE" <<<"$OUT")" = 1 ] && [ "$(has "$OUT" "Wall sheathing: \$21.40/sheet becomes \$22.00/sheet")" = yes ] && [ "$(costline "$OUT")" = "  the job cost was \$355,347.19 and is now \$355,398.81" ] && [ "$AGAIN" = "Wall sheathing|87|sheet" ] && echo yes || echo no)" "exit $RC; $(notes "$OUT" | tr -s ' ' | tr '\n' ';') $(costline "$OUT"); the sheet again: $AGAIN (by hand 86.0346 sheets x 0.60 = 51.62, to 355,398.81; 87 sheets)"
made "$T/qty8.csv" "Stud, 2x6=7.00"
python3 -I - "$T/qty8.csv" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1])))
next(r for r in rows if r and r[0] == "Stud, 2x6" and r[4].startswith("8'-0\" wall"))[1] = "12"
csv.writer(open(sys.argv[1], "w", newline=""), lineterminator="\n").writerows(rows)
PY
bring qty8 "$T/qty8.csv" "${K[@]}"
QNOTE8="Stud, 2x6, 8'-0\" wall: asked 10, quoted on 12 EA: the quantity is the job's; the price is taken"
check u18c "$([ $RC = 0 ] && [ "$(grep -cxF "  NOTE: $QNOTE8" <<<"$OUT")" = 1 ] && [ "$(all "$OUT" "    Stud, 2x6: \$6.85/EA becomes \$7.00/EA" "  set: 3")" = yes ] && [ "$(costline "$OUT")" = "  the job cost was \$355,347.19 and is now \$355,405.54" ] && echo yes || echo no)" "exit $RC; $(notes "$OUT" | tr -s ' ' | tr '\n' ';') $(costline "$OUT") (by hand 389 x 0.15 = 58.35, to 355,405.54)"
check u18b "$([ "$(grep -c 'quoted on' "$T/true.txt" "$T/four.txt" | grep -vc ':0$')" = 0 ] && echo yes || echo no)" "the sheets as the program wrote them, typed only in their price: no quantity note (u4, u16)"

# ---- u19. A row made of no material ----
echo "== u19"
A=(--status Assumed --source "made up")
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
S="$T/shed.json"
"$P" new "$S" "A made-up shed (not a real job)" >/dev/null; "$P" import assemblies "$S" starter >/dev/null
LV="$(first "$("$P" level "$S" Main --elevation "0 ft" --height "9 ft" "${A[@]}")")"
OT="$(first "$("$P" type "$S" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"; PT="$(first "$("$P" type "$S" wall "Partition, 4 in" --thickness "4 in" "${A[@]}")")"
"$P" wall "$S" "$LV" "$OT" --points "0,0 20,0 20,12 0,12" --closed --height "9 ft" "${A[@]}" >/dev/null
"$P" wall "$S" "$LV" "$PT" --points "10,0 10,12" --height "9 ft" "${A[@]}" >/dev/null
FT="$(first "$("$P" type "$S" floor "Floor, 12 in" --thickness "12 in" "${A[@]}")")"; "$P" floor "$S" "$LV" "$FT" --walls "${A[@]}" >/dev/null
"$P" room "$S" "$LV" "Den" --at "5,6" "${A[@]}" >/dev/null; "$P" room "$S" "$LV" "Office" --at "15,6" "${A[@]}" >/dev/null
"$P" set "$S" rooms priced_as "Room, hardwood floor" >/dev/null; "$P" set "$S" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding" >/dev/null; "$P" set "$S" "Partition, 4 in" priced_as "Interior partition, 2x4" >/dev/null
"$P" export supplier "$S" "$T/shed.csv" >/dev/null 2>&1
SHEDROWS="$(rows "$T/shed.csv" | awk -F'|' 'got && $1 != "" && $1 !~ /^Not in this list/ {n++} $1 == "What to quote" {got=1} END {print n}')"
python3 -I - "$T/shed.csv" "$T/shed-filled.csv" <<'PY'
import csv, sys
price = {"Stud, 2x6": "7.00", "Plate, 2x6": "9.00", "Header": "4.00", "Sill, 2x6": "1.00", "Wall sheathing": "22.00", "Weather barrier": "150.00", "Batt insulation": "1.00", "Lap siding": "3.00", "Corner board": "2.00", "Gypsum board": "14.00", "Joint compound": "10.00", "Joint tape": "0.05", "Board screws": "8.00", "Primer": "20.00", "Paint": "40.00", "Stud, 2x4": "4.00", "Plate, 2x4": "6.00", "Sill, 2x4": "1.00", "Hardwood flooring": "5.00", "Underlayment paper": "0.10", "Base and trim": "3.00"}
rows = list(csv.reader(open(sys.argv[1])))
h = next(i for i, r in enumerate(rows) if r and r[0] == "What to quote")
at = len(rows[h]) - 1
for r in rows[h + 1:]:
    if r and r[0] in price:
        r.extend([""] * (at + 1 - len(r))); r[at] = price[r[0]]
csv.writer(open(sys.argv[2], "w", newline=""), lineterminator="\n").writerows(rows)
PY
OUT="$("$P" import prices "$S" "$T/shed-filled.csv" "${K[@]}" 2>&1)"; RC=$?
AFTER="$(grep -oE 'is now \$[0-9,]+\.[0-9]{2}' <<<"$OUT" | tr -d '$,' | sed 's/is now //')"
check u19a "$([ $RC = 0 ] && [ "$SHEDROWS" = 18 ] && [ "$(all "$OUT" "  set: 18" "  not used: 0" "Base and trim: no material of that name; set on its 2 lines" "  NOTE: 18 prices had none before them: nothing to check them against")" = yes ] && echo yes || echo no)" "exit $RC; rows $SHEDROWS (by hand 18); $(grep -E 'set: |not used: |Base and trim|had none before' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"
check u19b "$([ -n "$AFTER" ] && python3 -I -c "import sys; sys.exit(0 if abs(float(sys.argv[1]) - 6023.04) <= 0.01 + 1e-9 else 1)" "$AFTER" && [ "$(costline "$OUT" | grep -c '^  the job cost was no figure and is now ')" = 1 ] && [ "$(most "$OUT")" = "  moved most: Lap siding +\$1,960.20; Hardwood flooring +\$1,157.18; Batt insulation +\$594.00" ] && echo yes || echo no)" "$(costline "$OUT"); $(most "$OUT") (by hand 6,023.04, a cent either way the sheet's four places)"

# ---- u20. The low ones ----
echo "== u20"
cp "$T/fresh.json" "$T/gal.json"
"$P" material "$T/gal.json" "Sealer (made up)" Gal. >/dev/null 2>&1
"$P" set "$T/gal.json" "Sealer (made up)" price 12.50 --status Assumed --source "made-up price" >/dev/null 2>&1
"$P" export prices "$T/gal.json" "$T/gal-prices.csv" >/dev/null 2>&1
OUT="$("$P" import prices "$T/gal.json" "$T/gal-prices.csv" 2>&1)"; RC=$?
check u20a "$([ $RC = 0 ] && [ "$(has "$OUT" "priced by the Gal")" = no ] && [ "$(has "$OUT" "  not used: 0")" = yes ] && [ "$(grep -c 'Sealer (made up),Gal\.,12.5' "$T/gal-prices.csv")" = 1 ] && echo yes || echo no)" "exit $RC; the row written: $(grep -F 'Sealer' "$T/gal-prices.csv" | cut -c1-60); said of it: \"$(grep -F 'Sealer' <<<"$OUT" | tr -s ' ')\"; $(grep -F 'not used:' <<<"$OUT" | tr -s ' ') (by hand 0)"
one_in ea "Stud, 2x6=7.00/ea"
check u20b "$([ $RC = 0 ] && [ "$(has "$OUT" "Stud, 2x6: \$6.85/EA becomes \$7.00/EA")" = yes ] && echo yes || echo no)" "7.00/ea: $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' ')"
check u20c "$([ "$(grep -cxF "  NOTE: 11 materials among them have Cedar Flats Lumber (made up)'s earlier price; it stands" "$T/fouryard.txt")" = 1 ] && echo yes || echo no)" "as Cedar Flats' (by hand 13 of its 14 quotes rows of the sheet, less the studs and the sheathing quoted: 11): $(grep -F 'earlier price' "$T/fouryard.txt" | tr -s ' ')"
# Refused until contract 461S point 3 (call 461): "13.90 ea" is read as "$13.90/EA" is, where the word is the row's own unit.
one_in space "Stud, 2x6=7.00 ea"
check u20d "$([ $RC = 0 ] && [ "$(has "$OUT" "Stud, 2x6: \$6.85/EA becomes \$7.00/EA")" = yes ] && echo yes || echo no)" "7.00 ea: $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' ')"

# ---- Contract 410Y4: u21 to u29 (demos/unitprice.md, "Contract 410Y4") ----
held() { awk '/^  held: / {on=1; next} on && /^    / {print; next} {on=0}' <<<"$1" | grep -v '^    a held price is not taken'; }
moved2() { grep -E '^  moved most: ' <<<"$1"; }
JOB0="$(dollars "$(costline "$(cat "$T/true.txt")")")"
COST() { dollars "$(grep -E '^  Job cost ' <<<"$("$P" estimate "$1" 2>&1)")"; }
# The sheet of row totals at a tenth over the job's price (u21): each price for one is the job's and a tenth, to the cent,
# times the sheet's quantity, to the cent; the last column headed "Price".
"$P" export prices "$J" "$T/prices.csv" >/dev/null 2>&1
python3 -I - "$T/before.csv" "$T/prices.csv" "$T/totals.csv" <<'PY2'
import csv, sys
from decimal import Decimal, ROUND_HALF_UP
quote, prices, out = sys.argv[1:]
own = {r[0]: r[2] for r in list(csv.reader(open(prices)))[1:] if len(r) > 3 and r[3] == "" and r[2]}
rows = list(csv.reader(open(quote)))
h = next(i for i, r in enumerate(rows) if r and r[0] == "What to quote")
at = len(rows[h]) - 1
rows[h][at] = "Price"
cent = Decimal("0.01")
for r in rows[h + 1:]:
    if r and r[0] in own:
        each = (Decimal(own[r[0]]) * Decimal("1.1")).quantize(cent, ROUND_HALF_UP)
        r.extend([""] * (at + 1 - len(r)))
        r[at] = str((Decimal(r[1]) * each).quantize(cent, ROUND_HALF_UP))
csv.writer(open(out, "w", newline=""), lineterminator="\n").writerows(rows)
PY2
ONES="$(rows "$T/totals.csv" | awk -F'|' 'got && $1 != "" && $1 !~ /^Not in this list/ && $2 == 1 {n++} $1 == "What to quote" {got=1} END {print n}')"

# ---- u21. A sheet of row totals under "Price" ----
echo "== u21"
bring totals "$T/totals.csv" "${K[@]}"; R21="$OUT"
H="$(held "$OUT")"
JOISTHELD="Joist, 2x10: \$872.96/EA is 35 times the job's \$24.80/EA; it reads like the row's total (32 x \$27.28)"
# The studs and the rafters stand on one row each with no size, and the job asks them by size: not used (call 538).
NOSIZE=("Stud, 2x6: its row says no size; the job asks 8'-0\" wall, 9'-0\" wall and 10'-0\" wall" "Stud, 2x4: its row says no size; the job asks 8'-0\" wall and 9'-0\" wall" "Rafter, 2x8: its row says no size; the job asks 8 ft, 10 ft, 12 ft, 14 ft, 16 ft and 18 ft")
SHEATHHELD="Wall sheathing: \$2,047.98/sheet is 96 times the job's \$21.40/sheet; it reads like the row's total (87 x \$23.54)"
WBHELD="Weather barrier: \$577.50/roll is 3.3 times the job's \$175.00/roll; it reads like the row's total (3 x \$192.50)"
AFTER21="$(dollars "$(costline "$OUT" | sed 's/.*is now//')")"
check u21a "$([ $RC = 0 ] && [ "$ONES" = 8 ] && [ "$(all "$OUT" "  set: 8" "  held: 54" "  not used: 3" "${NOSIZE[@]}" "    a held price is not taken: if it is right, set it, or bring the list again with --take-far")" = yes ] && [ "$(grep -c . <<<"$H")" = 54 ] && [ "$(grep -c "it reads like the row's total" <<<"$H")" = 54 ] && echo yes || echo no)" "exit $RC; $(grep -E '^  (set|held|not used): ' <<<"$OUT" | tr -s ' ' | tr '\n' ';') rows of quantity 1: $ONES (by hand set 8, the rows of 1; held 54, each reads like its total; not used 3, with no size)"
check u21b "$([ "$(grep -cxF "    $JOISTHELD" <<<"$OUT")" = 1 ] && [ "$(grep -cxF "    $SHEATHHELD" <<<"$OUT")" = 1 ] && [ "$(grep -cxF "    $WBHELD" <<<"$OUT")" = 1 ] && echo yes || echo no)" "$(grep -E '^    (Joist, 2x10|Wall sheathing|Weather barrier):' <<<"$OUT" | tr -s ' ' | tr '\n' ';') (by hand: $JOISTHELD; $SHEATHHELD; $WBHELD)"
check u21c "$([ "$(moved "$JOB0" "$AFTER21")" = 3328.33 ] && [ "$(costline "$OUT" | grep -c "^  the job cost was \$355,347.19 and is now ")" = 1 ] && [ "$(moved2 "$OUT")" = "  moved most: Cabinets +\$1,480.00; Kitchen appliances +\$820.00; Countertops +\$460.00" ] && [ "$(COST "$T/totals.json" | tr -d '$,')" = "$AFTER21" ] && echo yes || echo no)" "$(costline "$OUT"), moved $(moved "$JOB0" "$AFTER21") (by hand +3,328.33: the seven materials bought by 1 at a tenth more, 3,220.33, and the one window of its size, 108.00); $(moved2 "$OUT")"

# ---- u22. A heading that prices by more than one ----
echo "== u22"
made "$T/pm.csv" 'last=Price/M' "Stud, 2x6=7000"
bring pm "$T/pm.csv" "${K[@]}"
check u22a "$([ $RC != 0 ] && [ "$(has "$OUT" "the column \"Price/M\": priced by more than one; a price for one is wanted")" = yes ] && cmp -s "$T/pm.json" "$T/fresh.json" && echo yes || echo no)" "exit $RC; $(one "$OUT")"
made "$T/pm2.csv" 'add=Price/M' "Stud, 2x6=7.00|7000"
bring pm2 "$T/pm2.csv" "${K[@]}"
check u22b "$([ $RC = 0 ] && [ "$(all "$OUT" "Stud, 2x6: \$6.85/EA becomes \$7.00/EA" "  set: 3" "  not read: the column \"Price/M\": priced by more than one")" = yes ] && [ "$(moved "$JOB0" "$(dollars "$(costline "$OUT" | sed 's/.*is now//')")")" = 58.35 ] && echo yes || echo no)" "exit $RC; $(grep -E 'Stud, 2x6:|Price/M' <<<"$OUT" | tr -s ' ' | tr '\n' ';') $(costline "$OUT") (by hand +58.35)"
made "$T/plf.csv" 'last=Price/LF' "Stud, 2x6=7.00" "Header=4.00"
bring plf "$T/plf.csv" "${K[@]}"
# Its three stud rows are each not used, and each counted (call 533: the counts are of rows).
check u22c "$([ $RC = 0 ] && [ "$(all "$OUT" "Header: \$3.95/LF becomes \$4.00/LF" "Stud, 2x6: it is bought by the EA and priced by the LF" "  set: 1" "  not used: 3")" = yes ] && echo yes || echo no)" "exit $RC; $(grep -E 'Header:|Stud, 2x6:' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"

# ---- u23. --take-far ----
echo "== u23"
# What the program as it was (b4ffbd40) made of u21's sheet, taken whole: the job cost $358,552.98 to $64,324,737.63; since contract
# 410D (the gravel, the slab's concrete and the roof sheathing at their rows' totals, -94.55 - 1,231.43 + 10,067.22, worked in
# crates/world/tests/call410y4.rs v7) $358,570.88 to $64,333,496.71.
# Since call 464 part D the windows and the doors are asked for by size, so a row's total is its size's and not all of them: windows
# at 1,188 a unit, 57 x 1,188 where it was 17 x 17 x 1,188, -275,616.00; doors at 341, 32 x 341 where it was 64 x 341, -10,912.00.
# Since call 464 (finishes on the faces) the rows' quantities and totals moved, and a total taken for a unit price goes with them
# squared: lap siding +576,037.33, sheathing +4,167.84, weather barrier +16.95, the board, compound, tape, screws, primer and paint
# rows together -43,211.37: 63,688,397.83 -> 64,225,408.58.
# 63,688,397.83 until contract 452B2: with the starter's waste 67,862,077.33 (worked in call410y4.rs v7).
# Contract 469Y2: the yard's quantities to two places, +86.18 (hardwood +82.15, tile +3.52, screws +0.52, less a cent of rounding).
# Contract 488F2 (the slab and the subfloor to the outside faces, the header and the rim): 68,043,471.93 -> 68,075,301.44, material by material in call410y4.rs.
# Call 538: the three rows with no size are not taken: 389 x (2,933.06 - 6.85) + 136 x (621.52 - 4.15) + 68 x (1,376.32 - 18.40)
# = 1,138,295.69 + 83,962.32 + 92,338.56 = 1,314,596.57 less, of 68,075,301.44.
TAKEN_WHOLE=66760704.87
bring far "$T/totals.csv" "${K[@]}" --take-far
FARNOTE="  NOTE: Joist, 2x10: \$872.96/EA was \$24.80/EA: twice it or more; check the unit"
AFTER23="$(dollars "$(costline "$OUT" | sed 's/.*is now//')")"
check u23 "$([ $RC = 0 ] && [ "$(has "$OUT" "  set: 61")" = yes ] && [ "$(has "$OUT" "  held: ")" = no ] && [ "$(grep -c 'twice it or more; check the unit' <<<"$OUT")" = 53 ] && [ "$(has "$OUT" "it reads like the row's total")" = no ] && [ "$(grep -cxF "$FARNOTE" <<<"$OUT")" = 1 ] && [ "$(moved "$JOB0" "$AFTER23")" = "$TAKEN_WHOLE" ] && echo yes || echo no)" "exit $RC; $(grep -E '^  set: ' <<<"$OUT" | tr -s ' '); far notes $(grep -c 'twice it or more; check the unit' <<<"$OUT"); $(costline "$OUT"), moved $(moved "$JOB0" "$AFTER23") (by hand 53 notes, each twice it or more: the joint tape is bought by the roll since 411D; moved $TAKEN_WHOLE, as the program as it was took the sheet)"

# ---- u24. The yards' middle ----
echo "== u24"
cp "$T/fresh.json" "$T/mid.json"
for m in "Joist, 2x10" "Wall sheathing"; do "$P" set "$T/mid.json" "$m" price unknown --status Unknown --source "made up: to be quoted" >/dev/null 2>&1; done
MID0="$(COST "$T/mid.json")"
FROM=before made "$T/mid.csv" "Joist, 2x10=872.96" "Wall sheathing=22.00"
OUT="$("$P" import prices "$T/mid.json" "$T/mid.csv" "${K[@]}" 2>&1)"; RC=$?
MIDHELD="Joist, 2x10: \$872.96/EA is 34 times the yards' \$25.60/EA; it reads like the row's total (32 x \$27.28)"
check u24 "$([ $RC = 0 ] && [ "$(moved "$JOB0" "$(tr -d '$,' <<<"$MID0")")" = -2634.74 ] && [ "$(grep -cxF "    $MIDHELD" <<<"$OUT")" = 1 ] && [ "$(all "$OUT" "    Wall sheathing: \$22.00/sheet" "  set: 1" "  held: 1")" = yes ] && [ "$(has "$OUT" "had none before")" = no ] && [ "$(costline "$OUT" | grep -c '(9 lines left out of it) and is now .* (1 line left out of it)$')" = 1 ] && [ "$(moved "$(tr -d '$,' <<<"$MID0")" "$(dollars "$(costline "$OUT" | sed 's/.*is now//')")")" = 1892.76 ] && [ "$(moved2 "$OUT")" = "  moved most: Wall sheathing +\$1,892.76" ] && echo yes || echo no)" "exit $RC; before $MID0 (by hand the job cost before less 2,634.74); $(grep -E '^    (Joist, 2x10|Wall sheathing):' <<<"$OUT" | tr -s ' ' | tr '\n' ';') $(costline "$OUT") (by hand +1,892.76; 9 lines left out, then 1)"

# ---- u25. A row priced on its lines ----
echo "== u25"
L="$T/onlines.json"; "$P" sixteen "$L" >/dev/null 2>&1; PLAIN0="$(COST "$L")"
"$P" export supplier "$L" "$T/lq.csv" >/dev/null 2>&1
lines_in() { local n="$1" s="$2"; shift 2; typed "$T/lq.csv" "$T/$n.csv" "$@"; cp "$L" "$T/$n.json"; OUT="$("$P" import prices "$T/$n.json" "$T/$n.csv" "${K[@]}" 2>&1)"; RC=$?; }
lines_in lt x "Door hardware=1665"
check u25a "$([ $RC = 0 ] && [ "$PLAIN0" = 394705.37 ] && [ "$(grep -cxF "    Door hardware: \$1,665.00/EA is 9 times the job's \$185.00/EA; it reads like the row's total (9 x \$185.00)" <<<"$OUT")" = 1 ] && [ "$(all "$OUT" "  set: 0" "  held: 1" "  the job cost is as it was: \$394,705.37")" = yes ] && echo yes || echo no)" "exit $RC; the plain sample $PLAIN0; $(held "$OUT" | tr -s ' '); $(costline "$OUT")"
lines_in lf x "Door hardware=195"
check u25b "$([ $RC = 0 ] && [ "$(all "$OUT" "Door hardware: no material of that name; set on its 9 lines" "  the job cost was \$394,705.37 and is now \$394,795.37" "  moved most: Door hardware +\$90.00")" = yes ] && echo yes || echo no)" "exit $RC; $(grep -E 'Door hardware:' <<<"$OUT" | tr -s ' '); $(costline "$OUT"); $(moved2 "$OUT")"
cp "$L" "$T/two.json"
WALL="$(grep -oE 'wall-[0-9]{4}' <<<"$("$P" show "$T/two.json" 2>&1)" | sed -n 1p)"
# (2.5 times the line's $1.10: a far price is taken with --take-far since call 543.)
"$P" set "$T/two.json" "$WALL" "unit cost" 2.75 --line "Paint, two coats" --status Known --source "made up: premium paint" --take-far >/dev/null 2>&1
TWO0="$(COST "$T/two.json")"
typed "$T/lq.csv" "$T/lp.csv" "Paint, two coats=1.15"
OUT="$("$P" import prices "$T/two.json" "$T/lp.csv" "${K[@]}" 2>&1)"; RC=$?
check u25c "$([ $RC = 0 ] && [ "$(has "$OUT" "Paint, two coats: its 8 lines hold 2 prices (\$1.10/SF, \$2.75/SF): not set; price each line")" = yes ] && [ "$(has "$OUT" "  set: 0")" = yes ] && [ "$(COST "$T/two.json")" = "$TWO0" ] && echo yes || echo no)" "exit $RC; $WALL's paint at 2.75; $(grep -F 'Paint, two coats:' <<<"$OUT" | tr -s ' '); the job cost $TWO0 then $(COST "$T/two.json")"

# ---- u26. "Unit cost" beside "Price" ----
echo "== u26"
made "$T/uc.csv" 'last=Unit cost' add=Price "Interior door, prehung=312|2496"
bring uc "$T/uc.csv" "${K[@]}"
check u26a "$([ $RC != 0 ] && [ "$(has "$OUT" "two columns could be the price: \"Unit cost\" and \"Price\": keep one")" = yes ] && cmp -s "$T/uc.json" "$T/fresh.json" && echo yes || echo no)" "exit $RC; $(one "$OUT")"
ALONE=""
for h in "Unit cost" "Cost" "Price"; do
  made "$T/al.csv" "last=$h" "Interior door, prehung=312"; bring al "$T/al.csv" "${K[@]}"
  [ $RC = 0 ] && [ "$(has "$OUT" "Interior door, prehung: \$310.00/EA becomes \$312.00/EA")" = yes ] && [ "$(moved "$JOB0" "$(dollars "$(costline "$OUT" | sed 's/.*is now//')")")" = 16.00 ] || ALONE="$ALONE $h"
done
check u26b "$([ -z "$ALONE" ] && echo yes || echo no)" "\"Unit cost\", \"Cost\" and \"Price\" alone, doors 312: each +16.00 (not so:$ALONE)"

# ---- u27. moved most ----
echo "== u27"
check u27a "$([ "$(moved2 "$(cat "$T/four.txt")")" = "  moved most: Stud, 2x6 -\$136.15; Wall sheathing +\$51.62; Interior door, prehung +\$16.00" ] && [ "$(grep -c 'most of it' "$T/four.txt")" = 0 ] && echo yes || echo no)" "u16's: $(moved2 "$(cat "$T/four.txt")")"
made "$T/even.csv" "Entry door, prehung=2134" "Interior door, prehung=312"
bring even "$T/even.csv" "${K[@]}"
check u27b "$([ $RC = 0 ] && [ "$(costline "$OUT")" = "  the job cost is as it was: \$355,347.19" ] && [ "$(moved2 "$OUT")" = "  moved most: Entry door, prehung -\$16.00; Interior door, prehung +\$16.00" ] && echo yes || echo no)" "exit $RC; $(costline "$OUT"); $(moved2 "$OUT")"

# ---- u28. The same sheet twice ----
echo "== u28"
OUT="$("$P" import prices "$T/totals.json" "$T/totals.csv" "${K[@]}" 2>&1)"; RC=$?
check u28 "$([ $RC = 0 ] && [ "$(all "$OUT" "  set: 0" "  the same as the job already has: 8" "  held: 54")" = yes ] && [ "$(held "$OUT")" = "$(held "$R21")" ] && [ "$(costline "$OUT" | grep -c '^  the job cost is as it was: ')" = 1 ] && [ "$(dollars "$(costline "$OUT")")" = "$AFTER21" ] && [ -z "$(moved2 "$OUT")" ] && echo yes || echo no)" "exit $RC; $(grep -E '^  (set|held|the same as the job already has): ' <<<"$OUT" | tr -s ' ' | tr '\n' ';') $(costline "$OUT") (by hand as u21 left it)"

# ---- u29. A price far under, in the lead's words ----
echo "== u29"
made "$T/low.csv" "Stud, 2x6=2.74" "Wall sheathing=2.68" "Underlayment=9.50" "Paint=23.00"
bring low "$T/low.csv" "${K[@]}"
LOWS=("Stud, 2x6: \$2.74/EA is 40% of the job's \$6.85/EA" "Wall sheathing: \$2.68/sheet is 1/8 of the job's \$21.40/sheet" "Underlayment: \$9.50/roll is 1/10 of the job's \$95.00/roll" "Paint: \$23.00/gal is half of the job's \$46.00/gal")
LOWOK=yes; for w in "${LOWS[@]}"; do [ "$(grep -cxF "    $w" <<<"$OUT")" = 1 ] || LOWOK=no; done
check u29 "$([ $RC = 0 ] && [ $LOWOK = yes ] && [ "$(all "$OUT" "  set: 0" "  held: 6" "  the job cost is as it was: \$355,347.19")" = yes ] && echo yes || echo no)" "exit $RC; $(held "$OUT" | tr -s ' ' | tr '\n' ';') $(costline "$OUT")"

echo
if [ $FAILS = 0 ]; then echo "unitprice: every point passes"; else echo "unitprice: $FAILS points fail"; exit 1; fi
