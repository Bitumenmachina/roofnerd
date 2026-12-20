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
echo "the sample, priced from the starter: Material \$$BEFORE (by hand \$125,204.19: contract 410C)"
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
check u2a "$([ "$STUDS" = "Stud, 2x6|389|EA" ] && [ $RC = 0 ] && [ "$(all "$OUT" "Stud, 2x6: \$6.85/EA becomes \$2,664.65/EA" "  set: 1" "  not used: 0")" = yes ] && [ "$(moved "$BEFORE" "$AFTER")" = 1033884.20 ] && [ "$AFTER" = 1159088.39 ] && echo yes || echo no)" "$STUDS; exit $RC; $(grep -F 'Stud, 2x6:' <<<"$OUT" | sed -n 1p | tr -s ' '); Material \$$BEFORE to \$$AFTER, moved $(moved "$BEFORE" "$AFTER") (by hand 389 x 2,657.80 = 1,033,884.20, to 1,159,088.39)"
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
check u3c "$([ "$(moved "$BEFORE" "$U")" = -120.46 ] && [ "$U" = 125083.73 ] && echo yes || echo no)" "Underlayment alone at \$9.50: Material \$$U, moved $(moved "$BEFORE" "$U") (by hand 13.38 - 133.84 = -120.46, to 125,083.73)"

# ---- u4. A true new unit price is not said ----
echo "== u4"
typed "$T/quote.csv" "$T/true.csv" "Wall sheathing=22.00"
bring true "$T/true.csv" "${K[@]}"
S="$(material "$T/true.json")"
check u4 "$([ $RC = 0 ] && [ "$(has "$OUT" "Wall sheathing: \$21.40/sheet becomes \$22.00/sheet")" = yes ] && [ "$(grep -F "NOTE: " <<<"$OUT" | grep -vc "have no price: nothing is set for them")" = 0 ] && [ "$(moved "$BEFORE" "$S")" = 48.44 ] && [ "$S" = 125252.63 ] && echo yes || echo no)" "exit $RC; $(grep -F 'Wall sheathing:' <<<"$OUT" | tr -s ' '); notes but the rows left empty: $(grep -F "NOTE: " <<<"$OUT" | grep -vc "have no price: nothing is set for them") (by hand 0); Material \$$S, moved $(moved "$BEFORE" "$S") (by hand 80.75 x 0.60, line by line, = 48.44, to 125,252.63)"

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
check u7b "$([ "$(has "$(tr -s ' ' <<<"$PROFIT")" "Profit at 8.00 % ~\$31,552.66 on cost and overhead")" = yes ] && [ "$(dollars "$PROFIT")" = 31552.66 ] && echo yes || echo no)" "the recap: $(tr -s ' ' <<<"$PROFIT") (by hand (358,552.98 + 35,855.30) x 8 % = 31,552.66)"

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
check u8a "$([ "$DOORS" = "Interior door, prehung|8|EA" ] && [ $RC = 0 ] && [ "$(has "$OUT" "Interior door, prehung: \$310.00/EA becomes \$2,500.00/EA")" = yes ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = 17520.00 ] && [ "$M" = 142724.19 ] && echo yes || echo no)" "$DOORS; exit $RC; the notes: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand once: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 8 x 2,190.00 = 17,520.00, to 142,724.19)"
one_in dollar "Stud, 2x6=2664.00"
WANT="Stud, 2x6: \$2,664.00/EA is about 389 times \$6.85: it reads like the row's total; a unit price was wanted"
check u8b "$([ $RC = 0 ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = 1033631.35 ] && [ "$M" = 1158835.54 ] && echo yes || echo no)" "studs at 2664.00: the notes: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand once: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 389 x 2,657.15 = 1,033,631.35, to 1,158,835.54)"

