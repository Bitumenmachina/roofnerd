#!/usr/bin/env bash
# An opening with no leaf (contract 461A2): a cased opening and a pass-through, held as a door
# is, cut and framed as one, and never counted or priced as one. Figures by hand in
# demos/casedopening.md. Run from the repository root:  demos/casedopening.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
made() { grep -oE "[a-z]+-[0-9]+" <<<"$1" | head -1; }
has() { grep -qF -- "$2" <<<"$OUT" || { echo "FAIL: $1: not said: $2"; echo "$OUT"; exit 1; }; printf '    %s\n' "$2"; }
hasre() { grep -qE -- "$2" <<<"$OUT" || { echo "FAIL: $1: not said: $2"; echo "$OUT"; exit 1; }; printf '    %s\n' "$(grep -E -- "$2" <<<"$OUT" | head -1)"; }
lacks() { ! grep -qF -- "$2" <<<"$OUT" || { echo "FAIL: $1: said: $2"; echo "$OUT"; exit 1; }; }

"$P" new "$J" "Openings (not a real job)" >/dev/null
L="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "partition 4 1/2 in" --thickness "4 1/2 in" "${K[@]}")")"
A="$(made "$("$P" wall "$J" "$L" "$WT" --points "0,0 20,0" --height "9 ft" "${K[@]}")")"
B="$(made "$("$P" wall "$J" "$L" "$WT" --points "0,10 20,10" --height "9 ft" "${K[@]}")")"
C="$(made "$("$P" wall "$J" "$L" "$WT" --points "0,20 20,20" --height "9 ft" "${K[@]}")")"
OT="$(made "$("$P" type "$J" opening "5 ft by 80 in" --width "5 ft" --height "80 in" "${K[@]}")")"
PT="$(made "$("$P" type "$J" opening "3 ft by 2 ft" --width "3 ft" --height "2 ft" "${K[@]}")")"
DT="$(made "$("$P" type "$J" door "5 ft by 80 in door" --width "5 ft" --height "80 in" "${K[@]}")")"
OA="$(made "$("$P" opening "$J" "$A" "$OT" --offset "10 ft" --sill "0 ft" "${K[@]}")")"
"$P" door "$J" "$B" "$DT" --offset "10 ft" --sill "0 ft" "${K[@]}" >/dev/null
OC="$(made "$("$P" opening "$J" "$C" "$PT" --offset "10 ft" --sill "42 in" "${K[@]}")")"
for W in "$A" "$B"; do
  "$P" line "$J" "$W" "Wall studs, 2x4 at 16 in" studs --cost-type material >/dev/null
  "$P" line "$J" "$W" "Header stock" header_length --cost-type material >/dev/null
  "$P" line "$J" "$W" "Sheathing" net_area --cost-type material >/dev/null
done

echo "== 1. Cut and framed as a door's opening is =="
OUT="$("$P" show "$J" "$A")"; AS="$OUT"
# (The row "net area" itself, as at the end of this script.)
hasre "A's net face" '= (~)? *net area +146\.6667 SF'
hasre "A's header" 'header length +5\.25 LF'
OUT="$("$P" show "$J" "$B")"
hasre "B's net face" '= (~)? *net area +146\.6667 SF'
hasre "B's header" 'header length +5\.25 LF'
[ "$(grep -E 'studs ' <<<"$AS" | head -1 | grep -oE '[0-9]+ EA')" = "$(grep -E 'studs ' <<<"$OUT" | head -1 | grep -oE '[0-9]+ EA')" ] || { echo "FAIL: studs differ"; echo "$AS"; echo "$OUT"; exit 1; }
OUT="$("$P" show "$J" "$C")"
hasre "C's net face" '= (~)? *net area +174(\.00)? SF'

echo "== 2. The word: Opening until it is cased =="
OUT="$("$P" show "$J" "$OA")"
hasre "untrimmed" "$OA .*\[opening\]"
"$P" line "$J" "$OA" "Casing, 1x4 primed pine" casing_length --cost-type material >/dev/null
OUT="$("$P" show "$J" "$OA")"
hasre "trimmed" "$OA .*\[cased opening\]"
hasre "its casing" '18\.3333 LF'

echo "== 3. Counted as openings, never as doors =="
OUT="$("$P" takeoff "$J")"
has "takeoff" "doors 1, windows 0, cased openings 1, openings 1"
"$P" line "$J" "$OC" "Casing, 1x4 primed pine" casing_length --cost-type material >/dev/null
OUT="$("$P" show "$J" "$OC")"
hasre "a pass-through is cased all round" '10(\.00)? LF'
OUT="$("$P" takeoff "$J")"
has "takeoff" "doors 1, windows 0, cased openings 2"

echo "== 4. A door's type does not go on an opening =="
if OUT="$("$P" opening "$J" "$A" "$DT" --offset "3 ft" --sill "0 ft" "${K[@]}" 2>&1)"; then echo "FAIL: a door type taken"; exit 1; fi
hasre "refused" "door"

echo "== 5. The BIM file: an opening with nothing in it =="
"$P" export ifc "$J" "$T/out.ifc" >/dev/null
OUT="$(printf 'doors %s holes %s filled %s\n' "$(grep -c '=IFCDOOR(' "$T/out.ifc")" "$(grep -c '=IFCOPENINGELEMENT(' "$T/out.ifc")" "$(grep -c '=IFCRELFILLSELEMENT(' "$T/out.ifc")")"
has "the file" "doors 1 holes 3 filled 1"
python3 tools/ifc-check.py "$T/out.ifc"
"$P" new "$T/back.json" "Openings back (not a real job)" >/dev/null
OUT="$("$P" import ifc "$T/back.json" "$T/out.ifc" --status Assumed --source "made-up model")"; sed 's/^/  /' <<<"$OUT"
OUT="$("$P" takeoff "$T/back.json")"
has "back in" "doors ~1, windows 0"
has "back in" "openings ~2"
OUT="$("$P" show "$T/back.json")"
# The row "net area" itself: since call 464 a wall also says its faces' net areas, whose names end in the same words.
[ "$(grep -cE '= (~)? *net area +146\.6667 SF' <<<"$OUT")" = 2 ] && [ "$(grep -cE '= (~)? *net area +174(\.00)? SF' <<<"$OUT")" = 1 ] || { echo "FAIL: net areas back"; grep 'net area' <<<"$OUT"; exit 1; }
echo "PASS"
