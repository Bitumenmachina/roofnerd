#!/usr/bin/env bash
# A floor says what its joists bear on (call 428). From an empty job: a floor 40 ft by 28 ft whose joists run the 28 ft;
# a bearing wall of the level below named, and each joist is two pieces; the wall moved, and the joists follow; a beam
# under part of a floor; two bearings; a bearing that cuts nothing; what is refused; a bearing that is Assumed; the wall
# taken out of the job; saved and read back.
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
echo "== 6. A bearing that cuts nothing (a wall outside the floor; a wall 3 in from the joists' ends): said, and nothing is cut =="
OUT="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "50,0 50,28" --top "$UPPER" "${K[@]}")")"
"$P" set "$J" "$FLOOR" joists_bear_on "$OUT" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 31 EA"
says "$T/of.txt" "= ~ joist longest 28 ft"
"$P" show "$J" | tr -s ' ' > "$T/show.txt"
says "$T/show.txt" "$OUT cuts none of these joists"
END="$(made "$("$P" wall "$J" "$GROUND" "$WT" --points "0,0.25 40,0.25" --top "$UPPER" "${K[@]}")")"
"$P" set "$J" "$FLOOR" joists_bear_on "$END" "${K[@]}" >/dev/null
of "$FLOOR"
says "$T/of.txt" "= ~ joists 31 EA"
"$P" show "$J" | tr -s ' ' > "$T/show.txt"
says "$T/show.txt" "$END cuts none of these joists"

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
echo "PASS"
