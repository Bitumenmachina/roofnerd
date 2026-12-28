#!/usr/bin/env bash
# A wall is as long as it is, and a room that loses its size says so (contract 533B, call 533).
# Run from the repository root:  demos/pastcorner.sh
# The jobs and every figure are made up and live in a temporary folder. The figures are worked by hand in demos/pastcorner.md.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
FAILED=0
says() { if tr -s ' ' < "$2" | grep -qF -- "$3"; then printf '    %-4s %s\n' "$1" "$3"; else echo "FAIL $1: it does not say: $3"; sed 's/^/      | /' "$2" | head -40; FAILED=1; fi; }
never() { if tr -s ' ' < "$2" | grep -qF -- "$3"; then echo "FAIL $1: it still says: $3"; FAILED=1; else printf '    %-4s never: %s\n' "$1" "$3"; fi; }
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
start() { rm -f "$1"; "$P" new "$1" "Past its corner (not a real job)" >/dev/null; S="$(made "$("$P" level "$1" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"; SIX="$(made "$("$P" type "$1" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"; }
wall() { made "$("$P" wall "$1" "$S" "$SIX" --points "$2" --height "9 ft" "${K[@]}")"; }
house() { start "$1"; SOUTH="$(wall "$1" "0,0 $2,0")"; EAST="$(wall "$1" "40,0 40,28")"; NORTH="$(wall "$1" "40,28 0,28")"; WEST="$(wall "$1" "0,28 0,0")"; }
reads() { "$P" show "$2" "$3" > "$T/show.txt"; says "$1" "$T/show.txt" "outside length $4 LF"; says "$1" "$T/show.txt" "outside area $5 SF"; }

J="$T/j.json"
echo "== 1. A wall that runs on past its corner (p1 to p4, p11) =="
for row in "p1 44 44.25 398.25 141.25 1,271.25" "p2 41 41.25 371.25 138.25 1,244.25" "p3 60 60.25 542.25 157.25 1,415.25"; do
  read -r id to long area all faces <<<"$row"
  house "$J" "$to"
  reads "$id" "$J" "$SOUTH" "$long" "$area"
  reads "$id" "$J" "$EAST" 28 252
  reads "$id" "$J" "$NORTH" 40.5 364.5
  reads "$id" "$J" "$WEST" 28.5 256.5
  "$P" takeoff "$J" > "$T/takeoff.txt"
  says "$id" "$T/takeoff.txt" "$all LF"
  says "$id" "$T/takeoff.txt" "wall face, gross $faces SF"
  says "$id" "$T/takeoff.txt" "outside face, net $faces SF"
done
W="$T/w.json"; start "$W"; BASE6="$SIX"
thick() { made "$("$P" type "$W" wall "wall $1 in" --thickness "$1 in" "${K[@]}")"; }
EIGHT="$(thick 8)"; FOUR="$(thick 4)"
SIX="$EIGHT"; wall "$W" "0,0 40,0" >/dev/null; SIDE="$(wall "$W" "40,0 40,28")"; wall "$W" "40,28 0,28" >/dev/null; wall "$W" "0,28 0,0" >/dev/null
SIX="$BASE6"; WING="$(wall "$W" "40,14 52,14")"; SIX="$FOUR"; BACK="$(wall "$W" "52,14 52,20")"
reads p11 "$W" "$WING" 11.8333 106.5; reads p11 "$W" "$BACK" 6.25 56.25; reads p11 "$W" "$SIDE" 28.6667 258
house "$J" 40
reads p4 "$J" "$SOUTH" 40.5 364.5; reads p4 "$J" "$EAST" 28.5 256.5
"$P" takeoff "$J" > "$T/takeoff.txt"; says p4 "$T/takeoff.txt" "138.00 LF"

echo "== 2. A second room in a space (p5) =="
cp "$J" "$T/r.json"
"$P" room "$T/r.json" "$S" "Bed 1" --at "10,10" "${K[@]}" >/dev/null
if "$P" room "$T/r.json" "$S" "Bed 2" --at "11,11" "${K[@]}" > "$T/second.txt" 2>&1; then echo "FAIL p5: a second room was taken"; FAILED=1; fi
says p5 "$T/second.txt" "Bed 1 is already in this space"

echo "== 3. A partition taken out (p6 to p8) =="
PART="$(wall "$J" "20,0 20,28")"
for room in "1 10" "2 30"; do
  read -r n x <<<"$room"
  R="$(made "$("$P" room "$J" "$S" "Bed $n" --at "$x,10" --status Assumed --source "made-up plan")")"
  "$P" line "$J" "$R" Carpet floor_area --cost-type material --division 9 >/dev/null
  "$P" set "$J" "$R" unit_cost 2.00 --line Carpet "${K[@]}" >/dev/null
done
"$P" remove "$J" "$PART" > "$T/gone.txt"
says p6 "$T/gone.txt" "Bed 2 has no size now: it is one space with Bed 1. Its 1 cost line, \$1,072.50, is out of the job cost."
"$P" estimate "$J" > "$T/est.txt"; says p6 "$T/est.txt" "\$2,172.50"
"$P" show "$J" "$R" > "$T/room.txt"
says p7 "$T/room.txt" "another room has its space"; never p7 "$T/room.txt" "no walls close round it"
"$P" vif "$J" > "$T/vif.txt"
says p8 "$T/vif.txt" "1 line has no quantity: the room has no size"; never p8 "$T/vif.txt" "no price yet"

echo "== 4. Where a door is (p9, p10) =="
for way in outside center; do
  start "$J"; face=(); [ "$way" = center ] || face=(--face outside)
  W="$(made "$("$P" wall "$J" "$S" "$SIX" --points "0,0 24,0 24,16 0,16" --closed "${face[@]}" --height "9 ft" "${K[@]}")")"
  D="$(made "$("$P" type "$J" door "door 3 ft" --width "3 ft" --height "7 ft" "${K[@]}")")"
  "$P" door "$J" "$W" "$D" --offset "5 ft" --sill "0 ft" "${K[@]}" > "$T/$way.txt"
done
says p9 "$T/outside.txt" "its center 5 ft along the wall from its first point; 5 ft 3 in from the outside corner"
says p10 "$T/center.txt" "its center 5 ft along the wall from its first point"; never p10 "$T/center.txt" "outside corner"
"$P" door > "$T/usage.txt" 2>&1 || true
says p10 "$T/usage.txt" "to its center, along the wall's line from its first point"

[ "$FAILED" = 0 ] || { echo "pastcorner: FAILED"; exit 1; }
echo "pastcorner: every figure and word is as worked by hand"
