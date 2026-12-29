#!/usr/bin/env bash
# An awarded bid is in the price (call 538, contract 538G); the figures are in demos/awardcarried.md, worked by hand before it
# was built. Every name and price is made up.
# Run from the root:  demos/awardcarried.sh   BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
# a7 needs Python 3 with openpyxl, and LibreOffice (soffice).
set -uo pipefail
cd "$(dirname "$0")/.."
python3 -c "import openpyxl" 2>/dev/null || { echo "demos/awardcarried.sh needs Python 3 with openpyxl, which is not installed"; exit 2; }
command -v soffice >/dev/null || { echo "demos/awardcarried.sh needs LibreOffice (soffice), which is not installed"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
# Point $1: every word after $2 is in the text $2.
has() { local p="$1" text="$2" w; shift 2; for w in "$@"; do if grep -qF -- "$w" <<<"$text"; then check "$p" yes "says \"$w\""; else check "$p" no "does not say \"$w\": $(tr -s ' \n' ' ' <<<"$text" | cut -c1-300)"; fi; done; }
is() { if [ "$2" = "$3" ]; then check "$1" yes "$4 $2"; else check "$1" no "$4 $2, by hand $3"; fi; }
# A row of the recap or of the divisions, its first figure.
# The estimate of a job, worked once for as long as the job stands as it is.
est() { local sum; sum="$T/$(cksum < "$1" | tr " " -).est"; [ -f "$sum" ] || "$P" estimate "$1" > "$sum"; cat "$sum"; }
row() { est "$1" | grep -E "^ +$2 " | tail -1 | grep -oE '\$[0-9,]+\.[0-9]{2}' | head -1; }
price() { is "$1" "$(row "$2" PRICE)" "$3" "price"; }
S=(--status Known --source signed)
# The plumbing request filled in: $1 is lump (one Total) or rows (twice our figure a row, the water heater blank).
fill() { python3 -I - "$1" "$2" "$3" "$T/est.csv" <<'PY'
import csv, sys
how, src, dst, ours = sys.argv[1:]
rows = list(csv.reader(open(src, encoding="utf-8-sig")))
h = next(i for i, r in enumerate(rows) if r and r[0] == "Ref")
at = rows[h].index("Amount")
if how == "lump":
    next(r for r in rows if r and r[0] == "Total")[1] = "18500"
else:
    est = list(csv.DictReader(open(ours, encoding="utf-8-sig")))
    for r in rows[h + 1:]:
        if not any(r): break
        a = next(e for e in est if (e["Element"], e["Line"]) == (r[1], r[2]))["Amount"]
        r[at] = "" if r[1] == "water heater" else "%.2f" % (2 * float(a))
csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(rows)
PY
}
bid_of() { "$P" bids "$1" | grep -F "$2 (" | grep -oE 'bid-[0-9]+' | head -1; }

H="$T/h.json"; "$P" sixteen "$H" >/dev/null
"$P" export estimate "$H" "$T/est.csv" >/dev/null
"$P" export subcontractor "$H" "$T/pl.csv" --system Plumbing >/dev/null
"$P" export subcontractor "$H" "$T/d15.csv" --division 15 >/dev/null
fill lump "$T/pl.csv" "$T/lump.csv"; fill rows "$T/pl.csv" "$T/rows.csv"; fill lump "$T/d15.csv" "$T/lump15.csv"
OURS="$(python3 -I - "$T/pl.csv" "$T/est.csv" <<'PY'
import csv, sys
from decimal import Decimal as D
rows = list(csv.reader(open(sys.argv[1], encoding="utf-8-sig"))); est = list(csv.DictReader(open(sys.argv[2], encoding="utf-8-sig")))
h = next(i for i, r in enumerate(rows) if r and r[0] == "Ref"); on = []
for r in rows[h + 1:]:
    if not any(r): break
    on.append((r[1], r[2]))
print(len(on), sum(D(e["Amount"] or 0) for e in est if (e["Element"], e["Line"]) in on))
PY
)"
is a0 "$OURS" "96 9453.94" "the plumbing request's lines and our figures for them:"
price a0 "$H" "\$468,909.98"

