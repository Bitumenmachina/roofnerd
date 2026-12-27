#!/usr/bin/env bash
# One wall, one length and one area; a room's clear size; the builder; a name in use (contract 488F, piece 1; call 505).
# Run from the repository root:  demos/onewall.sh
# The job and every figure are made up and live in a temporary folder. The figures are worked by hand in demos/onewall.md.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
lacks() { if grep -qF -- "$2" "$1"; then echo "FAIL: it says what it should not: $2"; cat "$1"; exit 1; fi; printf '    (not said: %s)\n' "$2"; }
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
J="$T/job.json"
"$P" new "$J" "One wall, one figure (not a real job)" >/dev/null
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
SIX="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
FOUR="$(made "$("$P" type "$J" wall "partition 4 in" --thickness "4 in" "${K[@]}")")"
SOUTH="$(made "$("$P" wall "$J" "$S" "$SIX" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" --face outside "${K[@]}" | grep -oE 'wall-[0-9]+')")"
"$P" wall "$J" "$S" "$FOUR" --points "12,0.5 12,15.5" --height "9 ft" "${K[@]}" >/dev/null
D="$(made "$("$P" type "$J" door "Door 3-0 x 7-0" --width "3 ft" --height "7 ft" "${K[@]}")")"
"$P" door "$J" "$SOUTH" "$D" --offset "5 ft" --sill "0 ft" "${K[@]}" >/dev/null
"$P" room "$J" "$S" Kitchen --at "6,8" "${K[@]}" >/dev/null
"$P" room "$J" "$S" Living --at "18,8" "${K[@]}" >/dev/null

echo "== 1. One wall, one length and one area (w1 to w4) =="
"$P" takeoff "$J" > "$T/takeoff.txt"
says "$T/takeoff.txt" "95.00 LF"; says "$T/takeoff.txt" "855.00 SF"; says "$T/takeoff.txt" "834.00 SF"
says "$T/takeoff.txt" "outside walls at the outside face, partitions one face"
says "$T/takeoff.txt" "of them wall 6 in: 4 walls, 80.00 LF; face 720.00 SF; net 699.00 SF, outside face"
says "$T/takeoff.txt" "of them partition 4 in: 1 wall, 15.00 LF; face 135.00 SF; net 135.00 SF, one face"
"$P" line "$J" "$SOUTH" Forms "2 * face_area" --cost-type material --division 3 >/dev/null
"$P" show "$J" "$SOUTH" > "$T/show.txt"
row() { grep -E "=.* $1 +$2\b" "$T/show.txt" >/dev/null || { echo "FAIL: no row $1 $2"; cat "$T/show.txt"; exit 1; }; echo "    $1 $2"; }
row "outside length" "24 LF"; row "outside net area" "195 SF"
row "plan length" "23.5 LF"; row "face area" "211.5 SF"; row "net area" "190.5 SF"; row "quantity: Forms" "423 SF"
says "$T/show.txt" "on its center line"

echo "== 2. A room's clear size (w5, w6) =="
says "$T/takeoff.txt" "Kitchen: 11 ft 4 in × 15 ft clear"; says "$T/takeoff.txt" "Living: 11 ft 4 in × 15 ft clear"
cp "$J" "$T/ell.json"
UP="$(made "$("$P" level "$T/ell.json" second --elevation "10 ft" --height "9 ft" "${K[@]}")")"
"$P" wall "$T/ell.json" "$UP" "$SIX" --points "0,0 40,0 40,20 20,20 20,34 0,34" --closed --height "9 ft" --face outside "${K[@]}" >/dev/null
"$P" room "$T/ell.json" "$UP" Den --at "5,5" "${K[@]}" >/dev/null
"$P" takeoff "$T/ell.json" > "$T/ell.txt"; says "$T/ell.txt" "Den: no clear size, not a rectangle"

echo "== 3. The builder (w7, w8) =="
"$P" line "$J" "$SOUTH" Siding outside_net_area --cost-type subcontract --division 7 >/dev/null
"$P" set "$J" "$SOUTH" unit_cost '$3.00/SF' --line Siding --status Known --source "made-up price" >/dev/null
"$P" proposal "$J" > "$T/none.txt"; lacks "$T/none.txt" "Builder"
cp "$J" "$T/before.json"
"$P" builder "$J" "Example Homes (made up)"
"$P" proposal "$J" > "$T/said.txt"; says "$T/said.txt" "Example Homes (made up)"
for who in owner subcontractor pm; do "$P" export page "$J" "$T/$who.html" --for "$who" >/dev/null; echo "    page for $who:"; says "$T/$who.html" "Example Homes (made up)"; done
for who in subcontractor pm; do "$P" export "$who" "$J" "$T/$who.csv" >/dev/null; echo "    sheet for $who:"; says "$T/$who.csv" "Example Homes (made up)"; done
"$P" copy "$J" "$T/copy.json" --for "The plumber" >/dev/null; "$P" builder "$T/copy.json" > "$T/copy.txt"; says "$T/copy.txt" "Example Homes (made up)"
"$P" builder "$J" none; cmp "$J" "$T/before.json"; echo "    taken away, the job is as it was"

echo "== 4. A name in use (w9) =="
R="$(made "$("$P" level "$J" roof --elevation "9 ft" --height "8 ft" "${K[@]}")")"; cp "$J" "$T/before.json"
if "$P" roof "$J" roof --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "9 ft" "${K[@]}" 2> "$T/why.txt"; then echo "FAIL: a second \"roof\" was taken"; exit 1; fi
says "$T/why.txt" "\"roof\" is the job's level ($R): rename one of them"; [ "$(wc -l < "$T/why.txt")" = 1 ]; cmp "$J" "$T/before.json"

echo "== 5. An item's size once (w10) =="
printf 'item,kind,width,width: how sure,width: where from,depth,depth: how sure,depth: where from,height,height: how sure,height: where from\nMade-up range,Equipment,30 in,Assumed,made-up,25 in,Assumed,made-up,36 in,Assumed,made-up\n' > "$T/items.csv"
"$P" import items "$J" "$T/items.csv" >/dev/null
ITEM="$("$P" show "$J" | awk '/Made-up range/{for(i=1;i<=NF;i++) if($i ~ /^type-[0-9]+$/){print $i; exit}}')"
"$P" place "$J" "$S" "$ITEM" --at "4,3" "${K[@]}" >/dev/null
"$P" show "$J" | sed -n '/^Flagged values/,$p' | grep "ade-up range" | grep -E " (size|width|depth|height):" | grep -v "follows from" > "$T/sizes.txt"
cat "$T/sizes.txt"; [ "$(wc -l < "$T/sizes.txt")" = 1 ] || { echo "FAIL: not one row"; exit 1; }; says "$T/sizes.txt" "30 × 25 × 36 in"

echo "== 6. A job from before (w11) =="
cp crates/world/tests/data/house-before-488f1.json "$T/old.json"
"$P" builder "$T/old.json" "Example Homes (made up)" >/dev/null; "$P" builder "$T/old.json" none >/dev/null
cmp "$T/old.json" crates/world/tests/data/house-before-488f1.json; echo "    written back byte for byte"
echo "onewall: done"
