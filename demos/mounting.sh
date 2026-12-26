#!/usr/bin/env bash
# Mounting heights are the builder's table (contract 493H): out in the workbook of tables, changed, and back. The figures are
# worked by hand in demos/mounting.md, written before it was built. Every job, name and size is made up.
# Run from the root:  demos/mounting.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
all() { local text="$1" w; shift; for w in "$@"; do [ "$(has "$text" "$w")" = yes ] || { echo no; return; }; done; echo yes; }
TAB="mounting heights.csv"
J="$T/j.json"
# How high a thing's foot is, in feet to six places, how sure, and where from: out of the saved job.
up() {
  python3 -I - "$1" "$2" <<'PY'
import json, sys
for e in json.load(open(sys.argv[1]))["data"]:
    if e["path"].split("/")[-1] == sys.argv[2]:
        o = e["attributes"]["pl::placed"]["offset"]
        v = o["value"]
        ft = v[0] + v[1] / 12 if isinstance(v, list) else v / 12 if o["unit"] == "in" else v
        print(f"{ft:.6f}", o["status"], o["source"])
PY
}
# The kinds the job holds a height of its own for.
own() {
  python3 -I - "$1" <<'PY'
import json, sys
print(" ".join(k for e in json.load(open(sys.argv[1]))["data"] for k in e.get("attributes", {}).get("pl::mounting", {})) or "none")
PY
}
put() { "$P" place "$J" "$LV" "$1" --at "$2" "${@:3}" --status Known --source "made-up plan" | grep -oE '^[a-z]+-[0-9]{4}'; }

"$P" new "$J" "Mounting heights (not a real job)" >/dev/null
"$P" import items "$J" starter >/dev/null
LV="$("$P" storey "$J" Ground --elevation "0 ft" --height "9 ft" --status Known --source "made-up plan" | grep -oE 'level-[0-9]{4}|storey-[0-9]{4}' | head -1)"

echo "== m1. In the open =="
"$P" export database "$J" "$T/a" >/dev/null 2>&1
SAID="$("$P" export database "$J" "$T/a.xlsx" 2>&1)"
check m1 "$([ "$(has "$SAID" ", Mounting heights 4")" = yes ] && cmp -s "$T/a/$TAB" library/mounting-heights.csv && [ "$(wc -l < "$T/a/$TAB")" = 5 ] && echo yes || echo no)" "$(sed 's/^wrote [^:]*: //' <<<"$SAID")"

echo "== m2. A thing set down with no height said =="
PB="$(put "Panelboard, 200 A" "5,5")"
GOT="$(for i in "Panelboard, 200 A" "Duplex receptacle" Switch Thermostat; do up "$J" "$(put "$i" "9,5")" | cut -d' ' -f1,2; done | tr '\n' ';')"
SAIDUP="$(up "$J" "$(put Switch "9,5" --offset "4 ft")")"
check m2 "$([ "$GOT" = "3.500000 Assumed;1.312500 Assumed;3.625000 Assumed;4.799479 Assumed;" ] && [ "$SAIDUP" = "4.000000 Known made-up plan" ] && echo yes || echo no)" "$GOT a height said: $SAIDUP (by hand 3.5, 1.3125, 3.625, 4.799479; 4)"

echo "== m3. Nothing changed, nothing saved =="
cp "$J" "$T/before.json"
SAID="$("$P" import database "$J" "$T/a.xlsx" 2>&1)"
check m3 "$([ "$(all "$SAID" "the tab Mounting heights: 4 rows" "in all: 0 set; no row refused")" = yes ] && cmp -s "$J" "$T/before.json" && [ "$(grep -c 'pl::mounting' "$J")" = 0 ] && echo yes || echo no)" "$(tail -1 <<<"$SAID")"

echo "== m4. A height changed, a kind added =="
mkdir -p "$T/one"
{ sed 's/^panelboard,.*/panelboard,top 5 ft 6 in up,Known,"our own, made-up"/' "$T/a/$TAB" 2>/dev/null; echo 'tank,center 4 ft up,Assumed,made-up'; } > "$T/one/$TAB"
SAID="$("$P" import database "$J" "$T/one" 2>&1)"
WAS="$(up "$J" "$PB")"; NOW="$(up "$J" "$(put "Panelboard, 200 A" "12,5")")"; HEATER="$(up "$J" "$(put "Water heater, 50 gal" "14,5")")"
check m4 "$([ "$(all "$SAID" "panelboard: top 6 ft up becomes top 5 ft 6 in up" "tank: center 4 ft up" "5 heights read; things already set keep theirs")" = yes ] && [ "${WAS%% *}" = 3.500000 ] && [ "$NOW" = "3.000000 Known our own, made-up" ] && [ "$HEATER" = "1.500000 Assumed made-up" ] && [ "$(own "$J")" = "panelboard tank" ] && echo yes || echo no)" "before: $WAS; after: $NOW; heater: $HEATER; its own rows: $(own "$J") (by hand 3.5, 3, 1.5)"