# ---- u9. Twice and half, and between ----
echo "== u9"
one_in nine "Stud, 2x6=67.82"
WANT="Stud, 2x6: \$67.82/EA was \$6.85/EA: twice it or more; check the unit"
check u9a "$([ $RC = 0 ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = 23717.33 ] && [ "$M" = 148921.52 ] && echo yes || echo no)" "studs at 67.82: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 389 x 60.97 = 23,717.33, to 148,921.52)"
one_in slip "Stud, 2x6=0.69"
WANT="Stud, 2x6: \$0.69/EA was \$6.85/EA: half of it or less; check the unit"
check u9b "$([ $RC = 0 ] && [ "$(notes "$OUT")" = "  NOTE: $WANT" ] && [ "$(moved "$BEFORE" "$M")" = -2396.24 ] && [ "$M" = 122807.95 ] && echo yes || echo no)" "studs at 0.69: $(notes "$OUT" | tr -s ' ' | tr '\n' ';') (by hand: $WANT); Material \$$M, moved $(moved "$BEFORE" "$M") (by hand 389 x -6.16 = -2,396.24, to 122,807.95)"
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
check u10 "$([ $RC = 0 ] && [ "$(all "$OUT" "Stud, 2x6: \$6.85/EA becomes \$6.50/EA" "Wall sheathing: \$21.40/sheet becomes \$22.00/sheet" "  set: 2" "  not read: the column \"Price\"")" = yes ] && [ "$(has "$OUT" "the column \"Unit price\"")" = no ] && [ -z "$(notes "$OUT")" ] && [ "$(moved "$BEFORE" "$M")" = -87.71 ] && [ "$M" = 125116.48 ] && echo yes || echo no)" "exit $RC; $(grep -E '^    (Stud, 2x6|Wall sheathing):' <<<"$OUT" | tr -s ' ' | tr '\n' ';') $(grep -E 'the column "(Unit price|Price)"' <<<"$OUT" | tr -s ' ' | tr '\n' ';') notes: \"$(notes "$OUT")\"; Material \$$M, moved $(moved "$BEFORE" "$M") (by hand -136.15 + 48.44 = -87.71, to 125,116.48)"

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
check u11a "$([ $RC = 0 ] && [ "$STUDROW" = 9 ] && [ "$(all "$OUT" "$WANT" "  set: 1" "  not used: 1" "  NOTE: 57 rows have no price: nothing is set for them")" = yes ] && [ "$(has "$OUT" "worked out to was read")" = no ] && [ "$(moved "$BEFORE" "$M")" = 48.44 ] && echo yes || echo no)" "exit $RC; the studs' row $STUDROW (by hand 9): $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' '); $(grep -E 'set: |not used: |rows have no price' <<<"$OUT" | tr -s ' ' | tr '\n' ';') $(grep -F 'formula' <<<"$OUT" | grep -v 'Stud, 2x6' | tr -s ' ' | tr '\n' ';') Material moved $(moved "$BEFORE" "$M") (by hand 48.44)"
bring saved "$T/saved.xlsx" "${K[@]}"; M="$(material "$T/saved.json")"
check u11b "$([ $RC = 0 ] && [ "$(all "$OUT" "Stud, 2x6: \$6.85/EA becomes \$6.50/EA" "  set: 2" "  not read: 1 cell holds a formula: what it last worked out to was read, not the formula")" = yes ] && [ "$(moved "$BEFORE" "$M")" = -87.71 ] && echo yes || echo no)" "the figure saved: exit $RC; $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' '); $(grep -F 'formula' <<<"$OUT" | tr -s ' '); Material moved $(moved "$BEFORE" "$M") (by hand -87.71)"

# ---- u12. The job cost before and after ----
echo "== u12"
# Contract 410Y3 point 3: the reply now ends with the line under the job-cost line (it ended with the job-cost line).
LAST="$(grep . "$T/true.txt" | tail -n 2 | tr '\n' '#')"
check u12a "$([ "$LAST" = "  the job cost was \$358,552.98 and is now \$358,601.42#  most of it: Wall sheathing +\$48.44#" ] && echo yes || echo no)" "u4's reply ends: $LAST (by hand 358,552.98 + 48.44 = 358,601.42, all of it the sheathing's)"
LAST="$(grep . "$T/yard.txt" | tail -n 1)"
check u12b "$([ "$LAST" = "  the job cost is as it was: \$358,552.98" ] && echo yes || echo no)" "as Cedar Flats' (u2): it ends: $LAST"
bring none "$T/quote.csv" "${K[@]}"
check u12c "$([ $RC = 0 ] && [ "$(has "$OUT" "  set: 0")" = yes ] && [ "$(has "$OUT" "the job cost")" = no ] && echo yes || echo no)" "every row empty: exit $RC; $(grep -F 'set: ' <<<"$OUT" | tr -s ' '); a line of the job cost: $(has "$OUT" "the job cost") (by hand no)"

