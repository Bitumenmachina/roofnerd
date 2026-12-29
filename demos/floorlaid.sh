#!/usr/bin/env bash
# A floor laid by its walls is laid wherever they close, follows a wall moved to any place, and is not shrunk by a wall
# taken out: it keeps its last outline and says so wherever it is priced. demos/floorlaid.md has the figures worked by
# hand. Run from the repository root:  demos/floorlaid.sh
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
FAILED=0
LAST="on its last outline: its walls do not close"
is() { if [ "$2" = "$3" ]; then printf '  PASS %-66s %s\n' "$1" "$2"; else printf '  FAIL %-66s got %s, by hand %s\n' "$1" "$2" "$3"; FAILED=1; fi; }
# $1 what, $2 the text, then each thing it has to say
says() { local what="$1" text="$2" ok=yes; shift 2; for s in "$@"; do grep -qF -- "$s" <<<"$text" || { ok="no: $s"; break; }; done; is "$what" "$ok" yes; [ "$ok" = yes ] || sed 's/^/       | /' <<<"$text" | head -12; }
silent() { if grep -qF -- "$3" <<<"$2"; then is "$1" "says: $3" silent; else is "$1" silent silent; fi; }
# $1 job, $2 which floor, from 1: its area and its edge, to four places
fig() {
  python3 -I - "$1" "$2" <<'PY'
import sys, json
f = [e["attributes"] for e in json.load(open(sys.argv[1]))["data"] if "pl::floor" in e["attributes"]]
n = int(sys.argv[2]) - 1
said = lambda x: ("%.4f" % x).rstrip("0").rstrip(".")
print("no floor" if n >= len(f) else "%s SF %s LF" % tuple(said(f[n]["pl::measure"][k]["value"]) for k in ("plan_area", "perimeter")))
PY
}
# $1 job, $2 level, $3 its corners: outside walls by their outside faces
round() { "$P" wall "$1" "$2" "Outside 2x6" --points "$3" --closed --face outside --height "9 ft" "${K[@]}" >/dev/null; }
# $1 job, $2 level, $3 the partition's type, $4 its ends
across() { "$P" wall "$1" "$2" "$3" --points "$4" --height "9 ft" "${K[@]}" >/dev/null; }
start() {
  "$P" new "$1" "Made up (not a real job)" >/dev/null
  "$P" level "$1" "First floor" --elevation "0 ft" --height "9 ft" "${K[@]}" >/dev/null
  "$P" type "$1" wall "Outside 2x6" --thickness "6 in" "${K[@]}" >/dev/null
  "$P" type "$1" wall "Partition 2x4" --thickness "4.5 in" "${K[@]}" >/dev/null
  "$P" type "$1" floor "Floor 12" --thickness "12 in" "${K[@]}" >/dev/null
}

echo "== 1. A partition anywhere along the wall =="
start "$T/start.json"; cp "$T/start.json" "$T/plain.json"; round "$T/plain.json" "First floor" "0,0 38,0 38,24 0,24"
# $1 job, $2 the partition's type, $3 where, $4 how far back it goes: what the floor comes to
laid() { across "$1" "First floor" "$2" "$3,0.25 $3,$4"; "$P" floor "$1" "First floor" "Floor 12" --walls "${K[@]}" >/dev/null 2>&1; fig "$1" 1; }
at_foot() { cp "$T/plain.json" "$T/at$1.json"; laid "$T/at$1.json" "Partition 2x4" "$1" 23.75 >"$T/at$1.txt"; }
for x in $(seq 2 36); do at_foot "$x" & [ $((x % 4)) -eq 1 ] && wait; done; wait
OFF=""; for x in $(seq 2 36); do [ "$(cat "$T/at$x.txt")" = "912 SF 124 LF" ] || OFF="$OFF $x ft: $(cat "$T/at$x.txt");"; done
is "38 by 24, a partition at each whole foot from 2 to 36" "${OFF:-912 SF 124 LF each time}" "912 SF 124 LF each time"
for thick in "3.5 in" "6 in"; do for x in 12 20; do
  cp "$T/plain.json" "$T/t.json"; "$P" type "$T/t.json" wall "Other" --thickness "$thick" "${K[@]}" >/dev/null
  is "a $thick partition at $x ft" "$(laid "$T/t.json" Other "$x" 23.75)" "912 SF 124 LF"
