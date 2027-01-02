#!/usr/bin/env bash
# A tape's reading is taken, whatever it reads (call 462 part D). The figures are worked by hand in demos/tape.md.
# Run from the repository root:  demos/tape.sh
# Every job is made up and lives in a temporary folder. Every step fails the script if the program does not do what it says.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
FAILED=0
# KEEP_GOING=1 says every step that fails, not the first alone (for the red run).
fail() { echo "FAIL: $1"; [ -n "${KEEP_GOING:-}" ] || exit 1; FAILED=$((FAILED + 1)); }
says() { if grep -qF -- "$2" "$1"; then printf '    %s\n' "$2"; else fail "it does not say: $2"; cut -c1-240 "$1" | head -12; fi; }
not_said() { if grep -qF -- "$2" "$1"; then fail "it says: $2"; fi; }
same_file() { cmp -s "$1" "$2" || fail "$3"; }
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1"; }
last() { sed -En '1{s/^[^:]*: //; s/,.*//; p}' <<<"$1"; }
K=(--status Known --source plan)
A=(--status Assumed --source traced)
JM=(--source "JM, tape")
m() { "$P" measure "$@" > "$T/out.txt" 2>&1 || true; }                 # what it says, taken or refused
refused() { local job="$1"; cp "$job" "$T/kept.json"; if "$P" measure "$@" > "$T/out.txt" 2>&1; then fail "accepted: $*"; fi; same_file "$job" "$T/kept.json" "a refusal changed the job"; }
line() { "$P" line "$1" "$2" "$3" "$4" --class material >/dev/null; "$P" set "$1" "$2" unit_cost "$5" --line "$3" "${K[@]}" >/dev/null; }
estimate() { "$P" estimate "$1" | tr -s ' ' > "$T/sheet.txt"; }
house_a() {
  "$P" new "$1" "House A (made up)" >/dev/null
  G="$(made "$("$P" level "$1" ground --elevation "0 ft" --height "9 ft" "${A[@]}")")"
  U="$(made "$("$P" level "$1" upper --elevation "9 ft" --height "8 ft" "${A[@]}")")"
  WT="$(made "$("$P" type "$1" wall "ext 6" --thickness "6 in" "${A[@]}")")"
  DT="$(made "$("$P" type "$1" door entry --width "3 ft" --height "7 ft" "${A[@]}")")"
  W1="$(last "$("$P" wall "$1" "$G" "$WT" --points "0,0 20,0" --top "$U" "${A[@]}")")"
  W2="$(last "$("$P" wall "$1" "$G" "$WT" --points "20,0 20,10" --top "$U" "${A[@]}")")"
  D="$(made "$("$P" door "$1" "$W1" "$DT" --offset "5 ft" --sill "0 ft" "${A[@]}")")"
  line "$1" "$W1" Siding net_area '$6/SF'
  line "$1" "$W1" Plate plan_length '$2/LF'
  line "$1" "$W2" Siding net_area '$6/SF'
  line "$1" "$D" "Door casing" "2*height + width" '$3/LF'
  "$P" set "$1" job-0001 overhead 10 "${K[@]}" >/dev/null
  "$P" set "$1" job-0001 profit 10 "${K[@]}" >/dev/null
}

house_a "$T/a.json"
estimate "$T/a.json"
echo "== House A as traced =="
says "$T/sheet.txt" "PRICE ~\$1,951.13"

echo
echo "== 1. The same two readings in either order =="
cp "$T/a.json" "$T/one.json"; cp "$T/a.json" "$T/two.json"
m "$T/one.json" "$G" elevation same "${JM[@]}"
m "$T/one.json" "$G" "level height" "8' 10\"" "${JM[@]}"
says "$T/out.txt" "upper's floor is now at 8' 10\", Known"
m "$T/two.json" "$G" "level height" "8' 10\"" "${JM[@]}"
m "$T/two.json" "$G" elevation same "${JM[@]}"
says "$T/out.txt" "upper's floor is now at 8' 10\", Known"
for verb in estimate vif; do
  "$P" "$verb" "$T/one.json" > "$T/x.txt"; "$P" "$verb" "$T/two.json" > "$T/y.txt"
  same_file "$T/x.txt" "$T/y.txt" "$verb differs with the order the readings were typed in"
