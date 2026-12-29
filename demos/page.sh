#!/usr/bin/env bash
# The job written out as one page any party opens (contract 396P, PROPOSALS 52): the shed worked by hand, the points and the
# sample house are in demos/page.md, written before it was built. At the command line, then in a browser where one is.
# Run from the root:  demos/page.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
command -v python3 >/dev/null || { echo "demos/page.sh needs python3"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
bad() { echo "FAIL $1"; FAILS=$((FAILS + 1)); }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
K=(--status Known --source made-up); A=(--status Assumed --source made-up)
J="$T/shed.json"

echo "== The shed"
"$P" new "$J" "A made-up shed (not a real job)" >/dev/null
python3 - "$T/wall.csv" <<'PY'
import csv, sys
head = ["Assembly", "Goes on", "Cost code", "Code title", "Code scheme", "Code: how sure", "Code: where from", "Line", "Cost type", "Quantity", "Stretch-out", "Stretch-out: how sure", "Stretch-out: where from", "Waste %", "Waste: how sure", "Waste: where from", "Ordered by", "Ordered at", "Whole ones only", "Ordered at: how sure", "Ordered at: where from", "Unit cost", "Unit cost: how sure", "Unit cost: where from", "Made of the element's material", "Off", "Division", "Made of"]
def row(line, kind, order, cost, unit, division):
    r = dict.fromkeys(head, "")
    r.update({"Assembly": "Siding wall", "Goes on": "Wall", "Code: how sure": "Unknown", "Code: where from": "not coded", "Line": line, "Cost type": kind, "Quantity": "net_area", "Unit cost": "$%s/%s" % (cost, unit), "Unit cost: how sure": "Known", "Unit cost: where from": "made-up", "Made of the element's material": "no", "Off": "no", "Division": division})
    if order:
        r.update({"Ordered by": "hr", "Ordered at": order, "Whole ones only": "no", "Ordered at: how sure": "Known", "Ordered at: where from": "made-up"})
    return [r[h] for h in head]
csv.writer(open(sys.argv[1], "w", newline="")).writerows([head, row("Lap siding", "Material", "", "6.13", "SF", "7"), row("Hang siding", "Labor", "40 SF/hr", "61.10", "hr", "7"), row("Paint", "Subcontract", "", "1.37", "SF", "9")])
PY
"$P" import assemblies "$J" "$T/wall.csv" >/dev/null || exit 1
LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"
TYPE="$(first "$("$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${K[@]}")")"
W1="$(first "$("$P" wall "$J" "$LEVEL" "$TYPE" --points "0,0 20,0" --height "9 ft" "${A[@]}")")"
"$P" wall "$J" "$LEVEL" "$TYPE" --points "20,0 20,10" --height "9 ft" "${K[@]}" >/dev/null
"$P" set "$J" job-0001 overhead 11 "${K[@]}" >/dev/null
"$P" set "$J" job-0001 profit 9 "${K[@]}" >/dev/null
"$P" apply "$J" "$W1" "Siding wall" --source made-up >/dev/null
"$P" estimate "$J" | grep -E "Job cost|Overhead at|Profit at|PRICE" | head -4

page() { "$P" export page "$@" 2>&1; }
for who in owner architect supplier pm; do page "$J" "$T/shed-$who.html" --for $who >/dev/null || bad "shed: no page for $who"; done
page "$J" "$T/shed-subcontractor.html" --for subcontractor --division 9 >/dev/null || bad "shed: no page for the subcontractor"

echo "== The sample whole house"
"$P" sixteen "$T/h.json" >/dev/null; SUM="$(sha256sum "$T/h.json" | cut -c1-16)"
for who in owner architect supplier subcontractor pm; do page "$T/h.json" "$T/h-$who.html" --for $who >/dev/null || bad "sample: no page for $who"; done
for l in estimate supplier subcontractor pm vif; do "$P" export $l "$T/h.json" "$T/h-$l.csv" >/dev/null; done
"$P" export gltf "$T/h.json" "$T/h.glb" >/dev/null
"$P" estimate "$T/h.json" > "$T/h-estimate.txt"
"$P" proposal "$T/h.json" > "$T/h-proposal.txt" 2>/dev/null
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
[ "$SUM" = ea720735ebadb007 ] && [ "$(sha256sum "$T/h.json" | cut -c1-16)" = "$SUM" ] && echo "PASS s5: the job is ea720735ebadb007 before and after" || bad "s5: the job moved"

"$P" new "$T/words.json" 'Shed </script><img src=x onerror=alert(1)> & Co' >/dev/null
page "$T/words.json" "$T/words.html" --for owner >/dev/null || bad "p7: no page for a job with nothing drawn"

python3 -I demos/page/check.py "$T" || FAILS=$((FAILS + 1))

echo "== A party's page opens on that party's work (469P)"
page "$T/h.json" "$T/h-sub15.html" --for subcontractor --division 15 >/dev/null || bad "469P: no page for division 15"
"$P" new "$T/none.json" "A made-up job with nothing drawn" >/dev/null
for n in 6 7 16; do page "$T/h.json" "$T/h-sub$n.html" --for subcontractor --division $n >/dev/null || bad "469P: no page for division $n"; done
for who in supplier subcontractor; do page "$T/none.json" "$T/empty-$who.html" --for $who >/dev/null || bad "469P: no page for a job with nothing drawn"; done
"$P" new "$T/long.json" "$(python3 -c 'print(("Made-up long title of a house that is not real " * 9)[:299] + "x", end="")')" >/dev/null
page "$T/long.json" "$T/long-owner.html" --for owner >/dev/null || bad "q8: no page for a long title"
python3 -I demos/page/parties.py "$T" || FAILS=$((FAILS + 1))

echo "== A party's page says its own work, in its own words (482P)"
# The studio: two levels, one of each thing the points name. Every name and figure is made up.
S="$T/studio.json"
"$P" new "$S" "A made-up studio (not a real job)" >/dev/null
G="$(first "$("$P" level "$S" "Ground floor" --elevation "0 ft" --height "9 ft" "${K[@]}")")"
U="$(first "$("$P" level "$S" "Loft" --elevation "9 ft" --height "8 ft" "${A[@]}")")"
WT="$(first "$("$P" type "$S" wall "Outside, 6 in" --thickness "6 in" "${K[@]}")")"
FT="$(first "$("$P" type "$S" floor "Slab, 4 in" --thickness "4 in" "${K[@]}")")"
DT="$(first "$("$P" type "$S" door "Entry" --width "3 ft" --height "6 ft 8 in" "${A[@]}")")"
NT="$(first "$("$P" type "$S" window "Awning" --width "4 ft" --height "2 ft" "${A[@]}")")"
OT="$(first "$("$P" type "$S" opening "Cased" --width "5 ft" --height "7 ft" "${K[@]}")")"
"$P" wall "$S" "$G" "$WT" --points "0,0 20,0 20,12 0,12" --closed --height "9 ft" "${A[@]}" >/dev/null
W1="$("$P" show "$S" | grep -oE 'wall-[0-9]{4}' | sort -u | sed -n 1p)"
W2="$("$P" show "$S" | grep -oE 'wall-[0-9]{4}' | sort -u | sed -n 2p)"
"$P" wall "$S" "$U" "$WT" --points "0,0 20,0 20,12 0,12" --closed --height "8 ft" "${A[@]}" >/dev/null
"$P" door "$S" "$W1" "$DT" --at "5,0" --sill "0 ft" "${A[@]}" >/dev/null
"$P" window "$S" "$W1" "$NT" --at "12,0" --sill "3 ft" "${A[@]}" >/dev/null
"$P" opening "$S" "$W2" "$OT" --at "20,6" --sill "0 ft" "${A[@]}" >/dev/null
F1="$(first "$("$P" floor "$S" "$G" "$FT" --walls "${A[@]}")")"
"$P" set "$S" job-0001 overhead 11 "${K[@]}" >/dev/null
"$P" set "$S" job-0001 profit 9 "${K[@]}" >/dev/null
"$P" set "$S" "$F1" allowance 6 "${A[@]}" >/dev/null || bad "482P: no allowance"
"$P" set "$S" "$F1" carry allowance >/dev/null || bad "482P: no carry"
"$P" room "$S" "$G" "Studio" --at "6,6" "${A[@]}" >/dev/null
"$P" roof "$S" "Roof" --points "0,0 20,0 20,12 0,12" --pitch 6:12 --eave-height "17 ft" "${A[@]}" >/dev/null
PT="$(first "$("$P" type "$S" pipe "Half inch" --round "1/2 in" "${A[@]}")")"
QT="$(first "$("$P" type "$S" duct "Trunk" --width "12 in" --depth "8 in" "${A[@]}")")"
CT="$(first "$("$P" type "$S" cable "Twelve two" --round "1/2 in" "${A[@]}")")"
BT="$(first "$("$P" type "$S" beam "Ridge beam" --width "3 1/2 in" --depth "11 7/8 in" "${A[@]}")")"
P1="$(first "$("$P" run "$S" "$G" pipe "$PT" --points "2,2 14,2" --height "2 ft" "${A[@]}")")"
"$P" run "$S" "$G" duct "$QT" --points "2,4 14,4" --height "8 ft" "${A[@]}" >/dev/null
"$P" run "$S" "$G" cable "$CT" --points "2,6 14,6" --height "7 ft" "${A[@]}" >/dev/null
"$P" beam "$S" "$G" "$BT" --points "10,0 10,12" --top "9 ft" "${A[@]}" >/dev/null
line() { "$P" line "$S" "$1" "$2" "$3" --division "$4" >/dev/null && "$P" cost-type "$S" "$1" subcontract --line "$2" >/dev/null && "$P" set "$S" "$1" unit_cost "$5" "${K[@]}" --line "$2" >/dev/null || bad "482P: no line $2"; }
line "$W1" "Framing" face_area 6 '$4.10/SF'
line "$P1" "Pipe, run in" true_length 15 '$9.50/LF'
"$P" line "$S" "$W2" "Trim" face_area --division 6 >/dev/null || bad "482P: no unpriced line"
cp "$S" "$T/studio-bare.json"
"$P" place "$S" "$G" fixture "Kitchen sink" --at "3,10" --offset "3 ft" "${A[@]}" >/dev/null
"$P" place "$S" "$G" equipment "Water heater" --at "18,10" --offset "0 ft" "${A[@]}" >/dev/null
"$P" place "$S" "$G" fixture "Ceiling light" --at "9,9" --offset "8 ft" "${A[@]}" >/dev/null
for d in "studio:s" "studio-bare:b"; do
  f="${d%:*}"; n="${d#*:}"
  "$P" export page "$T/$f.json" "$T/$n-arch.html" --for architect >/dev/null || bad "482P: no architect page for $f"
  "$P" export page "$T/$f.json" "$T/$n-15.html" --for subcontractor --division 15 >/dev/null || bad "482P: no division 15 page for $f"
done
"$P" sixteen "$T/a.json" --assembled >/dev/null
for f in "h:$T/h.json" "a:$T/a.json" "s:$S"; do
  n="${f%:*}"; j="${f#*:}"
  for who in owner architect supplier subcontractor pm; do "$P" export page "$j" "$T/own-$n-$who.html" --for $who >/dev/null || bad "482P: no page of $n for $who"; done
  for d in 15 16; do "$P" export page "$j" "$T/own-$n-$d.html" --for subcontractor --division $d >/dev/null 2>&1; done
  for l in supplier subcontractor vif; do "$P" export $l "$j" "$T/own-$n-$l.csv" >/dev/null; done
  "$P" proposal "$j" > "$T/own-$n-proposal.txt" 2>/dev/null
done
"$P" export page "$T/none.json" "$T/empty-pm.html" --for pm >/dev/null || bad "482P: no PM page for an empty job"
python3 -I demos/page/check.py "$T" "$P" || FAILS=$((FAILS + 1))

echo "== The homeowner's page says what is bought (499O)"
B="$T/buys.json"; K=(--status Known --source made-up)
put() { "$P" "$@" "${K[@]}" 2>/dev/null | grep -oE '[a-z]+-[0-9]{4}'; }
"$P" new "$B" "A small house (not a real job)" >/dev/null; "$P" set "$B" job-0001 overhead 10 "${K[@]}" >/dev/null; "$P" set "$B" job-0001 profit 10 "${K[@]}" >/dev/null
L="$(put level "$B" Main --elevation "0 ft" --height "9 ft" | head -1)"; OUT="$(put type "$B" wall "Outside, 6 in" --thickness "6 in" | head -1)"
WIN="$(put type "$B" window "3 by 4" --width "3 ft" --height "4 ft" | head -1)"; DOOR="$(put type "$B" door "3 by 7" --width "3 ft" --height "7 ft" | head -1)"
mapfile -t W < <(put wall "$B" "$L" "$OUT" --points "0,0 20,0 20,10 0,10" --closed --height "9 ft" | grep wall | awk '!s[$0]++')
IN="$(put wall "$B" "$L" "$OUT" --points "12,0 12,10" --height "9 ft" | grep wall | head -1)"
A1="$(put window "$B" "${W[0]}" "$WIN" --offset "4 ft" --sill "3 ft" | head -1)"; A2="$(put window "$B" "${W[0]}" "$WIN" --offset "16 ft" --sill "3 ft" | head -1)"; put window "$B" "${W[2]}" "$WIN" --offset "5 ft" --sill "3 ft" >/dev/null
FRONT="$(put door "$B" "${W[0]}" "$DOOR" --offset "9 ft" --sill "0 ft" | head -1)"; HALL="$(put door "$B" "$IN" "$DOOR" --offset "5 ft" --sill "0 ft" | head -1)"
KIT="$(put room "$B" "$L" Kitchen --at "5,5" | head -1)"; put room "$B" "$L" Pantry --at "16,5" >/dev/null
buy() { local n=(); [[ "$3" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); "$P" line "$B" "$1" "$2" "$3" "${n[@]}" --cost-type material --division "$5" >/dev/null && "$P" set "$B" "$1" unit_cost "$4" --line "$2" "${K[@]}" >/dev/null || bad "499O: $2 was not put on $1"; }
for w in "${W[0]}" "${W[1]}"; do buy "$w" "Lap siding, white" net_area 4 7; done; buy "${W[2]}" "Brick veneer, red" net_area 20 4
for w in "$A1" "$A2"; do buy "$w" "Window unit, casement, white" 1 400 8; done
buy "$FRONT" "Entry door, six panel, mahogany" 1 900 8; buy "$HALL" "Interior door, flush" 1 200 8; buy "$KIT" "Oak flooring, 3/4 in" floor_area 9 9
page "$B" "$T/buys-owner.html" --for owner >/dev/null || bad "499O: no owner's page"; page "$B" "$T/buys-pm.html" --for pm >/dev/null || bad "499O: no PM's page"
"$P" proposal "$B" > "$T/buys-proposal.txt" 2>/dev/null
python3 -I demos/page/bought.py "$T" || FAILS=$((FAILS + 1))

echo "== p8. What is refused"
refused() { local said; if said="$(page "${@:2}")"; then bad "p8: taken: ${*:2}"; elif grep -qiF -- "$1" <<<"$said"; then echo "PASS p8: $(head -1 <<<"$said" | cut -c1-150)"; else bad "p8: it does not say \"$1\": $said"; fi; }
refused "who it is for" "$J" "$T/x.html"
refused "owner, architect, supplier, subcontractor or pm" "$J" "$T/x.html" --for plumber
refused "division" "$J" "$T/x.html" --for supplier --division 9
refused "division" "$J" "$T/x.html" --for owner --division 9
refused ".html" "$J" "$T/x.pdf" --for owner
cp "$J" "$T/copy.html"; refused "is a job" "$J" "$T/copy.html" --for owner
[ -e "$T/x.html" ] && bad "p8: a refused page was written"

echo "== The plumber's and the architect's page (499P)"
# The cabin of demos/page.md: a wall with four openings, copper, a drain, a duct, a conduit, two cables and two sinks. All of it made up.
C="$T/cabin.json"
made() { first "$("$P" "$@")"; }
"$P" new "$C" "A made-up cabin (not a real job)" >/dev/null
L="$(made level "$C" Main --elevation "1 ft 6 in" --height "8 ft" "${K[@]}")"
WT="$(made type "$C" wall "Outside, 6 in" --thickness "6 in" "${K[@]}")"
W="$(made wall "$C" "$L" "$WT" --points "0,0 30,0" --height "8 ft" "${K[@]}")"
CT="$(made type "$C" window Casement --width "3 ft" --height "4 ft" "${K[@]}")"; PT="$(made type "$C" window Picture --width "6 ft" --height "4 ft" "${K[@]}")"
DT="$(made type "$C" door Entry --width "3 ft" --height "6 ft 8 in" "${K[@]}")"
WA="$(made window "$C" "$W" "$CT" --offset "5 ft" --sill "3 ft" "${K[@]}")"; WC="$(made window "$C" "$W" "$CT" --offset "21 ft" --sill "3 ft" "${K[@]}")"; WB="$(made window "$C" "$W" "$PT" --offset "12 ft" --sill "3 ft" "${K[@]}")"
D="$(made door "$C" "$W" "$DT" --offset "27 ft" --sill "0 ft" "${K[@]}")"
CW="$("$P" system "$C" "Cold water" "Domestic Cold Water" | cut -d: -f1)"; SW="$("$P" system "$C" "Sanitary" "Sanitary"| cut -d: -f1)"; AIR="$("$P" system "$C" "Supply air" "Supply Air"| cut -d: -f1)"; PW="$("$P" system "$C" "Power" "Power"| cut -d: -f1)"
HP="$(made type "$C" pipe "Copper, type L" --round "1/2 in" "${K[@]}")"; SP="$(made type "$C" pipe "Pipe 3 in round" --round "3 in" "${K[@]}")"
DU="$(made type "$C" duct "Round duct, 6 in" --round "6 in" "${K[@]}")"; CO="$(made type "$C" conduit "Conduit 2 in round" --round "2 in" "${K[@]}")"
NM="$(made type "$C" cable "12/2 NM-B" --round "0.4 in" "${K[@]}")"; CB="$(made type "$C" cable "Cable 0.4 in round" --round "0.4 in" "${K[@]}")"
run() { made run "$C" "$L" "$1" "$2" --points "$3" --height "$4" --system "$5" "${K[@]}"; }
R1="$(run pipe "$HP" "2,10 12,10" "2 ft" "$CW")"; R2="$(run pipe "$HP" "2,20 3,20.2" "2 ft" "$CW")"; R3="$(run pipe "$SP" "12,11 12,17" "1 ft" "$SW")"
R4="$(run duct "$DU" "2,14 12,14" "7 ft" "$AIR")"; R5="$(run conduit "$CO" "2,18 6,18" "7 ft" "$PW")"; R6="$(run cable "$NM" "2,19 10,19" "7 ft" "$PW")"; R7="$(run cable "$CB" "2,21 10,21" "7 ft" "$PW")"
SINK="$(made place "$C" "$L" fixture "Kitchen sink" --at "12,10.5" --offset "0 ft" --size "2,2,3" "${K[@]}")"
for r in "$R1" "$R3"; do "$P" connect "$C" "$SINK" "$r" "${K[@]}" >/dev/null || bad "499P: the sink is not joined to $r"; done
LAUN="$(made place "$C" "$L" fixture "Laundry sink" --at "20,10" --offset "0 ft" --size "2,2,3" --system "$CW" "${K[@]}")"
price() { local n=(); [[ "$3" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); "$P" line "$C" "$1" "$2" "$3" "${n[@]}" --division "$4" >/dev/null && "$P" cost-type "$C" "$1" subcontract --line "$2" >/dev/null && "$P" set "$C" "$1" unit_cost "$5" "${K[@]}" --line "$2" >/dev/null; }
for r in "$R1" "$R2" "$R3"; do price "$r" "Piping, installed" true_length 15 '$10/LF'; done
price "$R4" "Ductwork, installed" true_length 15 '$1/LF'; price "$R5" "Conduit, installed" true_length 15 '$5/LF'
for r in "$R6" "$R7"; do price "$r" "Cable, installed" true_length 16 '$2/LF'; done
price "$SINK" "Set and connected" 1 15 '$100/EA'; price "$LAUN" "Set and connected" 1 15 '$100/EA'
for j in "c:$C" "h:$T/h.json"; do
  n="${j%%:*}"; j="${j#*:}"
  page "$j" "$T/$n-arch.html" --for architect >/dev/null || bad "499P: no architect's page of $n"
  page "$j" "$T/$n-15.html" --for subcontractor --division 15 >/dev/null || bad "499P: no page of $n for division 15"
  for t in "Plumbing:plumbing" "HVAC:hvac" "Sanitary:sanitary"; do page "$j" "$T/$n-${t#*:}.html" --for subcontractor --division 15 --system "${t%:*}" >/dev/null || bad "499P: no page of $n for ${t%:*}"; done
  for d in 15 16; do "$P" export subcontractor "$j" "$T/$n-$d.csv" --division $d >/dev/null || bad "499P: no request of $n for division $d"; done
  "$P" export subcontractor "$j" "$T/$n-sanitary.csv" --system Sanitary >/dev/null || bad "499P: no request of $n for Sanitary"
done
"$P" export subcontractor "$T/h.json" "$T/h-hot.csv" --system "Hot water" >/dev/null || bad "499P: no request for Hot water"
python3 -I demos/page/trades.py "$T" || FAILS=$((FAILS + 1))
# t5 and t6: a type by its name, and one window changed.
says() { local said; said="$("$P" "${@:3}" 2>&1)"; if grep -qF -- "$2" <<<"$said"; then echo "PASS $1: $(head -1 <<<"$said" | cut -c1-200)"; else bad "$1: it does not say \"$2\": $said"; fi; }
says t5 "a window in $W" window "$C" "$W" casement --offset "17 ft" --sill "3 ft" "${K[@]}"
says t5 "is not a door or window type in this job" window "$C" "$W" "Awning" --offset "29 ft" --sill "3 ft" "${K[@]}"
says t6 "make a type of that size" set "$C" "$WB" width "3 ft"
says t6 "measure $PT" set "$C" "$WB" width "3 ft"
says t6 "$WB" set "$C" "$WB" type Casement
"$P" show "$C" > "$T/cabin.txt"
wide() { grep -A12 "^ *$1 " "$T/cabin.txt" | grep -m1 -oE "width +[0-9.]+ ft" | tr -s ' ' | cut -d' ' -f2-; }
[ "$(wide "$WB") $(wide "$WA") $(wide "$WC")" = "3 ft 3 ft 3 ft" ] && echo "PASS t6: W2 is a Casement, 3 ft wide" || bad "t6: widths $(wide "$WB"), $(wide "$WA"), $(wide "$WC")"

echo "== In a browser"
if command -v node >/dev/null && node -e 'require("playwright")' 2>/dev/null; then
  mkdir -p demos/captured/page
  node demos/page/look.cjs "$T" demos/captured/page || FAILS=$((FAILS + 1))
  node demos/page/parties.cjs "$T" demos/captured/page || FAILS=$((FAILS + 1))
else
  echo "NOT CHECKED in a browser here (no Playwright): b1 to b6"
fi
[ "$FAILS" = 0 ] && echo "page: every point passed" || { echo "page: FAIL"; exit 1; }
