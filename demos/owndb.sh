#!/usr/bin/env bash
# The database workbook changed in a spreadsheet and brought back (contract 461D, call 461 point 3): a price typed in it, an
# assembly changed in it, a row taken out or renamed, an empty price. The job, the steps and the figures by hand are in
# demos/owndb.md, written before it was built. Every name and price is made up.
# Run from the root:  demos/owndb.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
all() { for want in "${@:2}"; do [ "$(has "$1" "$want")" = yes ] || { echo "      (not said: $want)" >&2; echo no; return; }; done; echo yes; }
is() { [ "$1" = "$2" ] && echo yes || echo no; }
both() { for x in "$@"; do [ "$x" = yes ] || { echo no; return; }; done; echo yes; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
said() { sed 's/^/    | /' <<<"$1"; }
A=(--status Assumed --source made-up)
job_cost() { grep -E '^  Job cost ' <<<"$("$P" estimate "$1" 2>&1)" | grep -oE '\$[0-9,]+\.[0-9]{2}' | sed -n 1p; }
# The price list's own rows for a material, cells parted by "|".
prices_of() { "$P" export prices "$1" "$T/prices.csv" >/dev/null 2>&1; python3 -I -c 'import csv,sys
for r in csv.reader(open(sys.argv[1])):
    if r[0] == sys.argv[2]: print("|".join(r[:6]))' "$T/prices.csv" "$2"; }

# Change a workbook as a person does, in its cells: `edit <in.xlsx> <out.xlsx> <tab> <what> ...`, each <what> one of
#   set:<row's first cell>[;<heading>=<cell>...]:<heading>=<new>   take:<first cell>[;...]   add:<cell>|<cell>|...
edit() { python3 -I - "$@" <<'PY'
import sys, openpyxl
src, dst, tab, *todo = sys.argv[1:]
wb = openpyxl.load_workbook(src)
ws = wb[tab]
head = [c.value for c in ws[1]]
def rows(who):
    name, *more = who.split(";")
    want = [m.split("=", 1) for m in more]
    found = [r for r in range(2, ws.max_row + 1) if ws.cell(r, 1).value == name and all((ws.cell(r, head.index(h) + 1).value or "") == v for h, v in want)]
    assert len(found) == 1, (who, found)
    return found[0]
for t in todo:
    what, rest = t.split("~", 1)
    if what == "set":
        who, new = rest.split("~", 1)
        h, v = new.split("=", 1)
        ws.cell(rows(who), head.index(h) + 1).value = v or None
    elif what == "take":
        ws.delete_rows(rows(rest))
    elif what == "add":
        after, cells = rest.split("~", 1)
        r = rows(after) + 1
        ws.insert_rows(r)
        for pair in cells.split("|"):
            h, v = pair.split("=", 1)
            ws.cell(r, head.index(h) + 1).value = v
wb.save(dst)
PY
}

# The two assemblies and their materials, in the program's own table.
python3 -I - "$T/assemblies.csv" <<'PY'
import csv, sys
H = ["Assembly", "Goes on", "Cost code", "Code title", "Code scheme", "Code: how sure", "Code: where from", "Line", "Cost type", "Quantity", "Stretch-out", "Stretch-out: how sure", "Stretch-out: where from", "Waste %", "Waste: how sure", "Waste: where from", "Ordered by", "Ordered at", "Whole ones only", "Ordered at: how sure", "Ordered at: where from", "Unit cost", "Unit cost: how sure", "Unit cost: where from", "Made of the element's material", "Off", "Division", "Made of"]
def row(**k):
    k = {a.replace("_", " "): b for a, b in k.items()}
    base = {"Goes on": "Wall", "Code: how sure": "Unknown", "Code: where from": "not coded", "Quantity": "net_area", "Division": "9", "Unit cost: how sure": "Assumed", "Unit cost: where from": "a made-up rate"}
    base.update(k)
    return [base.get(h, "") for h in H]
w = csv.writer(open(sys.argv[1], "w", newline=""), lineterminator="\n")
w.writerow(H)
none = {"Unit cost": "$?/SF", "Unit cost: how sure": "Unknown", "Unit cost: where from": "no price entered"}
w.writerow(row(**{"Assembly": "Tiled wall", "Line": "Wall tile", "Cost type": "Material", "Made of": "Wall tile", **none}))
w.writerow(row(**{"Assembly": "Tiled wall", "Line": "Backer board", "Cost type": "Material", "Waste %": "10", "Waste: how sure": "Assumed", "Waste: where from": "a made-up allowance", "Unit cost": "$1.50/SF"}))
w.writerow(row(**{"Assembly": "Tiled wall", "Line": "Set the tile", "Cost type": "Subcontract", "Unit cost": "$6.00/SF"}))
w.writerow(row(**{"Assembly": "Painted wall", "Line": "Paint", "Cost type": "Material", "Made of": "Paint", **none}))
PY
cat > "$T/list.csv" <<'ROWS'
Material,Bought by,Price,Supplier,How sure,Where from
Wall tile,SF,4.35,Supplier A,Assumed,a made-up quote
Paint,SF,0.40,,Assumed,a made-up list
Grout,bag,,,Unknown,no price entered
ROWS

J="$T/job.json"
SETUP="$({ "$P" new "$J" "Own database (not a real job)" && "$P" import assemblies "$J" "$T/assemblies.csv" && "$P" import prices "$J" "$T/list.csv" --add; } 2>&1)" || { said "$SETUP"; exit 1; }
[ "$(has "$SETUP" "Tiled wall: added")" = yes ] || { said "$SETUP"; echo "FAIL: the assemblies did not come in"; exit 1; }
LEVEL="$(first "$("$P" level "$J" "Main" --elevation "0 ft" --height "8 ft" "${A[@]}")")"
TILED="$(first "$("$P" type "$J" wall "Tiled, 6 in" --thickness "6 in" "${A[@]}")")"
PAINTED="$(first "$("$P" type "$J" wall "Painted, 6 in" --thickness "6 in" "${A[@]}")")"
"$P" set "$J" "Tiled, 6 in" priced_as "Tiled wall" >/dev/null
"$P" set "$J" "Painted, 6 in" priced_as "Painted wall" >/dev/null
W1="$(first "$("$P" wall "$J" "$LEVEL" "$TILED" --points "0,0 25,0" --height "8 ft" "${A[@]}")")"
W2="$(first "$("$P" wall "$J" "$LEVEL" "$PAINTED" --points "0,30 10,30" --height "8 ft" "${A[@]}")")"
"$P" export database "$J" "$T/db.xlsx" >/dev/null
"$P" export database "$J" "$T/db" >/dev/null
sum() { cksum < "$1"; }
fresh() { cp "$J" "$T/$1.json"; echo "$T/$1.json"; }
bring() { "$P" import database "$1" "$2" 2>&1; }

echo "== o0. The workbook brought back as it was written"
C="$(job_cost "$J")"
check o0a "$(is "$C" '$2,432.00')" "job cost $C (by hand \$2,432.00); walls $W1 and $W2"
for as in db.xlsx db; do
  K="$(fresh o0)"; OUT="$(bring "$K" "$T/$as")"
  check "o0b ($as)" "$(both "$(has "$OUT" "in all: 0 set; no row refused")" "$(is "$(sum "$K")" "$(sum "$J")")")" "$(grep -F 'in all:' <<<"$OUT"); the job byte for byte"
  check "o0c ($as)" "$([ "$(has "$OUT" "not in the tab")" = no ] && echo yes || echo no)" "nothing said to be missing"
done

echo "== o1. A price typed in it"
edit "$T/db.xlsx" "$T/o1.xlsx" Prices "set~Wall tile;Supplier=~Price=5"
K="$(fresh o1)"; OUT="$(bring "$K" "$T/o1.xlsx")"; said "$(grep -F 'Wall tile' <<<"$OUT")"
C="$(job_cost "$K")"; ROWS="$(prices_of "$K" "Wall tile")"
check o1a "$(is "$C" '$2,562.00')" "job cost $C (by hand 2,432.00 + 200 x 0.65 = \$2,562.00)"
check o1b "$(has "$ROWS" "Wall tile|SF|5||Assumed|the database workbook")" "$(sed -n 1p <<<"$ROWS")"
check o1c "$(both "$(has "$ROWS" "Wall tile|SF|4.35|Supplier A|Assumed|a made-up quote")" "$([ "$(has "$ROWS" "Supplier A's price list")" = no ] && echo yes || echo no)")" "$(sed -n 2p <<<"$ROWS")"
B="$(sum "$K")"; OUT="$(bring "$K" "$T/o1.xlsx")"
check o1d "$(both "$(has "$OUT" "in all: 0 set; no row refused")" "$(is "$(sum "$K")" "$B")")" "the same workbook again: $(grep -F 'in all:' <<<"$OUT"); the job byte for byte"

echo "== o2. How sure"
edit "$T/db.xlsx" "$T/o2.xlsx" Prices "set~Wall tile;Supplier=~Price=5" "set~Wall tile;Supplier=~How sure=Known" "set~Paint~Price=0.50" "set~Paint~How sure=" "set~Grout~Price=18"
K="$(fresh o2)"; OUT="$(bring "$K" "$T/o2.xlsx")"
R1="$(prices_of "$K" "Wall tile" | sed -n 1p)"; R2="$(prices_of "$K" Paint)"; R3="$(prices_of "$K" Grout)"
check o2a "$(is "$R1" "Wall tile|SF|5||Known|the database workbook")" "says Known: $R1"
check o2b "$(is "$R2" "Paint|SF|0.5||Assumed|the database workbook")" "says nothing: $R2"
check o2c "$(is "$R3" "Grout|bag|18||Assumed|the database workbook")" "a first price: $R3"

echo "== o3. A supplier's row"
edit "$T/db.xlsx" "$T/o3.xlsx" Prices "set~Wall tile;Supplier=Supplier A~Price=4.20"
K="$(fresh o3)"; OUT="$(bring "$K" "$T/o3.xlsx")"; ROWS="$(prices_of "$K" "Wall tile")"; C="$(job_cost "$K")"
check o3 "$(both "$(has "$ROWS" "Wall tile|SF|4.2|Supplier A|Assumed|")" "$(has "$ROWS" "Wall tile|SF|4.35||Assumed|Supplier A's price list: a made-up quote")" "$(is "$C" '$2,432.00')")" "$(sed -n 2p <<<"$ROWS"); job cost $C"

echo "== o4. An assembly changed in it: a waste, 10 to 20"
edit "$T/db.xlsx" "$T/o4.xlsx" Assemblies "set~Tiled wall;Line=Backer board~Waste %=20"
K="$(fresh o4)"; OUT="$(bring "$K" "$T/o4.xlsx")"; said "$(sed -n '/the tab Assemblies/,/the tab Prices/p' <<<"$OUT" | sed '$d')"
C="$(job_cost "$K")"
check o4a "$(is "$C" '$2,462.00')" "job cost $C (by hand 2,432.00 + 200 x 0.10 x 1.50 = \$2,462.00)"
check o4b "$(all "$OUT" "Tiled wall: 1 row changed, 2 as they were" "Backer board: Waste % 10 becomes 20" "1 wall priced with it follows" "in all: 1 set; no row refused")" "what changed, before and after"
check o4c "$([ "$(has "$OUT" "Set the tile")" = no ] && [ "$(has "$OUT" "nothing wrong")" = no ] && echo yes || echo no)" "the rows with nothing wrong are not listed"
W="$(fresh o4w)"
W3="$(first "$("$P" wall "$W" "$LEVEL" "$TILED" --points "0,60 25,60" --height "8 ft" "${A[@]}")")"
"$P" set "$W" "$W3" waste 15 --line "Backer board" --status Known --source "typed on the wall" >/dev/null
C0="$(job_cost "$W")"; OUT="$(bring "$W" "$T/o4.xlsx")"; C="$(job_cost "$W")"
check o4d "$(both "$(is "$C0" '$4,847.00')" "$(is "$C" '$4,877.00')")" "with $W3: $C0 becomes $C (by hand \$4,847.00 and \$4,877.00)"
check o4e "$(both "$(has "$OUT" "$W3")" "$(has "$OUT" "keeps its own waste, 15 %")")" "$(grep -F 'keeps its own' <<<"$OUT" | tr -s ' ')"
B="$(sum "$K")"; OUT="$(bring "$K" "$T/o4.xlsx")"
check o4f "$(both "$(has "$OUT" "in all: 0 set; no row refused")" "$(is "$(sum "$K")" "$B")")" "the same workbook again: $(grep -F 'in all:' <<<"$OUT"); the job byte for byte"

echo "== o5. A row added to it and a row taken out of it"
edit "$T/db.xlsx" "$T/o5.xlsx" Assemblies "add~Tiled wall;Line=Set the tile~Assembly=Tiled wall|Goes on=Wall|Code: how sure=Unknown|Code: where from=not coded|Line=Seal the tile|Cost type=Subcontract|Quantity=net_area|Unit cost=\$0.50/SF|Division=9" "take~Tiled wall;Line=Set the tile"
K="$(fresh o5)"; OUT="$(bring "$K" "$T/o5.xlsx")"; said "$(sed -n '/the tab Assemblies/,/the tab Prices/p' <<<"$OUT" | sed '$d')"; C="$(job_cost "$K")"
check o5a "$(is "$C" '$1,332.00')" "job cost $C (by hand 2,432.00 + 100.00 - 1,200.00 = \$1,332.00)"
check o5b "$(all "$OUT" "Tiled wall: 1 row added, 1 row taken out, 2 as they were" "Seal the tile: added" "Set the tile: taken out")" "both rows named"

echo "== o6. A row taken out, and a row renamed"
edit "$T/db.xlsx" "$T/o6a.xlsx" Prices "take~Grout"
K="$(fresh o6a)"; OUT="$(bring "$K" "$T/o6a.xlsx")"
check o6a "$(both "$(has "$OUT" "Grout is in the job and not in the tab: left as it is")" "$(is "$(sum "$K")" "$(sum "$J")")")" "$(grep -F 'not in the tab' <<<"$OUT" | tr -s ' ')"
edit "$T/db.xlsx" "$T/o6b.xlsx" Prices "set~Paint~Material=Wall paint"
K="$(fresh o6b)"; OUT="$(bring "$K" "$T/o6b.xlsx")"; C="$(job_cost "$K")"
check o6b "$(both "$(all "$OUT" "Paint is in the job and not in the tab: left as it is" "Wall paint is new beside Paint: 1 line stays on Paint")" "$(is "$C" '$2,432.00')")" "$(grep -F 'not in the tab' <<<"$OUT" | tr -s ' '); job cost $C"

echo "== o7. An empty price"
edit "$T/db.xlsx" "$T/o7a.xlsx" Prices "set~Wall tile;Supplier=~Price=" "set~Paint~Price=0.50"
K="$(fresh o7a)"; OUT="$(bring "$K" "$T/o7a.xlsx")"; C="$(job_cost "$K")"; R="$(prices_of "$K" "Wall tile" | sed -n 1p)"
said "$(grep -E 'row [0-9]+:|in all' <<<"$OUT")"
check o7a "$(both "$(has "$OUT" "Wall tile: its price is empty; for no price, write Unknown")" "$(has "$OUT" "1 row refused")" "$(is "$C" '$2,440.00')" "$(has "$R" "|4.35|")")" "job cost $C (by hand 2,432.00 + 80 x 0.10 = \$2,440.00); $R"
edit "$T/db.xlsx" "$T/o7b.xlsx" Prices "set~Wall tile;Supplier=~Price=Unknown"
K="$(fresh o7b)"; OUT="$(bring "$K" "$T/o7b.xlsx")"; R="$(prices_of "$K" "Wall tile" | sed -n 1p)"
check o7b "$(is "$R" "Wall tile|SF|||Unknown|the database workbook")" "Unknown written: $R"

echo "== o8. A row that cannot be read"
edit "$T/db.xlsx" "$T/o8.xlsx" Assemblies "set~Tiled wall;Line=Backer board~Waste %=plenty"
K="$(fresh o8)"; OUT="$(bring "$K" "$T/o8.xlsx")"; RC=$?; said "$OUT"
check o8 "$(both "$([ $RC != 0 ] && echo yes || echo no)" "$(has "$OUT" "plenty")" "$(has "$OUT" "2 other rows have nothing wrong")" "$([ "$(has "$OUT" "nothing wrong with this row")" = no ] && echo yes || echo no)" "$(is "$(sum "$K")" "$(sum "$J")")")" "refused, the job byte for byte; the other rows counted"

echo
if [ $FAILS = 0 ]; then echo "owndb: every point passed"; else echo "owndb: $FAILS failed"; exit 1; fi
