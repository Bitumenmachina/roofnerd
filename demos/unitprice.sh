#!/usr/bin/env bash
# A price on the yard's sheet says per what, and a row's total typed for it is said (DECISIONS.md call 410 point 4,
# contract 410Y; the steps and the figures are in demos/unitprice.md, written before it was built). The sample whole
# house priced from the starter, at the command line; every name and price is made up.
# Run from the root:  demos/unitprice.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. On the program as it was, u1,
# u2's note, u3's notes, u6 and u7 fail; u2's taking and figures, u3, u4 and u5's figures pass (they must not move).
# Contract 410Y2 adds u8 to u12: the far-price notes widened, a sheet with both price columns, a formula with no figure
# saved, the job cost at the end of the reply.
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

J="$T/fresh.json"
"$P" sixteen "$J" --assembled >/dev/null 2>&1 || { echo "FAIL: sixteen --assembled"; exit 1; }
BEFORE="$(material "$J")"
echo "the sample, priced from the starter: Material \$$BEFORE (by hand \$125,536.43: contract 410C)"
"$P" export supplier "$J" "$T/quote.csv" >/dev/null 2>&1
"$P" export supplier "$J" "$T/quote.xlsx" >/dev/null 2>&1

# ---- u1. The column says per what ----
echo "== u1"
SHEET="$(rows "$T/quote.csv")"
HEAD="What to quote|Quantity|Unit|How sure|Note|Unit price"
BODY="$(awk -v h="$HEAD" 'got && /./ {print} $0 == h {got=1}' <<<"$SHEET" | grep -vE '^Not in this list|^\|')"
N="$(grep -c . <<<"$BODY")"; EMPTY="$(grep -cE '\|$' <<<"$BODY")"
BOOK="$(book "$T/quote.xlsx" 2>&1)"
check u1 "$([ "$(grep -cxF "$HEAD" <<<"$SHEET")" = 1 ] && [ "$N" = 59 ] && [ "$EMPTY" = 59 ] && [ "$(grep -cxF "$HEAD" <<<"$BOOK")" = 1 ] && echo yes || echo no)" "quote.csv: $(grep -E '^What to quote' <<<"$SHEET"); $N rows, $EMPTY with the last column empty (by hand 59 and 59: contract 410C's nine materials more, the steel ridge beam off); quote.xlsx: $(grep -E '^What to quote' <<<"$BOOK")"

# ---- u2. A row's total typed as the price ----
echo "== u2"
STUDS="$(grep -E '^Stud, 2x6\|' <<<"$SHEET" | cut -d'|' -f1-3)"
typed "$T/quote.csv" "$T/total.csv" "Stud, 2x6=2664.65"
bring total "$T/total.csv" "${K[@]}"
TOTAL_NOTE="Stud, 2x6: \$2,664.65/EA is 389 times \$6.85: it reads like the row's total; a unit price was wanted"
AFTER="$(material "$T/total.json")"
check u2a "$([ "$STUDS" = "Stud, 2x6|389|EA" ] && [ $RC = 0 ] && [ "$(all "$OUT" "Stud, 2x6: \$6.85/EA becomes \$2,664.65/EA" "  set: 1" "  not used: 0")" = yes ] && [ "$(moved "$BEFORE" "$AFTER")" = 1033884.20 ] && [ "$AFTER" = 1159420.63 ] && echo yes || echo no)" "$STUDS; exit $RC; $(grep -F 'Stud, 2x6:' <<<"$OUT" | sed -n 1p | tr -s ' '); Material \$$BEFORE to \$$AFTER, moved $(moved "$BEFORE" "$AFTER") (by hand 389 x 2,657.80 = 1,033,884.20, to 1,157,220.62)"
check u2b "$([ "$(grep -cF "  NOTE: $TOTAL_NOTE" <<<"$OUT")" = 1 ] && echo yes || echo no)" "the note: $(grep -F 'NOTE: Stud' <<<"$OUT" | tr -s ' ') (by hand once: $TOTAL_NOTE)"
bring yard "$T/total.csv" --supplier "Cedar Flats Lumber (made up)" --status Assumed --source "made-up quote"
check u2c "$([ $RC = 0 ] && [ "$(has "$OUT" "Stud, 2x6 from Cedar Flats Lumber (made up): \$6.85/EA becomes \$2,664.65/EA")" = yes ] && [ "$(grep -cF "  NOTE: $TOTAL_NOTE" <<<"$OUT")" = 1 ] && [ "$(material "$T/yard.json")" = "$BEFORE" ] && echo yes || echo no)" "as Cedar Flats': exit $RC; $(grep -F 'Stud, 2x6 from' <<<"$OUT" | tr -s ' '); the note $(grep -cF "NOTE: $TOTAL_NOTE" <<<"$OUT") time(s); Material \$$(material "$T/yard.json") (by hand \$$BEFORE: the estimator's \$6.85 stands)"

