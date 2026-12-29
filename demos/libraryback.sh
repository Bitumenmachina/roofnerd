#!/usr/bin/env bash
# An assembly library brought in by its headings' names and brought back changed (contract 543R, call 543): the figures
# are worked by hand in demos/libraryback.md, written before it was built. Every name and price is made up.
# Run from the root:  demos/libraryback.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
# It needs Python 3 with openpyxl.
set -uo pipefail
cd "$(dirname "$0")/.."
python3 -c "import openpyxl" 2>/dev/null || { echo "demos/libraryback.sh needs Python 3 with openpyxl, which is not installed"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { if [ "$2" = "$3" ]; then check "$1" yes "$4 $2"; else check "$1" no "$4 $2, by hand $3"; fi; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
K=(--status Known --source made-up)
# The assembled sample, for point 8, takes over a minute to make: begun now, and waited for there.
"$P" sixteen "$T/s.json" --assembled >/dev/null & SAMPLE=$!

# One table maker: the three lines, with what a point changes. make <out> <mode>
make() {
  python3 - "$T/$1" "$2" <<'PY'
import csv, sys, openpyxl
out, mode = sys.argv[1:]
full = ["Assembly", "Goes on", "Cost code", "Code title", "Code scheme", "Code: how sure", "Code: where from", "Line", "Cost type", "Quantity", "Stretch-out", "Stretch-out: how sure", "Stretch-out: where from", "Waste %", "Waste: how sure", "Waste: where from", "Ordered by", "Ordered at", "Whole ones only", "Ordered at: how sure", "Ordered at: where from", "Unit cost", "Unit cost: how sure", "Unit cost: where from", "Made of the element's material", "Off", "Division", "Made of"]
def line(name, kind, quantity, waste, price):
    r = {"Assembly": "Shop wall", "Goes on": "Wall", "Code: how sure": "Unknown", "Code: where from": "not coded", "Line": name, "Cost type": kind, "Quantity": quantity, "Unit cost": price, "Unit cost: how sure": "Known", "Unit cost: where from": "made-up", "Division": "9"}
    if waste != "":
        r.update({"Waste %": waste, "Waste: how sure": "Assumed", "Waste: where from": "made-up"})
    return r
rows = [line("Drywall", "Material", "net_area", "10", "$0.55/SF"), line("Studs", "Material", "plan_length / 1.333", "5", "$4.50/LF"), line("Hang and tape", "Subcontract", "plan_length", "", "$12.00/LF")]
head, formats = full, {}
if mode == "six":
    head = ["Unit cost", "Line", "Quantity", "Goes on", "Cost type", "Assembly"]
    rows[0]["Quantity"], rows[1]["Quantity"] = "net_area * 1.10", "plan_length / 1.333 * 1.05"
elif mode == "percent":
    rows[0]["Waste %"], rows[1]["Waste %"] = "10%", "5 %"
elif mode in ("cell-percent", "cell-figure"):
    rows[0]["Waste %"] = 0.10
    formats["Waste %"] = "0%" if mode == "cell-percent" else "General"
elif mode == "blank-code":
    for r in rows: r["Code: how sure"] = r["Code: where from"] = ""
elif mode in ("money", "money-each", "money-none"):
    rows[0]["Unit cost"] = 0.55
    formats["Unit cost"] = '"$"0.00"/EA"' if mode == "money-each" else '"$"0.00'
    if mode == "money-none": rows[0]["Quantity"] = "wall face"
elif mode == "labor":
    rows[2]["Cost type"] = "Labor"
elif mode == "unit":
    rows[1]["Unit cost"] = "$4.50/EA"
elif mode == "notes":
    head = full[:9] + ["Notes"] + full[9:]
    rows[0]["Notes"] = "hung long way"
table = [head] + [[r.get(h, "") for h in head] for r in rows]
if out.endswith(".xlsx"):
    book = openpyxl.Workbook(); sheet = book.active
    for r in table: sheet.append([c if c != "" else None for c in r])
    for h, f in formats.items(): sheet.cell(row=2, column=head.index(h) + 1).number_format = f
    book.save(out)
else:
    csv.writer(open(out, "w", newline="")).writerows(table)
PY
}
# A job with the wall in it and nothing on it.
"$P" new "$T/wall.json" "A made-up wall (not a real job)" >/dev/null
W="$T/wall.json"
LEVEL="$(first "$("$P" level "$W" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
TYPE="$(first "$("$P" type "$W" wall "Shop, 6 in" --thickness "6 in" "${K[@]}")")"
WALL="$(first "$("$P" wall "$W" "$LEVEL" "$TYPE" --points "0,0 20,0" --height "9 ft" "${K[@]}")")"
DOOR="$(first "$("$P" type "$W" door "3 by 7" --width "3 ft" --height "7 ft" "${K[@]}")")"
"$P" door "$W" "$WALL" "$DOOR" --offset "5 ft" --sill "0 ft" "${K[@]}" >/dev/null || { echo "FAIL setup: the door"; exit 1; }
cost() { "$P" estimate "$1" 2>&1 | awk '/^ *Job cost/ {gsub("~", ""); print $3; exit}'; }
# bring <table>: into a fresh copy of the wall's job, the assembly put on the wall where it came in; OUT and COST.
bring() {
  cp "$W" "$T/j.json"
  OUT="$("$P" import assemblies "$T/j.json" "$T/$1" 2>&1)"
  "$P" apply "$T/j.json" "$WALL" "Shop wall" --source made-up >/dev/null 2>&1
  COST="$(cost "$T/j.json")"
}

echo "== 1. Six columns, in another order =="
make six.csv six; bring six.csv
is 1a "$COST" '$407.09' "the job cost"
is 1b "$(grep -c 'NOTE: it has no column' <<<"$OUT")" 1 "times the missing columns are said"
has 1c "$OUT" '"Waste %"'
has 1d "$OUT" "Assumed, from six.csv"
has 1e "$("$P" estimate "$T/j.json")" '~$0.55/SF'

echo "== 2. A builder's own headings =="
printf 'Assembly,Part,Quantity,Unit,Waste %%,Unit Cost,Labor\nShop wall,Drywall,1,SF,10,0.55,0.60\n' > "$T/own.csv"
bring own.csv
for h in "Goes on" "Line" "Cost type"; do has "2 lacks $h" "$OUT" "no \"$h\" ("; done
for h in Assembly Quantity "Unit cost"; do hasnt "2 has $h" "$OUT" "no \"$h\" ("; done
has "2 not read" "$OUT" '"Part", "Unit", "Labor"'

echo "== 3. A percentage as people write it =="
make bare.csv plain; bring bare.csv; is 3a "$COST" '$407.09' "10:"
make percent.csv percent; bring percent.csv; is 3b "$COST" '$407.09' "10%:"
make cell.xlsx cell-percent; bring cell.xlsx; is 3c "$COST" '$407.09' "0.10 shown 10%:"
make figure.xlsx cell-figure; bring figure.xlsx; is 3d "$COST" '$398.43' "0.10 the figure:"
has 3e "$OUT" "row 2: waste 0.1 was read as 0.1%"

echo "== 4. No cost code =="
make code.csv blank-code; bring code.csv; is 4 "$COST" '$407.09' "with the code and its how sure blank:"

echo "== 5. A money cell =="
make money.xlsx money; bring money.xlsx; is 5a "$COST" '$407.09' "0.55 shown \$0.55:"
has 5b "$OUT" 'row 2 $0.55/SF'
make each.xlsx money-each; bring each.xlsx
has 5c "$OUT" "row 2: Shop wall: its line \"Drywall\": its unit cost is by the EA and the line is in SF"
make none.xlsx money-none; bring none.xlsx
has 5d "$OUT" 'write it "$0.55/SF"'

echo "== 6. A fault on its own row =="
make labor.csv labor; bring labor.csv
has 6a "$OUT" 'row 4: Shop wall: its line "Hang and tape": Labor is by the hour'
is 6b "$(grep -c 'by the hour' <<<"$OUT")" 1 "times it is said"
has 6c "$OUT" "row 2: Shop wall: nothing wrong with this row"
hasnt 6d "$OUT" "--line"
hasnt 6e "$OUT" "set <thing>"
make unit.csv unit; bring unit.csv
has 6f "$OUT" 'row 3: Shop wall: its line "Studs": its unit cost is by the EA and the line is in LF'
is 6g "$(grep -c 'by the EA' <<<"$OUT")" 1 "times it is said"

echo "== 7. A waste raised and brought back =="
make seven.csv plain; bring seven.csv
"$P" export assemblies "$T/j.json" "$T/out.csv" >/dev/null
python3 - "$T/out.csv" "$T/raised.csv" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1])))
at = rows[0].index("Waste %")
assert rows[1][at] == "10", rows[1]
rows[1][at] = "20"
csv.writer(open(sys.argv[2], "w", newline="")).writerows(rows)
PY
OUT="$("$P" import assemblies "$T/j.json" "$T/raised.csv" 2>&1)"
has 7a "$OUT" "Drywall: Waste % 10 becomes 20"
has 7b "$OUT" "it was left as it is"
has 7c "$OUT" "import assemblies $T/j.json $T/raised.csv --change"
is 7d "$(cost "$T/j.json")" '$407.09' "left, the job cost"
OUT="$("$P" import assemblies "$T/j.json" "$T/raised.csv" --change 2>&1)"
has 7e "$OUT" "Drywall: Waste % 10 becomes 20"
has 7f "$OUT" 'the job cost was $407.09 and is now $415.83'
is 7g "$(cost "$T/j.json")" '$415.83' "changed, the job cost"
cp "$T/j.json" "$T/once.json"
OUT="$("$P" import assemblies "$T/j.json" "$T/raised.csv" --change 2>&1)"
has 7h "$OUT" 'the job cost is as it was: $415.83'
if cmp -s "$T/j.json" "$T/once.json"; then check 7i yes "the same file again changes nothing"; else check 7i no "the same file again changed the job"; fi
has 7j "$("$P" import items "$T/j.json" starter --change 2>&1)" "does not take --change"