done; done
for want in "37 1176 146" "38 1200 148" "39 1224 150" "40 1248 152"; do
  read -r wide area edge <<<"$want"; cp "$T/start.json" "$T/l.json"; round "$T/l.json" "First floor" "0,0 $wide,0 $wide,24 24,24 24,36 0,36"
  is "an L $wide ft wide" "$(laid "$T/l.json" "Partition 2x4" 12 35.75)" "$area SF $edge LF"
done

echo "== 2. The east wall moved in, two storeys =="
J="$T/house.json"; start "$J"; "$P" import assemblies "$J" starter >/dev/null
"$P" level "$J" "Second floor" --elevation "10 ft" --height "9 ft" "${K[@]}" >/dev/null
for L in "First floor" "Second floor"; do round "$J" "$L" "0,0 40,0 40,24 24,24 24,36 0,36"; done
for L in "First floor" "Second floor"; do
  for ends in "20,0.25 20,35.75" "0.25,20 20,20" "20,12 39.75,12"; do across "$J" "$L" "Partition 2x4" "$ends"; done
  "$P" floor "$J" "$L" "Floor 12" --walls "${K[@]}" >/dev/null
done
"$P" set "$J" "Floor 12" priced_as "Framed floor" >/dev/null
"$P" set "$J" "Subfloor" price 32 "${K[@]}" >/dev/null; "$P" set "$J" "Joist, 2x10" price 21 "${K[@]}" >/dev/null; "$P" set "$J" "Rim joist" price 3 "${K[@]}" >/dev/null
"$P" crew "$J" 6 50 "${K[@]}" >/dev/null
EAST="$(python3 -I -c 'import json,sys;print(next(x["path"] for x in json.load(open(sys.argv[1]))["data"] if x["attributes"].get("pl::wall",{}).get("line",{}).get("value")==[[39.75,0.25],[39.75,23.75]]))' "$J")"
lines() { # $1 job: the first floor's four quantities, then what the lines of the two floors come to
  "$P" export estimate "$1" "$T/e.csv" >/dev/null
  python3 -I - "$T/e.csv" <<'PY'
import csv, sys
rows = [r for r in csv.DictReader(open(sys.argv[1], encoding="utf-8-sig")) if r["Element"] == "floor 1"]
print(" ".join(r["Quantity"] for r in rows[:4]), "$%.2f" % sum(float(r["Amount"].replace(",", "")) for r in rows if r["Amount"]))
PY
}
is "as laid" "$(fig "$J" 1), $(fig "$J" 2)" "1248 SF 152 LF, 1248 SF 152 LF"
is "sheets, joists, LF of rim, hours; the two floors" "$(lines "$J")" "40.95 32 80 59.4286 \$10387.66"
"$P" estimate "$J" >"$T/before.txt"
for want in "1.9 1202.4 148.2" "2 1200 148" "2.1 1197.6 147.8"; do
  read -r by area edge <<<"$want"; cp "$J" "$T/m.json"; OUT="$("$P" move "$T/m.json" "$EAST" --by "-$by,0" "${K[@]}")"
  is "in $by ft, both floors" "$(fig "$T/m.json" 1), $(fig "$T/m.json" 2)" "$area SF $edge LF, $area SF $edge LF"
  silent "the reply does not say its walls are open" "$OUT" "no longer enclose"
  [ "$by" = 2 ] && is "every line of the floors went with it" "$(lines "$T/m.json")" "39.375 31 76 57.1429 \$9992.30"
  "$P" move "$T/m.json" "$EAST" --by "$by,0" "${K[@]}" >/dev/null
  is "moved back: the estimate is what it was" "$("$P" estimate "$T/m.json" | cmp -s - "$T/before.txt" && echo same || echo not the same)" same
done

