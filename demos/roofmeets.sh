#!/usr/bin/env bash
# A roof and its walls say when they do not meet (contracts 487R2, 499R and 488F; calls 487, 490, 499 and 505). From an empty job: four walls 24 ft by
# 16 ft to their outside faces; the command line's roof with a 1 ft overhang, its plan, slope and edges beside the figures
# worked by hand; the roof 1 ft 8 in above the walls' top at their outside face, Assumed and then Known, and 6 in below it: the
# list to verify says so in one sentence, with what is priced on the roof and on those walls riding on it, and nothing is moved.
# Run from the repository root:  demos/roofmeets.sh
# The job and every price are made up (no real job data) and live in a temporary folder. The figures are worked by hand in
# demos/roofmeets.md. Every step fails the script if the program does not say what the step expects.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
A=(--status Assumed --source "made-up plan")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
lacks() { if grep -qF -- "$2" "$1"; then echo "FAIL: it says what it should not: $2"; cat "$1"; exit 1; fi; printf '    (not said: %s)\n' "$2"; }
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
# walled <file> <Known|Assumed>: the level and the four walls
walled() {
  "$P" new "$1" "A roof and its walls (not a real job)" >/dev/null
  S="$(made "$("$P" level "$1" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
  WT="$(made "$("$P" type "$1" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
  read -r SOUTH EAST NORTH WEST _ <<<"$("$P" wall "$1" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" --face outside --status "$2" --source "made-up plan" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
}
# roof <file> <points> [more]: the roof, its reply in $T/said.txt
roof() { local f="$1" pts="$2"; shift 2; "$P" roof "$f" "Main roof" --points "$pts" --pitch 6:12 --eave-height "9 ft" "$@" > "$T/said.txt"; }
# figures <file>: the roof's figures beside the hand figures
figures() {
  python3 -I - "$1" <<'PY'
import json, sys
data = json.load(open(sys.argv[1]))["data"]
of = lambda k: [e["attributes"]["pl::measure"] for e in data if e["attributes"].get("pl::class") == k]
total = lambda k, n: round(sum(m[n]["value"] for m in of(k)), 2)
got = {"plan": total("RoofPlane", "plan_area"), "slope": total("RoofPlane", "surface_area"), "eaves": total("Eave", "true_length"), "ridge": total("Ridge", "true_length"), "hips": total("Hip", "true_length")}
want = {"plan": 468.0, "slope": 523.24, "eaves": 88.0, "ridge": 8.0, "hips": 54.0}
for k in want:
    print("    %-6s by hand %7.2f   the program %7.2f" % (k, want[k], got[k]))
points = [e["attributes"]["pl::footprint"]["points"] for e in data if "pl::footprint" in e["attributes"]][0]
print("    the eave line: %s, %s, %s" % (points["value"], points["status"], points["source"]))
corners = sorted(map(tuple, points["value"]))
sys.exit(0 if got == want and corners == [(-1, -1), (-1, 17), (25, -1), (25, 17)] else "FAIL: not the roof worked by hand")
PY
}

echo "== 1. The command line's roof, 1 ft past its walls (m1 to m5) =="
J="$T/job.json"; walled "$J" Known; cp "$J" "$T/walls.json"
roof "$J" "0,0 24,0 24,16 0,16" --overhang "1 ft" "${A[@]}"
says "$T/said.txt" "overhang 1 ft from the walls' outside face"
figures "$J" | tee "$T/fig.txt"
says "$T/fig.txt" "overhang 1 ft from the walls' outside face, typed"
"$P" trim "$J" > "$T/trim.txt"
[ "$(grep -cE 'eave [1-4] .*, ~1 ft overhang\.' "$T/trim.txt")" = 4 ] || { echo "FAIL: not 1 ft at each of the four eaves"; cat "$T/trim.txt"; exit 1; }
echo "    trim: 1 ft of overhang on each of the four eaves"
for pts in "0.25,0.25 23.75,0.25 23.75,15.75 0.25,15.75" "0,16 24,16 24,0 0,0"; do
  cp "$T/walls.json" "$T/other.json"; roof "$T/other.json" "$pts" --overhang "1 ft" "${A[@]}"; figures "$T/other.json" >/dev/null
  echo "    the same from $pts"
done
cp "$T/walls.json" "$T/other.json"; roof "$T/other.json" "-1,-1 25,-1 25,17 -1,17" "${A[@]}"; figures "$T/other.json" > "$T/fig.txt"
lacks "$T/fig.txt" "overhang"
echo "    the same from the eave line itself, with no overhang said"
cp "$T/walls.json" "$T/other.json"; roof "$T/other.json" "40,0 50,0 50,10 40,10" --overhang "1 ft" "${A[@]}"
says "$T/said.txt" "overhang 1 ft from the line given"
walled "$T/unsure.json" Assumed; roof "$T/unsure.json" "0,0 24,0 24,16 0,16" --overhang "1 ft" "${K[@]}"
figures "$T/unsure.json" > "$T/fig.txt"; says "$T/fig.txt" "Assumed, made-up plan; overhang 1 ft"
for over in "12" "-1 ft"; do
  cp "$T/walls.json" "$T/refused.json"
  if roof "$T/refused.json" "0,0 24,0 24,16 0,16" --overhang "$over" "${A[@]}" 2> "$T/why.txt"; then echo "FAIL: an overhang of $over was taken"; exit 1; fi
  cmp -s "$T/walls.json" "$T/refused.json" || { echo "FAIL: a refused roof changed the file"; exit 1; }
  echo "    refused: $(head -1 "$T/why.txt")"
done
if roof "$T/refused.json" "0,0 0,0 24,0 24,16 0,16" --overhang "1 ft" "${A[@]}" 2> "$T/why.txt"; then echo "FAIL: a corner given twice was taken"; exit 1; fi
echo "    refused: $(head -1 "$T/why.txt")"

echo "== 2. The roof and the walls' tops (m6 to m12) =="
PART="$("$P" wall "$J" "$S" "$WT" --points "12,0.5 12,15.5" --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | head -1)"
ALL="$("$P" show "$J")"
ROOF="$(awk '$2=="Main" && $3=="roof"{print $1; exit}' <<<"$ALL")"
PLANE="$(awk -v r="$ROOF" '$1==r{on=1} on&&$2=="plane"&&$3=="1"{print $1; exit}' <<<"$ALL")"
price() { "$P" line "$J" "$1" "$2" "$3" --cost-type material --division "$4" >/dev/null; "$P" set "$J" "$1" unit_cost "$5" --line "$2" --status Known --source "made-up price" >/dev/null; }
price "$SOUTH" "Gypsum board" net_area 9 '$2.00/SF'
price "$PART" "Gypsum board" net_area 9 '$2.00/SF'
price "$PLANE" "Underlayment" surface_area 7 '$0.50/SF'
eave() { "$P" set "$J" "$ROOF" eave_height "$1" --status "$2" --source "made-up reading" >/dev/null; "$P" vif "$J" > "$T/vif.txt"; }
eave "8 ft 6 in" Known; lacks "$T/vif.txt" "the walls' top"
eave "10 ft 2 in" Assumed
OFF="roof 1 ft 8 in above the walls' top: 10 ft 8 in at the outside face, top at 9 ft"
says "$T/vif.txt" "~$OFF"
says "$T/vif.txt" "Main roof: eave at the walls [$ROOF] (roof): ~\$517.53, 2 lines"
says "$T/vif.txt" "Main roof: footprint, overhang and pitch [$ROOF] (roof): ~\$85.53, 1 line"
"$P" export vif "$J" "$T/verify.csv" >/dev/null
says "$T/verify.csv" "R${OFF#r}."
says "$T/verify.csv" "eave height 10 ft 2 in; at the walls' outside face 10 ft 8 in; walls' top 9 ft"
eave "10 ft 2 in" Known
says "$T/vif.txt" "~$OFF"
# The same roof with its outline, pitch and eave all Known: ~ until its height above plate is said.
cp "$T/walls.json" "$T/known.json"; "$P" roof "$T/known.json" "Main roof" --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "10 ft 2 in" --overhang "1 ft" "${K[@]}" >/dev/null
KR="$("$P" show "$T/known.json" | awk '$2=="Main" && $3=="roof"{print $1; exit}')"
"$P" vif "$T/known.json" > "$T/known.txt"; says "$T/known.txt" "~$OFF"
"$P" set "$T/known.json" "$KR" height_above_plate "0 in" "${K[@]}" >/dev/null; "$P" vif "$T/known.json" > "$T/known.txt"
says "$T/known.txt" "check: $OFF"
"$P" show "$J" > "$T/show.txt"
python3 -I - "$J" "$ROOF" "$SOUTH" <<'PY'
import json, sys
d = {e["path"]: e["attributes"] for e in json.load(open(sys.argv[1]))["data"]}
eave, wall = d[sys.argv[2]]["pl::footprint"]["eave_height"], d[sys.argv[3]]["pl::measure"]["height"]["value"]
print("    in the file: eave %s %s, the wall %s ft: nothing moved" % (eave["value"], eave["unit"], wall))
sys.exit(0 if eave["value"] == [10, 2] and wall == 9 else 1)
PY
eave "8 ft" Assumed
says "$T/vif.txt" "~roof 6 in below the walls' top: 8 ft 6 in at the outside face, top at 9 ft"
"$P" measure "$J" "$EAST" height "10 ft 8 in" --source "tape" >/dev/null
eave "10 ft 2 in" Known
says "$T/vif.txt" "roof 1 ft 8 in above the top of wall 1, wall 3, wall 4"
for w in "$SOUTH" "$NORTH" "$WEST"; do "$P" measure "$J" "$w" height "10 ft 8 in" --source "tape" >/dev/null; done
"$P" vif "$J" > "$T/vif.txt"; lacks "$T/vif.txt" "at the outside face"
"$P" check "$J"
echo "== 3. One reach for every reader (n1, n2) =="
# out <file> <points> <eave> [more]: a roof with its eave at that height, Known
out() { local f="$1" pts="$2" high="$3"; shift 3; "$P" roof "$f" "Main roof" --points "$pts" --pitch 6:12 --eave-height "$high" "$@" "${K[@]}" > "$T/said.txt"; "$P" trim "$f" > "$T/trim.txt"; "$P" check "$f" > "$T/check.txt"; "$P" vif "$f" > "$T/vif.txt"; }
eaves() { local n; n="$(grep -cE -- ", ~?$1 overhang[.]" "$T/trim.txt" || true)"; [ "$n" = "$2" ] || { echo "FAIL: overhang $1 on $n eaves, not $2"; cat "$T/trim.txt"; exit 1; }; echo "    trim: overhang $1 on $2 eaves"; }
for pair in "3 ft 10 in|3 ft 10 in|4 ft 11 in" "5 ft|5 ft|5 ft 6 in"; do
  IFS='|' read -r OVER TRIM HIGH <<<"$pair"
  cp "$T/walls.json" "$T/deep.json"; out "$T/deep.json" "0,0 24,0 24,16 0,16" "12 ft" --overhang "$OVER"
  says "$T/said.txt" "overhang $OVER from the walls' outside face"
  eaves "$TRIM" 4; lacks "$T/check.txt" "reaches"; says "$T/vif.txt" "roof $HIGH above the walls' top"
done
cp "$T/walls.json" "$T/deep.json"; out "$T/deep.json" "-5,-5 29,-5 29,21 -5,21" "12 ft"
says "$T/check.txt" "Main roof reaches 5 ft past wall 1: more than 4 ft"
says "$T/trim.txt" "no wall is found under this edge: none lies along it within 4 ft"

echo "== 4. An L (n3) =="
ELL="0,0 40,0 40,20 20,20 20,34 0,34"
"$P" new "$T/ell.json" "An L (not a real job)" >/dev/null
ES="$(made "$("$P" level "$T/ell.json" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
ET="$(made "$("$P" type "$T/ell.json" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
"$P" wall "$T/ell.json" "$ES" "$ET" --points "$ELL" --closed --height "9 ft" --face outside "${K[@]}" >/dev/null
out "$T/ell.json" "$ELL" "9 ft" --overhang "18 in"
lacks "$T/check.txt" "reaches"; eaves "1 ft 6 in" 6

echo "== 5. A house and a garage (n4, n5) =="
walled "$T/house.json" Known
"$P" wall "$T/house.json" "$S" "$WT" --points "24,0.25 39.75,0.25 39.75,15.75 24,15.75" --height "8 ft" "${K[@]}" >/dev/null
"$P" roof "$T/house.json" "House roof" --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "8 ft 6 in" --overhang "1 ft" "${K[@]}" >/dev/null
cp "$T/house.json" "$T/high.json"
out "$T/house.json" "24,0 40,0 40,16 24,16" "7 ft 6 in" --overhang "1 ft"
lacks "$T/check.txt" "no longer reaches"; lacks "$T/vif.txt" "at the outside face"
out "$T/high.json" "24,0 40,0 40,16 24,16" "8 ft" --overhang "1 ft"
says "$T/vif.txt" "roof 6 in above the walls' top: 8 ft 6 in at the outside face, top at 8 ft"

echo "== 6. No wall under a side (n6, n7) =="
cp "$T/walls.json" "$T/off.json"; out "$T/off.json" "-1,-1 25,-1 25,17 -1,17" "9 ft" --overhang "18 in"
says "$T/said.txt" "no wall under any side (south, east, north, west)"
cp "$T/walls.json" "$T/off.json"; out "$T/off.json" "0,0 24,0 24,17 0,16" "9 ft" --overhang "18 in"
says "$T/said.txt" "no wall under 1 side (north), worked from the line given"

echo "== 7. A tape, and the field's sheet (n8, n9) =="
cp "$T/walls.json" "$T/tape.json"; out "$T/tape.json" "0,0 24,0 24,16 0,16" "8 ft 6 1/4 in" --overhang "1 ft"
lacks "$T/vif.txt" "the walls' top"
cp "$T/walls.json" "$T/tape.json"; out "$T/tape.json" "0,0 24,0 24,16 0,16" "8 ft 6 3/8 in" --overhang "1 ft"
says "$T/vif.txt" "roof 3/8 in above the walls' top: 9 ft 3/8 in at the outside face, top at 9 ft"
cp "$T/walls.json" "$T/tape.json"; out "$T/tape.json" "0,0 24,0 24,16 0,16" "10 ft 2 in" --overhang "1 ft"
"$P" export field-sheet "$T/tape.json" "$T/sheet.csv" > "$T/wrote.txt"
says "$T/wrote.txt" "1 row to measure"; lacks "$T/wrote.txt" "not rows"
says "$T/sheet.csv" "Eave height, Main roof: ____ (drawn 1 ft 8 in above the walls' top: 10 ft 8 in at the outside face, top at 9 ft)"
python3 -I - "$T/sheet.csv" "$T/filled.csv" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1], encoding="utf-8-sig")))
head = next(r for r in rows if "As found" in r)
for r in rows:
    if r[-1].endswith(" eave height"):
        r[head.index("As found")], r[head.index("Measured by")] = "8 ft 6 in", "made-up framer"
