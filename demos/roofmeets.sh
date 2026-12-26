#!/usr/bin/env bash
# A roof and its walls say when they do not meet (contract 487R2; calls 487 and 490). From an empty job: four walls 24 ft by
# 16 ft to their outside faces; the command line's roof with a 1 ft overhang, its plan, slope and edges beside the figures
# worked by hand; the eave set 1 ft 2 in above the walls' top, Assumed and then Known, and 1 ft below it: the list to verify
# says so in one sentence, with what is priced on the roof and on those walls riding on it, and nothing is moved.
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
[ "$(grep -cE 'eave [1-4] .*overhang ~1 ft' "$T/trim.txt")" = 4 ] || { echo "FAIL: not 1 ft at each of the four eaves"; cat "$T/trim.txt"; exit 1; }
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

echo "== 2. The eave and the walls' tops (m6 to m12) =="
PART="$("$P" wall "$J" "$S" "$WT" --points "12,0.5 12,15.5" --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | head -1)"
ALL="$("$P" show "$J")"
ROOF="$(awk '$2=="Main" && $3=="roof"{print $1; exit}' <<<"$ALL")"
PLANE="$(awk -v r="$ROOF" '$1==r{on=1} on&&$2=="plane"&&$3=="1"{print $1; exit}' <<<"$ALL")"
price() { "$P" line "$J" "$1" "$2" "$3" --cost-type material --division "$4" >/dev/null; "$P" set "$J" "$1" unit_cost "$5" --line "$2" --status Known --source "made-up price" >/dev/null; }
price "$SOUTH" "Gypsum board" net_area 9 '$2.00/SF'
price "$PART" "Gypsum board" net_area 9 '$2.00/SF'
price "$PLANE" "Underlayment" surface_area 7 '$0.50/SF'
eave() { "$P" set "$J" "$ROOF" eave_height "$1" --status "$2" --source "made-up reading" >/dev/null; "$P" vif "$J" > "$T/vif.txt"; }
"$P" vif "$J" > "$T/vif.txt"; lacks "$T/vif.txt" "the walls' top"
eave "10 ft 2 in" Assumed
says "$T/vif.txt" "~eave 1 ft 2 in above the walls' top"
says "$T/vif.txt" "Main roof [$ROOF] (roof): ~\$508.53, 2 lines"
says "$T/vif.txt" "Main roof [$ROOF] (roof): ~\$85.53, 1 line"
"$P" export vif "$J" "$T/verify.csv" >/dev/null
says "$T/verify.csv" "Eave 1 ft 2 in above the walls' top."
says "$T/verify.csv" "eave height 10 ft 2 in; walls' top 9 ft"
eave "10 ft 2 in" Known
says "$T/vif.txt" "check: eave 1 ft 2 in above the walls' top"
"$P" show "$J" > "$T/show.txt"
python3 -I - "$J" "$ROOF" "$SOUTH" <<'PY'
import json, sys
d = {e["path"]: e["attributes"] for e in json.load(open(sys.argv[1]))["data"]}
eave, wall = d[sys.argv[2]]["pl::footprint"]["eave_height"], d[sys.argv[3]]["pl::measure"]["height"]["value"]
print("    in the file: eave %s %s, the wall %s ft: nothing moved" % (eave["value"], eave["unit"], wall))
sys.exit(0 if eave["value"] == [10, 2] and wall == 9 else 1)
PY
eave "8 ft" Assumed
says "$T/vif.txt" "~eave 1 ft below the walls' top"
"$P" measure "$J" "$EAST" height "10 ft 2 in" --source "tape" >/dev/null
eave "10 ft 2 in" Known
says "$T/vif.txt" "eave 1 ft 2 in above the top of wall 1, wall 3, wall 4"
for w in "$SOUTH" "$NORTH" "$WEST"; do "$P" measure "$J" "$w" height "10 ft 2 in" --source "tape" >/dev/null; done
"$P" vif "$J" > "$T/vif.txt"; lacks "$T/vif.txt" "above the"
"$P" check "$J"
echo "  PASS: the command line's roof went 1 ft past its walls and is the roof worked by hand; an eave off its walls' tops was said once, with its dollars, and nothing was moved"