echo "== 8. The program's own library, turned about =="
wait "$SAMPLE" || check 8 no "the assembled sample"
"$P" export assemblies "$T/s.json" "$T/lib.csv" >/dev/null
is 8a "$(python3 -c 'import csv,sys; print(len(list(csv.reader(open(sys.argv[1]))))-1)' "$T/lib.csv")" 298 "rows"
python3 - "$T/lib.csv" "$T/turned.csv" "$T/three.csv" <<'PY'
import csv, random, sys
rows = list(csv.reader(open(sys.argv[1])))
order = list(range(len(rows[0])))
random.Random(543).shuffle(order)
csv.writer(open(sys.argv[2], "w", newline="")).writerows([[r[i] if i < len(r) else "" for i in order] for r in rows])
gone = {rows[0].index(h) for h in ("Code title", "Waste: where from", "Unit cost: how sure")}
order = [i for i in order if i not in gone]
csv.writer(open(sys.argv[3], "w", newline="")).writerows([[r[i] if i < len(r) else "" for i in order] for r in rows])
PY
for f in lib turned three; do
  "$P" new "$T/$f.json" "Empty (not a real job)" >/dev/null
  OUT="$("$P" import assemblies "$T/$f.json" "$T/$f.csv" 2>&1)"
  has "8 $f" "$OUT" "not used: 0"
  "$P" export assemblies "$T/$f.json" "$T/$f-again.csv" >/dev/null 2>&1
done
cmp -s "$T/lib.csv" "$T/lib-again.csv" && check 8b yes "in order: row for row the same" || check 8b no "in order: not the same"
cmp -s "$T/lib.csv" "$T/turned-again.csv" && check 8c yes "turned about: the same" || check 8c no "turned about: not the same"
for h in "Code title" "Waste: where from" "Unit cost: how sure"; do has 8d "$OUT" "\"$h\""; done

echo "== 9. A column there is no place for =="
make notes.csv notes; bring notes.csv
has 9a "$OUT" 'not read: the column "Notes"'
is 9b "$COST" '$407.09' "the job cost"

[ "$FAILS" = 0 ] && echo "PASS: all" || { echo "FAIL: $FAILS"; exit 1; }