# ---- u3. A row typed at a tenth, and at ten times ----
echo "== u3"
typed "$T/quote.csv" "$T/tenth.csv" "Underlayment=9.50" "Paint=460"
bring tenth "$T/tenth.csv" "${K[@]}"
LESS="Underlayment: \$9.50/roll was \$95.00/roll: half of it or less; check the unit"
MORE="Paint: \$460.00/gal was \$46.00/gal: twice it or more; check the unit"
check u3a "$([ $RC = 0 ] && [ "$(all "$OUT" "Underlayment: \$95.00/roll becomes \$9.50/roll" "Paint: \$46.00/gal becomes \$460.00/gal" "  set: 2" "  not used: 0")" = yes ] && echo yes || echo no)" "exit $RC; $(grep -E '^    (Underlayment|Paint):' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"
check u3b "$([ "$(grep -cxF "  NOTE: $LESS" <<<"$OUT")" = 1 ] && [ "$(grep -cxF "  NOTE: $MORE" <<<"$OUT")" = 1 ] && [ "$(grep -F "NOTE: " <<<"$OUT" | grep -vc "have no price: nothing is set for them")" = 2 ] && [ "$(has "$OUT" "row's total")" = no ] && echo yes || echo no)" "the notes: $(grep -F 'NOTE:' <<<"$OUT" | tr -s ' ' | tr '\n' ';') (by hand the two, once each, beside the count of rows left empty, and no row's total)"
typed "$T/quote.csv" "$T/tenth-only.csv" "Underlayment=9.50"
bring tenth-only "$T/tenth-only.csv" "${K[@]}"
U="$(material "$T/tenth-only.json")"
check u3c "$([ "$(moved "$BEFORE" "$U")" = -120.46 ] && [ "$U" = 125415.97 ] && echo yes || echo no)" "Underlayment alone at \$9.50: Material \$$U, moved $(moved "$BEFORE" "$U") (by hand 13.38 - 133.84 = -120.46, to 125,415.97)"

# ---- u4. A true new unit price is not said ----
echo "== u4"
typed "$T/quote.csv" "$T/true.csv" "Wall sheathing=22.00"
bring true "$T/true.csv" "${K[@]}"
S="$(material "$T/true.json")"
check u4 "$([ $RC = 0 ] && [ "$(has "$OUT" "Wall sheathing: \$21.40/sheet becomes \$22.00/sheet")" = yes ] && [ "$(grep -F "NOTE: " <<<"$OUT" | grep -vc "have no price: nothing is set for them")" = 0 ] && [ "$(moved "$BEFORE" "$S")" = 50.40 ] && [ "$S" = 125586.83 ] && echo yes || echo no)" "exit $RC; $(grep -F 'Wall sheathing:' <<<"$OUT" | tr -s ' '); notes but the rows left empty: $(grep -F "NOTE: " <<<"$OUT" | grep -vc "have no price: nothing is set for them") (by hand 0); Material \$$S, moved $(moved "$BEFORE" "$S") (by hand 84 x 0.60 = 50.40, to 123,386.82)"

# ---- u5. "Price" and "Unit price" land the same ----
echo "== u5"
FOUR=("Stud, 2x6=2664.65" "Underlayment=9.50" "Paint=460" "Wall sheathing=22.00")
mkdir -p "$T/unit" "$T/plain"
HEADED="Unit price" typed "$T/quote.csv" "$T/unit/back.csv" "${FOUR[@]}"
HEADED="Price" typed "$T/quote.csv" "$T/plain/back.csv" "${FOUR[@]}"
bring unit "$T/unit/back.csv" "${K[@]}"; R1="$(sed "s|$T/unit/||" <<<"$OUT")"; C1=$RC
bring plain "$T/plain/back.csv" "${K[@]}"; R2="$(sed "s|$T/plain/||" <<<"$OUT")"; C2=$RC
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
check u7b "$([ "$(has "$(tr -s ' ' <<<"$PROFIT")" "Profit at 8.00 % ~\$31,581.90 on cost and overhead")" = yes ] && [ "$(dollars "$PROFIT")" = 31581.90 ] && echo yes || echo no)" "the recap: $(tr -s ' ' <<<"$PROFIT") (by hand (358,885.22 + 35,888.52) x 8 % = 31,581.90)"