echo "== m5. Out and back whole =="
"$P" export database "$J" "$T/b.xlsx" >/dev/null 2>&1; "$P" export database "$J" "$T/b" >/dev/null 2>&1
"$P" new "$T/k.json" "Another (not a real job)" >/dev/null
"$P" import database "$T/k.json" "$T/b.xlsx" >/dev/null 2>&1; "$P" export database "$T/k.json" "$T/c" >/dev/null 2>&1
check m5 "$([ -f "$T/b/$TAB" ] && diff -r "$T/b" "$T/c" >/dev/null && [ "$(own "$T/k.json")" = "panelboard tank" ] && echo yes || echo no)" "the folder is the same; its own rows: $(own "$T/k.json")"

echo "== m6. Rows that cannot be used =="
mkdir -p "$T/bad"; cp "$J" "$T/before.json"
printf 'Drawn as,Hangs,How sure,Where from\nswitch,top 5 ft up,Assumed,\nreceptacle,6 ft up,Assumed,made-up\nhat rack,top 6 ft up,Assumed,made-up\ntank,top 5 ft up,Assumed,made-up\nTank,top 6 ft up,Assumed,made-up\n' > "$T/bad/$TAB"
SAID="$("$P" import database "$J" "$T/bad" 2>&1)"; RC=$?
check m6 "$([ $RC != 0 ] && [ "$(all "$SAID" "row 2: switch: it does not say where its height came from" 'row 3: receptacle: "6 ft up" is not a mounting height: write "top 6 ft up" or "center 4 ft up"' 'row 4: hat rack: "hat rack" is not something a thing can be drawn as' "row 6: Tank: row 5 of this table is the same thing" "the job is as it was")" = yes ] && cmp -s "$J" "$T/before.json" && echo yes || echo no)" "exit $RC; $(grep -c 'tab Mounting heights, row' <<<"$SAID") rows named (by hand 4)"

echo "== m7. Put back =="
rm -rf "$T/one"; mkdir "$T/one"; cp library/mounting-heights.csv "$T/one/$TAB"
SAID="$("$P" import database "$J" "$T/one" 2>&1)"
check m7 "$([ "$(all "$SAID" "panelboard: top 5 ft 6 in up becomes top 6 ft up" "tank is in the job and not in the table: left as it is")" = yes ] && [ "$(own "$J")" = tank ] && echo yes || echo no)" "its own rows: $(own "$J") (by hand tank)"

echo "== m8. The sample =="
"$P" sixteen "$T/h.json" >/dev/null
SUM="$(sha256sum "$T/h.json" | cut -c1-16)"
check m8 "$([ "$SUM" = 4ef18e97639121c1 ] && [ "$(grep -c 'pl::mounting' "$T/h.json")" = 0 ] && echo yes || echo no)" "$SUM (4ef18e97639121c1)"

# A job of its own for each point below (contract 499M), with the starter's items and one level 9 ft high.
fresh() {
  J="$T/$1.json"
  "$P" new "$J" "Mounting heights (not a real job)" >/dev/null; "$P" import items "$J" starter >/dev/null
  LV="$("$P" storey "$J" Ground --elevation "0 ft" --height "9 ft" --status Known --source "made-up plan" | grep -oE 'level-[0-9]{4}|storey-[0-9]{4}' | head -1)"
}
# Bring in a table of these rows; and a row of the job's table as it goes out.
heights() { rm -rf "$T/in"; mkdir "$T/in"; { echo "Drawn as,Hangs,How sure,Where from"; printf '%s\n' "$@"; } > "$T/in/$TAB"; "$P" import database "$J" "$T/in" 2>&1; }
out_row() { rm -rf "$T/out"; "$P" export database "$J" "$T/out" >/dev/null 2>&1; grep "^$1," "$T/out/$TAB"; }
counter() {
  printf 'Item,Trade,Kind,Drawn as,Width,Depth,Height,How sure,Where from\nCounter receptacle,16 Electrical,fixture,receptacle,2 3/4 in,1/2 in,4 1/2 in,Assumed,a made-up size\n' > "$T/item.csv"
  "$P" import items "$J" "$T/item.csv" >/dev/null
}

echo "== n1. A height changed, its source left =="
fresh n1
STD="$(grep '^switch,' library/mounting-heights.csv | cut -d, -f4-)"
heights "switch,top 3 ft 8 in up,Assumed,$STD" >/dev/null
ROW="$(out_row switch)"; NOW="$(up "$J" "$(put Switch "5,5")")"
heights 'switch,top 3 ft 8 in up,Known,"our own, made-up"' >/dev/null
KEPT="$(out_row switch)"
check n1 "$([ "$(all "$ROW" "switch,top 3 ft 8 in up,Assumed," "typed in the mounting heights table; it was top 4 ft up")" = yes ] && [ "$(all "$NOW" "3.291667 Assumed typed in the mounting heights table")" = yes ] && [ "$KEPT" = 'switch,top 3 ft 8 in up,Known,"our own, made-up"' ] && echo yes || echo no)" "$NOW; then $KEPT (by hand 3.291667)"