done
estimate "$T/two.json"; says "$T/sheet.txt" "PRICE ~\$1,914.22"

echo
echo "== 2. Two floors that agree leave the height between them Known, as two that differ do =="
for reading in same "9 ft 1 in"; do
  cp "$T/a.json" "$T/b.json"
  m "$T/b.json" "$G" elevation same "${JM[@]}"
  m "$T/b.json" "$U" elevation "$reading" "${JM[@]}"
  says "$T/out.txt" "ground's level height is now $([ "$reading" = same ] && echo "9' 0\"" || echo "9' 1\""), Known"
  "$P" vif "$T/b.json" > "$T/vif.txt"
  not_said "$T/vif.txt" "ground [$G]"
done

echo
echo "== 3. One door of a type measured: ten are changed, and it says so =="
TEN="$T/ten.json"
"$P" new "$TEN" "Ten doors (made up)" >/dev/null
L="$(made "$("$P" level "$TEN" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT10="$(made "$("$P" type "$TEN" wall "wall" --thickness "6 in" "${K[@]}")")"
HD="$(made "$("$P" type "$TEN" door "Hall door" --width "3 ft" --height "7 ft" "${A[@]}")")"
W10="$(last "$("$P" wall "$TEN" "$L" "$WT10" --points "0,0 60,0" --height "9 ft" "${K[@]}")")"
for i in 0 1 2 3 4 5 6 7 8 9; do
  DD="$(made "$("$P" door "$TEN" "$W10" "$HD" --offset "$((3 + 5 * i)) ft" --sill "0 ft" "${K[@]}")")"
  line "$TEN" "$DD" "Casing" "2*height + width" '$3/LF'
done
"$P" set "$TEN" job-0001 overhead 0 "${K[@]}" >/dev/null; "$P" set "$TEN" job-0001 profit 0 "${K[@]}" >/dev/null
"$P" export field-sheet "$TEN" "$T/ten.csv" >/dev/null
says "$T/ten.csv" "It stands for 10 doors"
m "$TEN" "$HD" width "2' 8\"" "${JM[@]}"
says "$T/out.txt" "10 doors are of this type and changed with it"
says "$T/out.txt" "the price was \$510.00 and is \$500.00"

echo
echo "== 4. A wall's length =="
cp "$T/a.json" "$T/w.json"
m "$T/w.json" "$W1" "wall line" "20' 1\"" "${JM[@]}"
says "$T/out.txt" "wall 1: wall line is 20' 1\" on its outside face, measured (it was 20' 3\", Assumed: traced)"
says "$T/out.txt" "its west end, which no wall meets, moved 2 in; its east end stays on wall 2"
says "$T/out.txt" "where it stands was not measured"
says "$T/out.txt" "door 1 stays where it is in the house: 4' 10\" from that end now"
"$P" price "$T/w.json" > "$T/sheet.txt"; says "$T/sheet.txt" "1,603.17"
BOX="$T/box.json"
"$P" new "$BOX" "A box (made up)" >/dev/null
BL="$(made "$("$P" level "$BOX" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
BT="$(made "$("$P" type "$BOX" wall "ext" --thickness "6 in" "${K[@]}")")"
WALLS="$("$P" wall "$BOX" "$BL" "$BT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${A[@]}" | sed -En '1{s/^[^:]*: //; s/,//g; p}')"
read -r B1 _ _ B4 <<<"$WALLS"
refused "$BOX" "$B1" "wall line" "24' 4\"" "${JM[@]}"
says "$T/out.txt" "wall 4, 2 in east, or wall 2, 2 in west"
m "$BOX" "$B4" "wall line" same "${JM[@]}"
m "$BOX" "$B1" "wall line" "24' 4\"" "${JM[@]}"
says "$T/out.txt" "wall 1: wall line is 24' 4\" on its outside face, measured"
says "$T/out.txt" "wall 2 moved 2 in west, the only way it can be so"

echo
echo "== 5. A thing's size, and what nobody knew =="
V="$(made "$("$P" place "$BOX" "$BL" furnishing Vanity --at "5,2" --offset "0 ft" --size "3,1.75,2.8" "${A[@]}")")"
m "$BOX" "$V" width "2' 6\"" "${JM[@]}"
says "$T/out.txt" "Vanity: width is 2' 6\", measured (it was 3' 0\", Assumed: traced)"
says "$T/out.txt" "its depth and its height are still to measure"
B="$(made "$("$P" place "$BOX" "$BL" equipment Boiler --at "12,8" --offset "0 ft" "${A[@]}")")"
refused "$BOX" "$B" width "2' 6\"" "${JM[@]}"
says "$T/out.txt" "measure all three"
m "$BOX" "$B" size "2 ft 6 in x 2 ft x 4 ft" "${JM[@]}"
says "$T/out.txt" "Boiler: size is 2' 6\" x 2' 0\" x 4' 0\", measured (it was not known"
"$P" sixteen "$T/house.json" >/dev/null
SUM="$(sha256sum "$T/house.json" | cut -c1-16)"
"$P" export field-sheet "$T/house.json" "$T/house.csv" >/dev/null
says "$T/house.csv" "Write the name of the type it is"
# A row's reference has the thing's number (call 464): which are pipes is read off the job.
UNK="$(python3 -I - "$T/house.csv" "$T/house.json" <<'PY'
import csv, re, sys
pipes = {str(int(p[5:])): p for p in re.findall(r'"(pipe-[0-9]+)"', open(sys.argv[2], encoding="utf-8").read())}
for r in csv.reader(open(sys.argv[1], newline="", encoding="utf-8")):
    if len(r) > 9 and r[4] == "Unknown" and r[9].split()[0] in pipes and r[9].endswith(" type"):
        print(pipes[r[9].split()[0]]); break
PY
)"
refused "$T/house.json" "$UNK" type "gold plated" "${JM[@]}"
says "$T/out.txt" "the job has no type of pipe called \"gold plated\""
NAME="$(python3 -I - "$T/house.json" <<'PY'
import re, sys
print(re.search(r'"(Pipe [^"]*)"', open(sys.argv[1], encoding="utf-8").read()).group(1))
PY
)"
# On a sheet, words are tried on the value first and kept as the field's note when it does not take them (call 461 point 4).
cp "$T/house.json" "$T/house2.json"
python3 -I - "$T/house.csv" "$T/back.csv" "$NAME" "$T/house.json" <<'PY'
import csv, re, sys
numbers = {str(int(p)) for p in re.findall(r'"pipe-([0-9]+)"', open(sys.argv[4], encoding="utf-8").read())}
rows = list(csv.reader(open(sys.argv[1], newline="", encoding="utf-8")))
pipes = [r for r in rows if len(r) > 9 and r[4] == "Unknown" and r[9].split()[0] in numbers and r[9].endswith(" type")]
assert len(pipes) >= 2, len(pipes)
pipes[0][6], pipes[1][6] = sys.argv[3], "looks like copper"
pipes[0][7] = pipes[1][7] = "JM"  # a row that names no one is not taken (call 567)
csv.writer(open(sys.argv[2], "w", newline="", encoding="utf-8")).writerows(rows)
PY
"$P" import field-sheet "$T/house2.json" "$T/back.csv" > "$T/out.txt" 2>&1 || true
says "$T/out.txt" "type is $NAME, found on site (it was not known"
says "$T/out.txt" "noted \"looks like copper\"; it is still not known, still to verify"
says "$T/out.txt" "1 row taken, 1 kept as a note, 0 not taken."
m "$T/house.json" "$UNK" type "$NAME" "${JM[@]}"
says "$T/out.txt" "type is $NAME, found on site (it was not known"