csv.writer(open(sys.argv[2], "w", newline="")).writerows(rows)
PY
if "$P" import field-sheet "$T/tape.json" "$T/filled.csv" > "$T/back.txt" 2>&1; then echo "FAIL: a second reading was put over a Known one"; cat "$T/back.txt"; exit 1; fi
"$P" import field-sheet "$T/tape.json" "$T/filled.csv" --anyway > "$T/back.txt"
says "$T/back.txt" "1 value was measured"
"$P" vif "$T/tape.json" > "$T/vif.txt"; lacks "$T/vif.txt" "at the outside face"

echo "== 8. Height above plate (p1 to p3) =="
cp "$T/walls.json" "$T/plate.json"; out "$T/plate.json" "0,0 24,0 24,16 0,16" "9 ft" --overhang "1 ft"
says "$T/vif.txt" "roof 6 in above the walls' top: 9 ft 6 in at the outside face, top at 9 ft"
PR="$("$P" show "$T/plate.json" | awk '$2=="Main" && $3=="roof"{print $1; exit}')"
"$P" set "$T/plate.json" "$PR" height_above_plate "6 in" "${K[@]}" >/dev/null; "$P" vif "$T/plate.json" > "$T/vif.txt"; lacks "$T/vif.txt" "at the outside face"
"$P" set "$T/plate.json" "$PR" height_above_plate "2 in" "${K[@]}" >/dev/null; "$P" vif "$T/plate.json" > "$T/vif.txt"
says "$T/vif.txt" "check: roof 4 in above the walls' top plus 2 in above plate: 9 ft 6 in at the outside face, top at 9 ft"
"$P" show "$T/plate.json" "$PR" > "$T/show.txt"; grep -E "height above plate +2 in" "$T/show.txt"; grep -E "overhang +1 ft" "$T/show.txt"; grep -E "eave height +9 ft" "$T/show.txt"
python3 -I - "$T/plate.json" "$T/off.json" <<'PY'
import json, sys
foot = lambda f: [e["attributes"]["pl::footprint"] for e in json.load(open(f))["data"] if "pl::footprint" in e["attributes"]][0]
f = foot(sys.argv[1])
print("    in the file: overhang %s %s %s; height above plate %s %s %s" % tuple(f[k][n] for k in ("overhang", "height_above_plate") for n in ("value", "unit", "status")))
sys.exit(0 if "height_above_plate" not in foot(sys.argv[2]) else "FAIL: a height above plate nobody said is in the file")
PY

echo "== 9. The sample's roof meets its walls (s1 to s3) =="
"$P" house "$T/house40.json" >/dev/null
"$P" vif "$T/house40.json" > "$T/vif.txt"; lacks "$T/vif.txt" "at the outside face"
HR="$("$P" show "$T/house40.json" | awk '$NF=="[roof]"{print $1; exit}')"
"$P" show "$T/house40.json" "$HR" | grep -E "eave height +18\.625 ft"
echo "  PASS: the command line's roof went 1 ft past its walls and is the roof worked by hand; a roof off its walls' tops was said once, with its dollars, and nothing was moved; one reach held for every reader, an L and a garage passed check, a side with no wall was named, and the eave has its line on the field's sheet"
