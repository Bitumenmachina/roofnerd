#!/usr/bin/env bash
# A floor says what its joists bear on (call 428). From an empty job: a floor 40 ft by 28 ft whose joists run the 28 ft;
# a bearing wall of the level below named, and each joist is two pieces; the wall moved, and the joists follow; a beam
# under part of a floor; two bearings; a bearing that cuts nothing; what is refused; a bearing that is Assumed; the wall
# taken out of the job; saved and read back. Then what the judge of call 428 found, mended by call 431: no piece under
# 4 ft, a price per EA, a bearing said unknown, a bearing named as the screen names it, what does not reach the floor,
# a wall said not bearing, a wall to demolish; and by call 434: reach by the floor's thickness, shoring, the outside wall.
# By call 435: a typed height to a sixteenth, what carries says of a wall that cannot bear, a caution where no joist crosses.
# Run from the repository root:  demos/bearing.sh
# The job is made up (no real job data) and lives in a temporary folder. Every step fails the script if the program does
# not say what the step expects. The figures are worked by hand in demos/bearing.md.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
A=(--status Assumed --source "scaled off a made-up plan")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
lacks() { if grep -qF -- "$2" "$1"; then echo "FAIL: it says what it should not: $2"; cat "$1"; exit 1; fi; printf '    (not said: %s)\n' "$2"; }
refused() { if "$@" > "$T/out.txt" 2>&1; then echo "FAIL: this was taken: $*"; cat "$T/out.txt"; exit 1; fi; }
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
# One thing's lines of `show`, spaces squeezed.
of() { "$P" show "$J" | tr -s ' ' | sed -n "/^ *$1 /,/^ *[a-z]*-[0-9]* /p" > "$T/of.txt"; }

echo "== 1. A floor 40 ft by 28 ft on the upper level, joists the short way, nothing said of bearing: 31 joists of 28 ft =="
"$P" new "$J" "Bearing (not a real job)" >/dev/null
CRAWL="$(made "$("$P" level "$J" crawl --elevation "-3 ft" --height "3 ft" "${K[@]}")")"
GROUND="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
UPPER="$(made "$("$P" level "$J" upper --elevation "9 ft" --height "9 ft" "${K[@]}")")"
FT="$(made "$("$P" type "$J" floor "floor 10 in" --thickness "10 in" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "partition 4 1/2 in" --thickness "4 1/2 in" "${K[@]}")")"
BT="$(made "$("$P" type "$J" beam "beam 3 1/2 x 11 7/8" --width "3 1/2 in" --depth "11 7/8 in" "${K[@]}")")"
FLOOR="$(made "$("$P" floor "$J" "$UPPER" "$FT" --points "0,0 40,0 40,28 0,28" "${K[@]}")")"
"$P" line "$J" "$FLOOR" "Floor joists, 2x10 at 16 in" joists --cost-type material >/dev/null
"$P" line "$J" "$FLOOR" "Joist lumber" joist_length --cost-type material >/dev/null
"$P" set "$J" "$FLOOR" joists_span "the short way" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joists 31 EA"
says "$T/of.txt" "= joist length 868 LF"
says "$T/of.txt" "= joist longest 28 ft"
says "$T/of.txt" "= rim length 80 LF"
lacks "$J" "joists_bear"
cp "$T/of.txt" "$T/whole.txt"

echo
echo "== 2. A wall of the ground level down the middle (0,14 to 40,14), named: 62 joists of 14 ft, 868 LF still =="
WALL="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,14 40,14" --top "$UPPER" "${K[@]}")")"
"$P" carries "$J" "$WALL" > "$T/carries.txt"
says "$T/carries.txt" "the joists of the floor above cross it"
"$P" set "$J" "$FLOOR" joists_bear_on "$WALL" "${K[@]}" > "$T/out.txt"
says "$T/out.txt" "set $FLOOR joists bear on = $WALL (Known)"
# What the wall says of itself agrees (step 10 of the page).
"$P" carries "$J" "$WALL" > "$T/carries.txt"
says "$T/carries.txt" "[$FLOOR] bear on it, as that floor says"
lacks "$T/carries.txt" "the joists of the floor above cross it"
of "$FLOOR"
says "$T/of.txt" "= joists 62 EA"
says "$T/of.txt" "= joist length 868 LF"
says "$T/of.txt" "= joist longest 14 ft"
says "$T/of.txt" "= rim length 80 LF"
says "$T/of.txt" "= quantity: Floor joists, 2x10 at 16 in 62 EA"
says "$T/of.txt" "= quantity: Joist lumber 868 LF"
says "$T/of.txt" "joists bear on $WALL"
says "$J" "pl::joists_bear"