# ---- Contract 410Y3: u13 to u20 (demos/unitprice.md, "Contract 410Y3") ----
# A sheet made from the yard's: `made <out.csv> [last=<heading>] [add=<heading>] "<what>=<last>[|<added>[|<quantity>]]" ...`:
# the last column's heading written over, a column added after it, and each named row's cells typed.
made() { python3 -I - "$T/quote.csv" "$@" <<'PY'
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
most() { grep -E '^  most of it: ' <<<"$1"; }
costline() { grep -E '^  the job cost ' <<<"$1"; }

# ---- u13. "Unit price ($)" beside "Price" ----
echo "== u13"
made "$T/m1.csv" 'last=Unit price ($)' add=Price "Interior door, prehung=312|2496"
bring m1 "$T/m1.csv" "${K[@]}"
check u13 "$([ $RC = 0 ] && [ "$(all "$OUT" "Interior door, prehung: \$310.00/EA becomes \$312.00/EA" "  set: 1" "  not read: the column \"Price\"")" = yes ] && [ -z "$(notes "$OUT")" ] && [ "$(costline "$OUT")" = "  the job cost was \$358,552.98 and is now \$358,568.98" ] && [ "$(most "$OUT")" = "  most of it: Interior door, prehung +\$16.00" ] && echo yes || echo no)" "exit $RC; $(grep -F 'Interior door, prehung:' <<<"$OUT" | tr -s ' '); $(grep -F 'the column' <<<"$OUT" | tr -s ' ' | tr '\n' ';') notes \"$(notes "$OUT")\"; $(costline "$OUT"); $(most "$OUT") (by hand 8 x 2.00 = +16.00, to 358,568.98)"

# ---- u14. A per-one heading alone ----
echo "== u14"
mkdir -p "$T/a" "$T/b"
made "$T/a/one.csv" 'last=Unit price ($)' "Interior door, prehung=312"
made "$T/b/one.csv" 'last=Price/EA' "Interior door, prehung=312"
bring a "$T/a/one.csv" "${K[@]}"; RA="$(sed "s|$T/a/||" <<<"$OUT")"; CA=$RC
bring b "$T/b/one.csv" "${K[@]}"; RB="$(sed "s|$T/b/||" <<<"$OUT")"; CB=$RC
check u14 "$([ $CA = 0 ] && [ $CB = 0 ] && [ "$RA" = "$RB" ] && [ "$(has "$RA" "Interior door, prehung: \$310.00/EA becomes \$312.00/EA")" = yes ] && [ "$(most "$RA")" = "  most of it: Interior door, prehung +\$16.00" ] && echo yes || echo no)" "\"Unit price (\$)\" and \"Price/EA\": exits $CA and $CB; the replies $([ "$RA" = "$RB" ] && echo "the same" || echo "differ"); $(one "$(grep -F 'Interior door' <<<"$RA" | tr -s ' ')"); $(one "$(grep -E 'sheet to quote|not a price list' <<<"$RA$RB")")"

# ---- u15. A figure under the column not read ----
echo "== u15"
made "$T/m6.csv" add=Price "Interior door, prehung=|2496" "Stud, 2x6=|7.00"
bring m6 "$T/m6.csv" "${K[@]}"
M6NOTE="2 rows have a figure under \"Price\" and none under \"Unit price\": not read; a unit price was wanted"
check u15 "$([ $RC = 0 ] && [ "$(has "$OUT" "  set: 0")" = yes ] && [ "$(grep -cxF "  NOTE: $M6NOTE" <<<"$OUT")" = 1 ] && [ "$(has "$OUT" "  NOTE: 57 rows have no price: nothing is set for them")" = yes ] && [ "$(has "$OUT" "the job cost")" = no ] && echo yes || echo no)" "exit $RC; $(grep -E 'set: |NOTE' <<<"$OUT" | tr -s ' ' | tr '\n' ';') (by hand set 0, the note once, 57 rows with no price, no job cost line)"

# ---- u16. Four materials moved ----
echo "== u16"
FOURM=("Interior door, prehung=312" "Stud, 2x6=6.50" "Wall sheathing=22.00" "Underlayment=100.00")
made "$T/four.csv" "${FOURM[@]}"
bring four "$T/four.csv" "${K[@]}"; M="$(material "$T/four.json")"
check u16a "$([ $RC = 0 ] && [ "$(has "$OUT" "  set: 4")" = yes ] && [ "$(costline "$OUT")" = "  the job cost was \$358,552.98 and is now \$358,488.31" ] && [ "$(most "$OUT")" = "  most of it: Stud, 2x6 -\$136.15; Wall sheathing +\$48.44; Interior door, prehung +\$16.00" ] && [ "$(grep . <<<"$OUT" | tail -n 1)" = "$(most "$OUT")" ] && [ "$M" = 125139.52 ] && echo yes || echo no)" "exit $RC; $(costline "$OUT"); $(most "$OUT"); the last line: $(grep . <<<"$OUT" | tail -n 1); Material \$$M (by hand -136.15 + 48.44 + 16.00 + 7.04 = -64.67: 358,488.31 and 125,139.52)"
bring fouryard "$T/four.csv" --supplier "Cedar Flats Lumber (made up)" --status Assumed --source "made-up quote"
check u16b "$([ $RC = 0 ] && [ "$(costline "$OUT")" = "  the job cost is as it was: \$358,552.98" ] && [ -z "$(most "$OUT")" ] && echo yes || echo no)" "as Cedar Flats': $(costline "$OUT"); a line \"most of it\": $(most "$OUT" | grep -c .) (by hand none)"

# ---- u17. A price with none before it ----
echo "== u17"
cp "$T/fresh.json" "$T/np.json"
"$P" set "$T/np.json" "Interior door, prehung" price unknown --status Unknown --source "made up: to be quoted" >/dev/null 2>&1
made "$T/np.csv" "Interior door, prehung=312"
OUT="$("$P" import prices "$T/np.json" "$T/np.csv" "${K[@]}" 2>&1)"; RC=$?
check u17 "$([ $RC = 0 ] && [ "$(has "$OUT" "Interior door, prehung: \$312.00/EA")" = yes ] && [ "$(grep -cxF "  NOTE: 1 price had none before it: nothing to check it against" <<<"$OUT")" = 1 ] && [ "$(costline "$OUT")" = "  the job cost was \$356,072.98 (8 lines left out of it) and is now \$358,568.98" ] && [ "$(most "$OUT")" = "  most of it: Interior door, prehung +\$2,496.00" ] && echo yes || echo no)" "exit $RC; $(grep -F 'Interior door, prehung:' <<<"$OUT" | tr -s ' '); $(notes "$OUT" | tr -s ' ' | tr '\n' ';') $(costline "$OUT"); $(most "$OUT") (by hand 356,072.98 + 8 x 312.00 = 358,568.98)"

# ---- u18. The quantity the yard changed ----
echo "== u18"
QNOTE="Stud, 2x6: the sheet says 400 EA; the job has 389 EA: the quantity is the job's; the price is taken"
made "$T/qty.csv" "Stud, 2x6=7.00||400"
bring qty "$T/qty.csv" "${K[@]}"
"$P" export supplier "$T/qty.json" "$T/qty-again.csv" >/dev/null 2>&1
AGAIN="$(rows "$T/qty-again.csv" | grep -E '^Stud, 2x6\|' | cut -d'|' -f1-3)"
check u18a "$([ $RC = 0 ] && [ "$(grep -cxF "  NOTE: $QNOTE" <<<"$OUT")" = 1 ] && [ "$(has "$OUT" "Stud, 2x6: \$6.85/EA becomes \$7.00/EA")" = yes ] && [ "$(costline "$OUT")" = "  the job cost was \$358,552.98 and is now \$358,611.33" ] && [ "$AGAIN" = "Stud, 2x6|389|EA" ] && echo yes || echo no)" "exit $RC; $(notes "$OUT" | tr -s ' ' | tr '\n' ';') $(costline "$OUT"); the sheet again: $AGAIN (by hand 389 x 0.15 = 58.35, to 358,611.33; 389 EA)"
check u18b "$([ "$(grep -c 'the sheet says' "$T/true.txt" "$T/four.txt" | grep -vc ':0$')" = 0 ] && echo yes || echo no)" "the sheets as the program wrote them, typed only in their price: no quantity note (u4, u16)"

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
check u19a "$([ $RC = 0 ] && [ "$SHEDROWS" = 21 ] && [ "$(all "$OUT" "  set: 21" "  not used: 0" "Base and trim: no material of that name; set on its 2 lines" "  NOTE: 21 prices had none before them: nothing to check them against")" = yes ] && echo yes || echo no)" "exit $RC; rows $SHEDROWS (by hand 21); $(grep -E 'set: |not used: |Base and trim|had none before' <<<"$OUT" | tr -s ' ' | tr '\n' ';')"
check u19b "$([ -n "$AFTER" ] && python3 -I -c "import sys; sys.exit(0 if abs(float(sys.argv[1]) - 5752.91) <= 0.01 + 1e-9 else 1)" "$AFTER" && [ "$(costline "$OUT" | grep -c '^  the job cost was no figure and is now ')" = 1 ] && [ "$(most "$OUT")" = "  most of it: Lap siding +\$1,728.00; Hardwood flooring +\$1,157.18; Batt insulation +\$576.00" ] && echo yes || echo no)" "$(costline "$OUT"); $(most "$OUT") (by hand 5,752.91, a cent either way the sheet's four places)"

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
one_in space "Stud, 2x6=7.00 ea"
check u20d "$([ $RC = 0 ] && [ "$(has "$OUT" "Stud, 2x6: its price, \"7.00 ea\", is not a figure")" = yes ] && echo yes || echo no)" "7.00 ea: $(grep -F 'Stud, 2x6' <<<"$OUT" | tr -s ' ')"

echo
if [ $FAILS = 0 ]; then echo "unitprice: every point passes"; else echo "unitprice: $FAILS points fail"; exit 1; fi