echo
echo "== 6. A reading far from what was drawn is asked about =="
cp "$T/a.json" "$T/wild.json"
refused "$T/wild.json" "$G" "level height" "90 ft" "${JM[@]}"
says "$T/out.txt" "over twice the 9 ft the job has"
says "$T/out.txt" "the price would go from \$1,951.13 to \$19,886.96"
refused "$T/wild.json" "$WT" "wall thickness" "2 in" "${JM[@]}"
says "$T/out.txt" "under half the 6 in the job has"
"$P" export field-sheet "$T/wild.json" "$T/wild.csv" >/dev/null
python3 -I - "$T/wild.csv" "$((10#${G##*-})) level height" "90 ft" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1], newline="", encoding="utf-8")))
for r in rows:
    if len(r) > 9 and r[9] == sys.argv[2]: r[6], r[7] = sys.argv[3], "JM"
csv.writer(open(sys.argv[1], "w", newline="", encoding="utf-8")).writerows(rows)
PY
"$P" import field-sheet "$T/wild.json" "$T/wild.csv" > "$T/out.txt" 2>&1 || true
says "$T/out.txt" "the price would go from \$1,951.13 to \$19,886.96"
same_file "$T/wild.json" "$T/a.json" "a wild row changed the job"
# The wild row is named and the row beside it is taken (call 461 point 4).
cp "$T/a.json" "$T/wild2.json"
python3 -I - "$T/wild.csv" "$((10#${G##*-})) elevation" "same" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1], newline="", encoding="utf-8")))
hit = [r for r in rows if len(r) > 9 and r[9] == sys.argv[2]]
assert len(hit) == 1, [r[9] for r in rows if len(r) > 9]
hit[0][6], hit[0][7] = sys.argv[3], "JM"
csv.writer(open(sys.argv[1], "w", newline="", encoding="utf-8")).writerows(rows)
PY
"$P" import field-sheet "$T/wild2.json" "$T/wild.csv" > "$T/out.txt" 2>&1 || true
says "$T/out.txt" "over twice the 9 ft the job has"
says "$T/out.txt" "1 row taken, 1 not taken."
m "$T/wild.json" "$G" "level height" "90 ft" "${JM[@]}" --anyway
says "$T/out.txt" "the price was \$1,951.13 and is \$19,886.96"