echo
echo "== 3. The wall moved 2 ft south: each joist is a 12 and a 16; nothing was set on the floor =="
"$P" move "$J" "$WALL" --by "0,-2" --alone "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joists 62 EA"
says "$T/of.txt" "= joist length 868 LF"
says "$T/of.txt" "= joist longest 16 ft"
"$P" move "$J" "$WALL" --by "0,2" --alone "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joist longest 14 ft"

echo
echo "== 4. A floor on the ground level over a beam from 0,14 to 20,14: 16 joists are cut and 15 are not: 47 =="
LOW="$(made "$("$P" floor "$J" "$GROUND" "$FT" --points "0,0 40,0 40,28 0,28" "${K[@]}")")"
"$P" line "$J" "$LOW" "Floor joists, 2x10 at 16 in" joists --cost-type material >/dev/null
"$P" set "$J" "$LOW" joists_span "the short way" "${K[@]}" >/dev/null
BEAM="$(made "$("$P" beam "$J" "$CRAWL" "$BT" --points "0,14 20,14" --top "3 ft" "${K[@]}")")"
"$P" set "$J" "$LOW" joists_bear_on "$BEAM" "${K[@]}" >/dev/null
of "$LOW"
says "$T/of.txt" "= joists 47 EA"
says "$T/of.txt" "= joist length 868 LF"
says "$T/of.txt" "= joist longest 28 ft"

echo
echo "== 5. Two bearings, the second wall (0,21 to 40,21) scaled off a plan: each joist is 14, 7 and 7, Assumed =="
WALL2="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,21 40,21" --top "$UPPER" "${A[@]}")")"
"$P" set "$J" "$FLOOR" joists_bear_on "$WALL, $WALL2" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 93 EA"
says "$T/of.txt" "= ~ joist length 868 LF"
says "$T/of.txt" "= ~ joist longest 14 ft"
says "$T/of.txt" "= ~ quantity: Floor joists, 2x10 at 16 in 93 EA"

echo
echo "== 6. A wall outside the floor: no joist crosses it, said, Assumed. A wall 3 in from the joists' ends: crossed, nothing cut, said =="
OUT="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "50,0 50,28" --top "$UPPER" "${K[@]}")")"
"$P" set "$J" "$FLOOR" joists_bear_on "$OUT" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 31 EA"
says "$T/of.txt" "= ~ joist longest 28 ft"
says "$T/of.txt" "= rim length 80 LF"
"$P" show "$J" | tr -s ' ' > "$T/show.txt"
says "$T/show.txt" "no joist crosses $OUT"
END="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,0.25 40,0.25" --top "$UPPER" "${K[@]}")")"
"$P" set "$J" "$FLOOR" joists_bear_on "$END" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joists 31 EA"
says "$T/of.txt" "= joist longest 28 ft"
"$P" estimate "$J" | tr -s ' ' > "$T/est.txt"
says "$T/est.txt" "no joist is cut at $END: a piece there would be under 4 ft"

echo
echo "== 7. What is refused: a name not in the job, a thing that is no wall or beam, a wall of the floor's own level; said of a wall =="
cp "$J" "$T/before.json"
refused "$P" set "$J" "$FLOOR" joists_bear_on "wall-9999" "${K[@]}"
says "$T/out.txt" "wall-9999 is not in the job"
refused "$P" set "$J" "$FLOOR" joists_bear_on "$LOW" "${K[@]}"
says "$T/out.txt" "joists bear on a wall or a beam"
UP="$(made "$("$P" wall "$J" "$UPPER" "$WT" --points "0,14 40,14" --height "8 ft" "${K[@]}")")"
cp "$J" "$T/before.json"
refused "$P" set "$J" "$FLOOR" joists_bear_on "$UP" "${K[@]}"
says "$T/out.txt" "$UP stands on this level: joists bear on a wall of a level below, or on a beam"
refused "$P" set "$J" "$WALL" joists_bear_on "$BEAM" "${K[@]}"
cmp -s "$J" "$T/before.json" || { echo "FAIL: a refusal changed the job"; exit 1; }
echo "    (the job is as it was after each refusal)"

echo
echo "== 8. The bearing itself said Assumed: the figures are Assumed =="
"$P" set "$J" "$FLOOR" joists_bear_on "$WALL" "${A[@]}" > "$T/out.txt"
says "$T/out.txt" "set $FLOOR joists bear on = $WALL (Assumed)"
of "$FLOOR"
says "$T/of.txt" "= ~ joists 62 EA"
says "$T/of.txt" "= ~ joist longest 14 ft"
"$P" set "$J" "$FLOOR" joists_bear_on "$WALL" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joists 62 EA"