echo "== n2. Too tall for its row =="
fresh n2
put "Panelboard, 200 A" "5,5" >/dev/null
SAID="$(heights "panelboard,top 2 ft up,Known,made-up")"
PLACED="$("$P" place "$J" "$LV" "Panelboard, 200 A" --at "9,5" --status Known --source "walked it")"
PANEL="$(up "$J" "$(grep -oE '^[a-z]+-[0-9]{4}' <<<"$PLACED")")"
HEATER="$(up "$J" "$(put "Water heater, 50 gal" "14,5")")"; GIVEN="$(up "$J" "$(put "Water heater, 50 gal" "18,5" --offset "0 ft")")"
check n2 "$([ "$(has "$SAID" "panelboard: 1 thing in the job is too tall to hang at top 2 ft up")" = yes ] && [ "$(all "$PLACED" "on the floor" "too tall")" = yes ] && [ "$(all "$PANEL" "0.000000 Assumed" "panelboard, top 2 ft up")" = yes ] && [ "$(has "$HEATER" "0.000000 Assumed")" = yes ] && [ "$GIVEN" = "0.000000 Known made-up plan" ] && echo yes || echo no)" "$PANEL; heater: $HEATER; given: $GIVEN"

echo "== n3. A row for an item =="
fresh n3; counter
heights "Counter receptacle,center 3 ft 6 in up,Assumed,made-up" >/dev/null
GOT="$(for i in "Counter receptacle" "Duplex receptacle"; do up "$J" "$(put "$i" "9,5")" | cut -d' ' -f1; done | tr '\n' ' ')"
SAID="$(heights "hat rack,top 6 ft up,Assumed,made-up")"
check n3 "$([ "$GOT" = "3.312500 1.312500 " ] && [ "$(all "$SAID" '"hat rack" is not something a thing can be drawn as, nor an item in this job' "Items" "Shapes")" = yes ] && [ "$(has "$SAID" wardrobe)" = no ] && echo yes || echo no)" "$GOT(by hand 3.3125, 1.3125)"

echo "== n4. The trade's writing =="
fresh n4
heights "switch,48 in AFF to top,Assumed,made-up" "receptacle,center 18 in,Assumed,made-up" 'thermostat,"60"" to center",Assumed,made-up' >/dev/null
GOT="$(for i in switch receptacle thermostat; do out_row "$i" | cut -d, -f2; done | tr '\n' ';')"
SAID="$(heights "switch,48 in AFF,Assumed,made-up")"
check n4 "$([ "$GOT" = "top 48 in up;center 18 in up;center 60 in up;" ] && [ "$(has "$SAID" 'switch: "48 in AFF" does not say top or center: write "top 48 in up" or "center 48 in up"')" = yes ] && echo yes || echo no)" "$GOT"

echo "== n5. A row taken out =="
fresh n5; counter
SAID="$(heights "Counter receptacle,center 3 ft 6 in up,Assumed,made-up")"
GONE="$(heights "Counter receptacle,,Assumed,made-up")"
NOW="$(up "$J" "$(put "Counter receptacle" "5,5")")"
check n5 "$([ "$(has "$SAID$GONE" "not in the table")" = no ] && [ "$(has "$GONE" "Counter receptacle: taken out; it was center 3 ft 6 in up")" = yes ] && [ "${NOW%% *}" = 1.312500 ] && [ "$(own "$J")" = none ] && echo yes || echo no)" "after: ${NOW%% *}; its own rows: $(own "$J") (by hand 1.3125, none)"

echo "== n6. Higher than its level =="
fresh n6
SAID="$(heights "switch,top 30 ft up,Assumed,made-up")"
PLACED="$("$P" place "$J" "$LV" Switch --at "9,5" --status Known --source "walked it")"
check n6 "$([ "$(has "$SAID" "switch: top 30 ft up is higher than Ground (9 ft)")" = yes ] && [ "$(has "$PLACED" "top 30 ft up is higher than Ground (9 ft)")" = yes ] && echo yes || echo no)" "$PLACED"

echo "== n7. Set, and the way that works =="
fresh n7
SW="$(put Switch "5,5")"
SAID="$("$P" set "$J" "$SW" offset "6 ft" --status Assumed --source made-up 2>&1)"
"$P" measure "$J" "$SW" "height above its level" "6 ft" --source "made-up" >/dev/null
NOW="$(up "$J" "$SW")"
check n7 "$([ "$(has "$SAID" "$SW \"height above its level\" \"6 ft\"")" = yes ] && [ "$(has "$SAID" wbs)" = no ] && [ "$NOW" = "6.000000 Known made-up" ] && echo yes || echo no)" "$SAID"

echo
[ "$FAILS" = 0 ] && echo "All of demos/mounting.md holds." || { echo "$FAILS failed"; exit 1; }