echo "== 3. A wall taken out does not shrink the floor =="
is "before: two lines a floor say the line of the walls" "$(grep -c 'its quantity: to the outside face of the walls' "$T/before.txt")" 4
cp "$J" "$T/r.json"; J="$T/r.json"; OUT="$("$P" remove "$J" "$EAST")"
is "the east wall out: the last outline" "$(fig "$J" 1), $(fig "$J" 2)" "1248 SF 152 LF, 1248 SF 152 LF"
says "the reply says so" "$OUT" "floor 1 on First floor: its walls no longer enclose it; it keeps its last outline, 1,248 SF, 152 LF"
silent "and not that the floor follows" "$OUT" "follows its walls"
is "its lines and its price stay" "$(lines "$J")" "40.95 32 80 59.4286 \$10387.66"
OUT="$("$P" check "$J")"
# The joists of this 36 ft floor are over the longest the yard stocks, and check says that of floor 1 too (contract 543K): not counted here.
is "check names it once, with its level" "$(grep 'floor 1' <<<"$OUT" | grep -vc 'Floor joists') $(grep -c 'floor 1 on First floor is on its last outline: its walls no longer enclose it' <<<"$OUT")" "1 1"
OUT="$("$P" estimate "$J")"
is "each of its four lines says so in the estimate" "$(grep -c "$LAST" <<<"$OUT")" 4
is "the walls' face is said of the floor above alone" "$(grep -c 'to the outside face of the walls' <<<"$OUT")" 2
is "price says it" "$("$P" price "$J" | grep -c "$LAST")" 1
"$P" export pm "$J" "$T/pm.csv" >/dev/null; is "the project manager's list" "$(grep -c "$LAST" "$T/pm.csv")" 4
"$P" export supplier "$J" "$T/yard.csv" >/dev/null
is "the yard's sheet" "$(grep "$LAST" "$T/yard.csv" | sed -E 's/^("[^"]*"|[^,]*),.*/\1/' | tr '\n' ';')" 'Subfloor;"Joist, 2x10";"Joist, 2x10";Rim joist;'
"$P" export page "$J" "$T/yard.html" --for supplier >/dev/null; is "and the yard's page" "$(grep -o "$LAST" "$T/yard.html" | wc -l | tr -d ' ')" 4
"$P" export estimate "$J" "$T/e.xlsx" >/dev/null
is "the workbook" "$(python3 -I - "$T/e.xlsx" "$LAST" <<'PY'
import re, sys, zipfile
z = zipfile.ZipFile(sys.argv[1])
shared = re.findall(r"<si>(.*?)</si>", z.read("xl/sharedStrings.xml").decode(), re.S) if "xl/sharedStrings.xml" in z.namelist() else []
sheet = z.read("xl/worksheets/sheet1.xml").decode()
print(sum(sys.argv[2] in shared[int(i)] for i in re.findall(r't="s"[^>]*><v>(\d+)</v>', sheet)) + sheet.count(sys.argv[2]))
PY
)" 4
across "$J" "First floor" "Partition 2x4" "10,0.25 10,20"
is "a partition drawn after: the same" "$(fig "$J" 1)" "1248 SF 152 LF"
OUT="$("$P" wall "$J" "First floor" "Outside 2x6" --points "39.75,0.25 39.75,23.75" --height "9 ft" "${K[@]}")"
says "the wall drawn back: it follows its walls" "$OUT" "floor 1 on First floor follows its walls: 1,248 SF, 152 LF"
is "no note of it is left" "$("$P" estimate "$J" | grep -c "$LAST") $("$P" check "$J" | grep 'floor 1' | grep -vc 'Floor joists')" "0 0"
"$P" move "$J" "$(grep -oE 'wall-[0-9]+' <<<"$OUT" | head -1)" --by "1,0" "${K[@]}" >/dev/null
is "and out 1 ft with it" "$(fig "$J" 1)" "1272 SF 154 LF"
J="$T/house.json"; OUT="$("$P" move "$J" "$EAST" --by "2,0" --alone "${K[@]}")"
is "the wall moved out by itself, its corners open: the floor stays" "$(fig "$J" 1)" "1248 SF 152 LF"
says "the reply says so" "$OUT" "floor 1 on First floor: its walls no longer enclose it; it keeps its last outline, 1,248 SF, 152 LF"

[ "$FAILED" = 0 ] && echo "PASS: floors laid and kept by their walls" || { echo "FAIL"; exit 1; }