echo
echo "== 9. Saved and read back the same; then the wall taken out of the job: the joists are whole, Assumed, and say so =="
"$P" show "$J" > "$T/a.txt"
cp "$J" "$T/copy.json"
"$P" show "$T/copy.json" > "$T/b.txt"
cmp -s "$T/a.txt" "$T/b.txt" || { echo "FAIL: read back, it says something else"; exit 1; }
echo "    (read back, it says the same)"
"$P" remove "$J" "$WALL" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 31 EA"
says "$T/of.txt" "= ~ joist longest 28 ft"
"$P" show "$J" | tr -s ' ' > "$T/show.txt"
says "$T/show.txt" "$WALL is not in the job: say what these bear on"

echo
echo "== 12. No piece under 4 ft: of walls at 14 ft and 17 ft the cut at 17 is not made; at 14 ft and 18 ft it is =="
J="$T/more.json"
"$P" new "$J" "Bearing, more (not a real job)" >/dev/null
GROUND="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
UPPER="$(made "$("$P" level "$J" upper --elevation "9 ft" --height "9 ft" "${K[@]}")")"
FT="$(made "$("$P" type "$J" floor "floor 10 in" --thickness "10 in" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "partition 4 1/2 in" --thickness "4 1/2 in" "${K[@]}")")"
BT="$(made "$("$P" type "$J" beam "beam 3 1/2 x 11 7/8" --width "3 1/2 in" --depth "11 7/8 in" "${K[@]}")")"
FLOOR="$(made "$("$P" floor "$J" "$UPPER" "$FT" --points "0,0 40,0 40,28 0,28" "${K[@]}")")"
"$P" line "$J" "$FLOOR" "Floor joists, 2x10 at 16 in" joists --cost-type material >/dev/null
"$P" set "$J" "$FLOOR" unit_cost '$12.50/EA' "${K[@]}" --line "Floor joists, 2x10 at 16 in" >/dev/null
"$P" set "$J" "$FLOOR" joists_span "the short way" "${K[@]}" >/dev/null
WALL="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,14 40,14" --top "$UPPER" "${K[@]}")")"
W17="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,17 40,17" --top "$UPPER" "${K[@]}")")"
"$P" set "$J" "$FLOOR" joists_bear_on "$WALL, $W17" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joists 62 EA"
says "$T/of.txt" "= joist longest 14 ft"
"$P" estimate "$J" | tr -s ' ' > "$T/est.txt"
says "$T/est.txt" "no joist is cut at $W17: a piece there would be under 4 ft"
"$P" move "$J" "$W17" --by "0,1" --alone "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joists 93 EA"
says "$T/of.txt" "= joist longest 14 ft"
"$P" remove "$J" "$W17" >/dev/null

echo
echo "== 13. A price per EA: cut, the line is 62 EA at \$12.50, \$775.00, and says an EA is one piece and the lap is left out =="
"$P" set "$J" "$FLOOR" joists_bear_on "$WALL" "${K[@]}" >/dev/null
"$P" estimate "$J" | tr -s ' ' > "$T/est.txt"
says "$T/est.txt" "62.00 EA"
says "$T/est.txt" "\$775.00"
says "$T/est.txt" "an EA is one piece between bearings"
says "$T/est.txt" "the lap over a bearing is not in these lengths"

echo
echo "== 14. The bearing said unknown: 31 joists of 28 ft, Assumed, and they say so; the band is as sure as it was =="
"$P" set "$J" "$FLOOR" joists_bear_on unknown --status Unknown --source "made up" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 31 EA"
says "$T/of.txt" "= ~ joist longest 28 ft"
says "$T/of.txt" "= rim length 80 LF"
"$P" estimate "$J" | tr -s ' ' > "$T/est.txt"
says "$T/est.txt" "what these bear on is not known"

echo
echo "== 15. Named as the screen names it: the wall's name from show, in capitals; held by what is in the brackets =="
NAME="$("$P" show "$J" "$WALL" | head -1 | tr -s ' ' | sed -e "s/^ *$WALL //" -e 's/ *\[.*$//')"
[ -n "$NAME" ] && [ "$NAME" != "$WALL" ] || { echo "FAIL: show does not give the wall a name: $NAME"; exit 1; }
"$P" set "$J" "$FLOOR" joists_bear_on "$(tr '[:lower:]' '[:upper:]' <<<"$NAME")" "${K[@]}" > "$T/out.txt"
says "$T/out.txt" "set $FLOOR joists bear on = $WALL (Known)"
of "$FLOOR"
says "$T/of.txt" "= joists 62 EA"