echo "== a1: a lump sum awarded"
J="$T/a1.json"; cp "$H" "$J"; "$P" import bid "$J" "$T/lump.csv" --from "Test Pipe Co" >/dev/null; B="$(bid_of "$J" "Test Pipe Co")"
est "$J" > "$T/before.txt"; cp "$J" "$T/submitted.json"
SAID="$("$P" award "$J" "$B" "${S[@]}" 2>&1)"
has a1 "$SAID" "Awarded (signed)" "in the price: \$18,500.00 in place of our ~\$9,453.94, 96 lines" "the price was ~\$468,909.98 and is ~\$479,656.70"
price a1 "$J" "\$479,656.70"
is a1 "$(row "$J" "Job cost")" "\$403,751.43" "job cost"
is a1 "$(row "$J" "Overhead at 10%")" "\$40,375.14" "overhead"
is a1 "$(row "$J" "Profit at 8%")" "\$35,530.13" "profit"
is a1 "$(row "$J" "15 Mechanical")" "\$36,077.80" "Division 15"
is a1 "$(row "$J" "Subcontract")" "\$151,953.28" "Subcontract"
EST="$(est "$J")"
has a1 "$(head -6 <<<"$EST")" "Test Pipe Co, system Plumbing: awarded, in the price: \$18,500.00; our estimate ~\$9,453.94"
has a1 "$EST" "Awarded bid, Test Pipe Co" "in no total: an awarded bid carries it" "95 lines" "96 lines under an awarded bid, in no total"
has a1 "$("$P" bids "$J")" "~\$9,453.94" "Awarded (signed), in the price"
"$P" export pm "$J" "$T/a1.csv" >/dev/null; has a1 "$(cat "$T/a1.csv")" "awarded, in the price: \$18,500.00; our estimate ~\$9,453.94" "Awarded bid, Test Pipe Co"

echo "== a2: awarded, beside the price"
K="$T/a2.json"; cp "$T/submitted.json" "$K"
BESIDE="awarded, not in the price: \$18,500.00 against our ~\$9,453.94"
has a2 "$("$P" award "$K" "$B" "${S[@]}" --beside 2>&1)" "Awarded (signed)" "$BESIDE"
price a2 "$K" "\$468,909.98"; is a2 "$(row "$K" "Job cost")" "\$394,705.37" "job cost"
EST="$(est "$K")"; has a2 "$(head -6 <<<"$EST")" "$BESIDE"
is a2 "$(grep -vF "$BESIDE" <<<"$EST" | grep -c .)" "$(grep -c . "$T/before.txt")" "but for that line, lines of the estimate as before:"
"$P" export pm "$K" "$T/a2.csv" >/dev/null; has a2 "$(cat "$T/a2.csv")" "$BESIDE"
"$P" export page "$K" "$T/a2.html" --for pm >/dev/null; has a2 "$(cat "$T/a2.html")" "$BESIDE"

echo "== a3: by the row, one left out"
R="$T/a3.json"; cp "$H" "$R"; "$P" import bid "$R" "$T/rows.csv" --from "Row Pipe Co" >/dev/null
SAID="$("$P" award "$R" "$(bid_of "$R" "Row Pipe Co")" "${S[@]}" 2>&1)"
has a3 "$SAID" "in the price: \$14,707.88 in place of our ~\$7,353.94, 95 lines" "ours in the price, not in the bid: water heater: Set and connected"
is a3 "$(row "$R" "Job cost")" "\$402,059.31" "job cost"
has a3 "$(head -6 <<<"$(est "$R")")" "ours in the price, not in the bid: water heater: Set and connected"