# ---- Contract 410Y2: u8 to u12 (demos/unitprice.md, "Contract 410Y2") ----
# The notes of a reply but the count of the rows left empty.
notes() { grep -F "NOTE: " <<<"$1" | grep -v "have no price: nothing is set for them"; }
# One sheet typed and brought in: `one_in <name> name=price ...`; the reply in $OUT, Material in $M.
one_in() { local n="$1"; shift; typed "$T/quote.csv" "$T/$n.csv" "$@"; bring "$n" "$T/$n.csv" "${K[@]}"; M="$(material "$T/$n.json")"; }

# ---- u8. A row's total, rounded ----
echo "== u8"
DOORS="$(grep -E '^Interior door, prehung\|' <<<"$SHEET" | cut -d'|' -f1-3)"
one_in doors "Interior door, prehung=2500"
WANT="Interior door, prehung: \$2,500.00/EA was \$310.00/EA: twice it or more; check the unit"
check u8a "$([ "$DOORS" = "Interior door, prehung|8|EA" ] && [ $RC = 0 ] && [ "$(has "$OUT" "Interior door, prehung: \$310.00/EA becomes \$2,500.00/EA")" = yes ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = 17520.00 ] && [ "$M" = 143056.43 ] && echo yes || echo no)" "$DOORS; exit $RC; the notes: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand once: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 8 x 2,190.00 = 17,520.00, to 143,056.43)"
one_in dollar "Stud, 2x6=2664.00"
WANT="Stud, 2x6: \$2,664.00/EA is about 389 times \$6.85: it reads like the row's total; a unit price was wanted"
check u8b "$([ $RC = 0 ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = 1033631.35 ] && [ "$M" = 1159167.78 ] && echo yes || echo no)" "studs at 2664.00: the notes: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand once: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 389 x 2,657.15 = 1,033,631.35, to 1,159,167.78)"

# ---- u9. Twice and half, and between ----
echo "== u9"
one_in nine "Stud, 2x6=67.82"
WANT="Stud, 2x6: \$67.82/EA was \$6.85/EA: twice it or more; check the unit"
check u9a "$([ $RC = 0 ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = 23717.33 ] && [ "$M" = 149253.76 ] && echo yes || echo no)" "studs at 67.82: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 389 x 60.97 = 23,717.33, to 149,253.76)"
one_in slip "Stud, 2x6=0.69"
WANT="Stud, 2x6: \$0.69/EA was \$6.85/EA: half of it or less; check the unit"
check u9b "$([ $RC = 0 ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = -2396.24 ] && [ "$M" = 123140.19 ] && echo yes || echo no)" "studs at 0.69: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 389 x -6.16 = -2,396.24, to 123,140.19)"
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
check u10 "$([ $RC = 0 ] && [ "$(all "$OUT" "Stud, 2x6: \$6.85/EA becomes \$6.50/EA" "Wall sheathing: \$21.40/sheet becomes \$22.00/sheet" "  set: 2" "  not read: the column \"Price\"")" = yes ] && [ "$(has "$OUT" "the column \"Unit price\"")" = no ] && [ -z "$(notes "$OUT")" ] && [ "$(moved "$BEFORE" "$M")" = -85.75 ] && [ "$M" = 125450.68 ] && echo yes || echo no)" "exit $RC; $(grep -E '^    (Stud, 2x6|Wall sheathing):' <<<"$OUT" | tr -s ' ' | tr '\n' ';') $(grep -E 'the column "(Unit price|Price)"' <<<"$OUT" | tr -s ' ' | tr '\n' ';') notes: \"$(notes "$OUT")\"; Material \$$M, moved $(moved "$BEFORE" "$M") (by hand -136.15 + 50.40 = -85.75, to 125,450.68)"