echo
echo "== 7. What the price and the clashes did =="
C="$T/clash.json"
eval "$(demos/field-job.sh "$C")"
m "$C" "$PIPE_A" "height above its level" "7 ft" "${JM[@]}"
says "$T/out.txt" "clash cleared: duct 1 and pipe 1 no longer clash"
says "$T/out.txt" "the price is \$628.69, as it was"
m "$C" "$PIPE_A" "height above its level" "8 ft" "${JM[@]}"
says "$T/out.txt" "a new clash to verify in the field: duct 1 and pipe 1, overlap 5 in"

echo
echo "== 8. A type named for its size, and the fittings on it =="
N="$T/named.json"
"$P" new "$N" "A trunk (made up)" >/dev/null
NL="$(made "$("$P" level "$N" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
NT="$(made "$("$P" type "$N" duct "Duct 16 in x 8 in, assumed" --width "16 in" --depth "8 in" "${A[@]}")")"
"$P" run "$N" "$NL" duct "$NT" --points "0,0 10,0 10,10 20,10" --height "8 ft" "${A[@]}" >/dev/null
"$P" fitting "$N" --all "${A[@]}" >/dev/null
m "$N" "$NT" depth "10 in" "${JM[@]}"
says "$T/out.txt" "3 ducts are of this type and changed with it"
says "$T/out.txt" "it is called Duct 16 in x 10 in, assumed now"
says "$T/out.txt" "keep the size they were made"
m "$N" "$NT" width same "${JM[@]}"
says "$T/out.txt" "it is called Duct 16 in x 10 in now"

echo
echo "== 9. The sample whole house =="
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
[ "$SUM" = "3c22b2aa849db36e" ] || fail "the sample whole house is $SUM"
echo "    buildos sixteen: sha256 $SUM"
echo
if [ "$FAILED" -gt 0 ]; then echo "tape: $FAILED steps FAILED"; exit 1; fi
echo "tape: PASS"