echo
echo "== 16. What does not reach the floor, and a wall said not bearing: refused; said not bearing after, or to demolish: Assumed, and said =="
cp "$J" "$T/before.json"
LOWW="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,20 40,20" --height "4 ft" "${K[@]}")")"
SEVEN="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,24 40,24" --height "7 ft" "${K[@]}")")"
HIGH="$(made "$("$P" beam "$J" "$UPPER" "$BT" --points "0,20 40,20" --top "8 ft" "${K[@]}")")"
NOT="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,8 40,8" --top "$UPPER" "${K[@]}")")"
"$P" set "$J" "$NOT" bearing "not bearing" "${K[@]}" >/dev/null
cp "$J" "$T/before.json"
refused "$P" set "$J" "$FLOOR" joists_bear_on "$LOWW" "${K[@]}"
says "$T/out.txt" "$LOWW stops 5.00 ft under this floor"
refused "$P" set "$J" "$FLOOR" joists_bear_on "$SEVEN" "${K[@]}"
says "$T/out.txt" "$SEVEN stops 2.00 ft under this floor"
refused "$P" set "$J" "$FLOOR" joists_bear_on "ground" "${K[@]}"
says "$T/out.txt" "ground is a level: joists bear on a wall or a beam"
refused "$P" set "$J" "$FLOOR" joists_bear_on "$HIGH" "${K[@]}"
says "$T/out.txt" "$HIGH tops out 8.00 ft above this floor's level"
refused "$P" set "$J" "$FLOOR" joists_bear_on "$NOT" "${K[@]}"
says "$T/out.txt" "$NOT is said not bearing"
cmp -s "$J" "$T/before.json" || { echo "FAIL: a refusal changed the job"; exit 1; }
echo "    (the job is as it was after each refusal)"
"$P" set "$J" "$WALL" bearing "not bearing" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 31 EA"
"$P" estimate "$J" | tr -s ' ' > "$T/est.txt"
says "$T/est.txt" "$WALL is said not bearing"
"$P" check "$J" > "$T/check.txt" 2>&1 || true
says "$T/check.txt" "is said not bearing, and"
says "$T/check.txt" "says its joists bear on it"
says "$T/check.txt" "[$FLOOR] says its joists bear on it: $WALL is said not bearing."
"$P" set "$J" "$WALL" bearing "bearing" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joists 62 EA"
"$P" mark "$J" "$WALL" demolish "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 62 EA"
"$P" estimate "$J" | tr -s ' ' > "$T/est.txt"
says "$T/est.txt" "$WALL comes down"
"$P" mark "$J" "$WALL" temporary "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 62 EA"
"$P" estimate "$J" | tr -s ' ' > "$T/est.txt"
says "$T/est.txt" "$WALL is temporary"

echo
echo "== 17. The outside wall under the joists' ends named: nothing is cut and nothing is said of it; the figures are as sure as they were =="
EDGE="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,0 40,0" --top "$UPPER" "${K[@]}")")"
"$P" set "$J" "$FLOOR" joists_bear_on "$EDGE" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joists 31 EA"
says "$T/of.txt" "= joist longest 28 ft"
"$P" estimate "$J" | tr -s ' ' > "$T/est.txt"
lacks "$T/est.txt" "no joist"

echo
echo "== 18. Call 435: a height typed in decimal feet is taken to a sixteenth; carries does not say joists bear on a wall said not bearing; check cautions a bearing no joist crosses =="
TYPED="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,11 40,11" --height "8.0833333 ft" "${K[@]}")")"
"$P" set "$J" "$FLOOR" joists_bear_on "$TYPED" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= joists 62 EA"
says "$T/of.txt" "= joist longest 17 ft"
"$P" carries "$J" "$TYPED" > "$T/carries.txt"
says "$T/carries.txt" "[$FLOOR] bear on it, as that floor says"
"$P" set "$J" "$TYPED" bearing "not bearing" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 31 EA"
"$P" carries "$J" "$TYPED" > "$T/carries.txt"
says "$T/carries.txt" "[$FLOOR] says its joists bear on it and they do not: $TYPED is said not bearing"
lacks "$T/carries.txt" "bear on it, as that floor says"
OFF="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "60,0 60,28" --top "$UPPER" "${K[@]}")")"
"$P" set "$J" "$FLOOR" joists_bear_on "$OFF" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 31 EA"
"$P" check "$J" > "$T/check.txt" 2>&1 || true
says "$T/check.txt" "[$FLOOR] says its joists bear on it: no joist crosses $OFF."
"$P" carries "$J" "$OFF" > "$T/carries.txt"
says "$T/carries.txt" "[$FLOOR] says its joists bear on it and they do not: no joist crosses $OFF"
lacks "$T/carries.txt" "bear on it, as that floor says"

echo
echo "PASS"