echo "== a4: declined, and a new sheet"
cp "$J" "$T/a4.json"; SAID="$("$P" decline "$T/a4.json" "$B" --status Known --source "by phone" 2>&1)"
has a4 "$SAID" "the price was ~\$479,656.70 and is ~\$468,909.98"
if est "$T/a4.json" | cmp -s - "$T/before.txt"; then check a4 yes "the estimate is as it was, to the letter"; else check a4 no "the estimate is not as it was"; fi
cp "$J" "$T/a4b.json"; SAID="$("$P" import bid "$T/a4b.json" "$T/lump.csv" --from "Test Pipe Co" 2>&1)"
has a4 "$SAID" "this one is Submitted" "the price was ~\$479,656.70 and is ~\$468,909.98"
price a4 "$T/a4b.json" "\$468,909.98"

echo "== a5: one award to a piece of work"
D="$T/a5.json"; cp "$J" "$D"; "$P" import bid "$D" "$T/lump.csv" --from "Second Pipe Co" >/dev/null; "$P" import bid "$D" "$T/lump15.csv" --from "Mech Co" >/dev/null
cp "$D" "$T/a5.was"
for who in "Second Pipe Co" "Mech Co"; do
  if SAID="$("$P" award "$D" "$(bid_of "$D" "$who")" "${S[@]}" 2>&1)"; then check a5 no "$who was awarded as well"; else has a5 "$SAID" "Test Pipe Co ($B)" "decline it first"; fi
done
if cmp -s "$D" "$T/a5.was"; then check a5 yes "the job is as it was"; else check a5 no "the job was changed"; fi
"$P" decline "$D" "$B" --status Known --source "by phone" >/dev/null
has a5 "$("$P" award "$D" "$(bid_of "$D" "Second Pipe Co")" "${S[@]}" 2>&1)" "the price was ~\$468,909.98 and is ~\$479,656.70"

echo "== a6: the saved job"
python3 -I - "$T/submitted.json" "$T/old.json" <<'PY'
import sys
t = open(sys.argv[1], encoding="utf-8").read(); n = t.count('"status": "Submitted"'); assert n == 1, n
open(sys.argv[2], "w", encoding="utf-8").write(t.replace('"status": "Submitted"', '"status": "Awarded",\n"decided": {"status": "Known", "source": "signed"}'))
PY
price a6 "$T/old.json" "\$468,909.98"; has a6 "$(est "$T/old.json" | head -6)" "$BESIDE"
is a6 "$(grep -c '"carried": true' "$J") $(grep -c '"carried"' "$K")" "1 0" "\"carried\" in the job with it in the price, and in the one beside:"
has a6 "$("$P" check "$J")" "2 things found"
price a6 "$J" "\$479,656.70"

echo "== a7: the workbook, worked again"
mkdir -p "$T/office/user" "$T/again"
cat > "$T/office/user/registrymodifications.xcu" <<'XCU'
<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry" xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
<item oor:path="/org.openoffice.Office.Calc/Formula/Load"><prop oor:name="OOXMLRecalcMode" oor:op="fuse"><value>0</value></prop></item>
</oor:items>
XCU
"$P" export estimate "$J" "$T/w.xlsx" >/dev/null
soffice "-env:UserInstallation=file://$T/office" --headless --convert-to xlsx --outdir "$T/again" "$T/w.xlsx" >/dev/null 2>&1
cell() { python3 -I -c '
import sys, openpyxl
rows = openpyxl.load_workbook(sys.argv[1], data_only=True)[sys.argv[2]].iter_rows(values_only=True)
print("%.2f" % next(r[1] for r in rows if r and r[0] == sys.argv[3]))' "$T/again/w.xlsx" "$1" "$2" 2>&1 | tail -1; }
is a7 "$(cell Recap Price)" "479656.70" "the Price cell"
is a7 "$(cell Recap "Job cost")" "403751.43" "the Job cost cell"
is a7 "$(cell Divisions "15 Mechanical")" "36077.80" "Division 15"

echo; if [ "$FAILS" = 0 ]; then echo "awardcarried: every point passes"; else echo "awardcarried: $FAILS FAIL"; exit 1; fi