# ---- u11. A formula with no figure saved ----
echo "== u11"
# The yard's sheet as a workbook, each CSV row a row of it; the studs' price the formula =6.5*1 (saved with no figure, as
# openpyxl saves one), the sheathing's the figure 22. `SAVED=1` then writes the figure 6.5 into the file beside the formula.
workbook() { SAVED="${SAVED:-}" python3 -I -c '
import csv, os, sys, zipfile, openpyxl
rows = list(csv.reader(open(sys.argv[1])))
wb = openpyxl.Workbook(); ws = wb.active
for r in rows:
    ws.append([None if c == "" else (int(c) if c.isdigit() else c) for c in r])
p = next(r for r in rows if r and r[0] == "What to quote").index("Unit price")
for row in ws.iter_rows():
    if row[0].value == "Stud, 2x6": row[p].value = "=6.5*1"
    if row[0].value == "Wall sheathing": row[p].value = 22
wb.save(sys.argv[2])
if os.environ["SAVED"]:
    z = zipfile.ZipFile(sys.argv[2]); parts = {n: z.read(n) for n in z.namelist()}; z.close()
    sheet = parts["xl/worksheets/sheet1.xml"].decode()
    assert sheet.count("<f>6.5*1</f><v></v>") == 1, "the formula as openpyxl writes it"
    parts["xl/worksheets/sheet1.xml"] = sheet.replace("<f>6.5*1</f><v></v>", "<f>6.5*1</f><v>6.5</v>").encode()
    with zipfile.ZipFile(sys.argv[2], "w", zipfile.ZIP_DEFLATED) as out:
        for n, b in parts.items(): out.writestr(n, b)
' "$T/quote.csv" "$1"; }
workbook "$T/unsaved.xlsx"; SAVED=1 workbook "$T/saved.xlsx"
STUDROW="$(python3 -I -c 'import openpyxl,sys; print(next(r[0].row for r in openpyxl.load_workbook(sys.argv[1]).active.iter_rows() if r[0].value == "Stud, 2x6"))' "$T/unsaved.xlsx")"
bring unsaved "$T/unsaved.xlsx" "${K[@]}"; M="$(material "$T/unsaved.json")"
WANT="    row $STUDROW: Stud, 2x6: its price is a formula with no figure saved: open the workbook, save it, and bring it in again"
check u11a "$([ $RC = 0 ] && [ "$STUDROW" = 9 ] && [ "$(all "$OUT" "$WANT" "  set: 1" "  not used: 1" "  NOTE: 57 rows have no price: nothing is set for them")" = yes ] && [ "$(has "$OUT" "worked out to was read")" = no ] && [ "$(moved "$BEFORE" "$M")" = 50.40 ] && echo yes || echo no)" "exit $RC; the studs' row $STUDROW (by hand 9): $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' '); $(grep -E 'set: |not used: |rows have no price' <<<"$OUT" | tr -s ' ' | tr '\n' ';') $(grep -F 'formula' <<<"$OUT" | grep -v 'Stud, 2x6' | tr -s ' ' | tr '\n' ';') Material moved $(moved "$BEFORE" "$M") (by hand 50.40)"
bring saved "$T/saved.xlsx" "${K[@]}"; M="$(material "$T/saved.json")"
check u11b "$([ $RC = 0 ] && [ "$(all "$OUT" "Stud, 2x6: \$6.85/EA becomes \$6.50/EA" "  set: 2" "  not read: 1 cell holds a formula: what it last worked out to was read, not the formula")" = yes ] && [ "$(moved "$BEFORE" "$M")" = -85.75 ] && echo yes || echo no)" "the figure saved: exit $RC; $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' '); $(grep -F 'formula' <<<"$OUT" | tr -s ' '); Material moved $(moved "$BEFORE" "$M") (by hand -85.75)"

# ---- u12. The job cost before and after ----
echo "== u12"
LAST="$(grep . "$T/true.txt" | tail -n 1)"
check u12a "$([ "$LAST" = "  the job cost was \$358,885.22 and is now \$358,935.62" ] && echo yes || echo no)" "u4's reply ends: $LAST (by hand 358,885.22 + 50.40 = 358,935.62)"
LAST="$(grep . "$T/yard.txt" | tail -n 1)"
check u12b "$([ "$LAST" = "  the job cost is as it was: \$358,885.22" ] && echo yes || echo no)" "as Cedar Flats' (u2): it ends: $LAST"
bring none "$T/quote.csv" "${K[@]}"
check u12c "$([ $RC = 0 ] && [ "$(has "$OUT" "  set: 0")" = yes ] && [ "$(has "$OUT" "the job cost")" = no ] && echo yes || echo no)" "every row empty: exit $RC; $(grep -F 'set: ' <<<"$OUT" | tr -s ' '); a line of the job cost: $(has "$OUT" "the job cost") (by hand no)"

echo
if [ $FAILS = 0 ]; then echo "unitprice: every point passes"; else echo "unitprice: $FAILS points fail"; exit 1; fi
