#!/usr/bin/env bash
# A floor laid by its walls follows them; which line of the walls it goes to is a value, said and
# settable; a space with no room is said and can be left open. demos/slabfollows.md has the
# figures worked by hand. Run from the repository root:  demos/slabfollows.sh
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
FAILED=0
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' | head -1; }
is() { if [ "$2" = "$3" ]; then printf '  PASS %-66s %s\n' "$1" "$2"; else printf '  FAIL %-66s got %s, by hand %s\n' "$1" "$2" "$3"; FAILED=1; fi; }
# $1 what, $2 the text, then each thing it has to say
says() { local what="$1" text="$2" ok=yes; shift 2; for s in "$@"; do grep -qF -- "$s" <<<"$text" || { ok="no: $s"; break; }; done; is "$what" "$ok" yes; [ "$ok" = yes ] || sed 's/^/       | /' <<<"$text" | head -12; }
silent() { if grep -qF -- "$3" <<<"$2"; then is "$1" "says: $3" silent; else is "$1" silent silent; fi; }
fig() { # $1 job, $2 floor: its area, its edge and how sure, to four places
  python3 -I - "$1" "$2" <<'PY'
import sys, json
e = next((x for x in json.load(open(sys.argv[1]))["data"] if x["path"] == sys.argv[2]), None)
m = e and e["attributes"].get("pl::measure", {})
print("no floor" if not m else "%s SF %s LF %s" % (round(m["plan_area"]["value"], 4), round(m["perimeter"]["value"], 4), m["plan_area"]["status"]))
PY
}
start() { # $1 job: a level S, a 6 in wall type W, a slab type FT
  "$P" new "$1" "Made up (not a real job)" >/dev/null
  S="$("$P" level "$1" ground --elevation "0 ft" --height "9 ft" "${K[@]}" | made)"
  W="$("$P" type "$1" wall "2x6 wall" --thickness "6 in" "${K[@]}" | made)"
  FT="$("$P" type "$1" floor "House slab, 4 in" --thickness "4 in" "${K[@]}" | made)"
}
wall() { "$P" wall "$1" "$S" "${4:-$W}" --points "$2" ${3:+$3} --height "9 ft" "${K[@]}"; }
house() { start "$1"; wall "$1" "0,0 32,0 32,24 0,24" --closed >/dev/null; }
lay() { local J="$1"; shift; OUT="$("$P" floor "$J" "$S" "$FT" "$@" "${K[@]}" 2>&1)"; RC=$?; F="$(made <<<"$OUT")"; }

echo "== 1. It follows its walls =="
J="$T/a.json"; house "$J"; lay "$J" --walls
is "as laid" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Known"
says "the reply says its area, its edge and the line" "$OUT" "796.25 SF, 114 LF, to the outside face of the walls"
"$P" import assemblies "$J" starter >/dev/null; "$P" apply "$J" "$F" "Slab on grade, by its thickness" --source "made up" >/dev/null
cp "$J" "$T/priced.json"
OUT="$("$P" measure "$J" "$W" "wall thickness" "10 in" --source tape)"
is "the walls measured 10 in" "$(fig "$J" "$F")" "815.3611 SF 115.3333 LF Known"
says "the reply says the floor, before and after" "$OUT" "floor 1 follows its walls" "796.25 SF" "815.36 SF" "115.33 LF"
"$P" export estimate "$J" "$T/e.csv" >/dev/null
is "its concrete, with 5%" "$(python3 -I -c 'import csv,sys;print(next(r["Quantity"]+" "+r["Unit"] for r in csv.DictReader(open(sys.argv[1])) if r["Line"]=="Slab concrete"))' "$T/e.csv")" "10.5695 CY"
J="$T/b.json"; house "$J"; lay "$J" --walls; EAST="$(python3 -I -c 'import json,sys;print(next(x["path"] for x in json.load(open(sys.argv[1]))["data"] if x["attributes"].get("pl::wall",{}).get("line",{}).get("value")==[[32.0,0.0],[32.0,24.0]]))' "$J")"
OUT="$("$P" remove "$J" "$EAST")"
is "the east wall out: the last outline, Assumed" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Assumed"
says "the reply says why" "$OUT" "floor 1" "its walls no longer enclose it"
says "check names it" "$("$P" check "$J")" "floor 1" "its walls no longer enclose it"
W12="$("$P" type "$J" wall "12 in wall" --thickness "12 in" "${K[@]}" | made)"
OUT="$(wall "$J" "32,0 32,24" "" "$W12")"
is "drawn again, 12 in" "$(fig "$J" "$F")" "802.375 SF 114.5 LF Known"
says "the reply says it" "$OUT" "floor 1 follows its walls" "802.38 SF" "114.5 LF"
silent "check has nothing to say of it now" "$("$P" check "$J")" "enclose"
J="$T/c.json"; house "$J"; lay "$J" --walls; OUT="$(wall "$J" "32,0 44,0 44,24 32,24")"
is "an addition drawn on the east" "$(fig "$J" "$F")" "1090.25 SF 138.0 LF Known"
says "the reply says it" "$OUT" "796.25 SF" "1,090.25 SF"
J="$T/d.json"; start "$J"; W12="$("$P" type "$J" wall "12 in wall" --thickness "12 in" "${K[@]}" | made)"
FRONT="$(wall "$J" "0,0 16,0" "" "$W12" | grep -oE 'wall-[0-9]+' | head -1)"; wall "$J" "16,0 32,0 32,24 0,24 0,0" >/dev/null; lay "$J" --walls
is "a front half 12 in" "$(fig "$J" "$F" | cut -d' ' -f1)" "800.3125"
OUT="$("$P" move "$J" "$FRONT" --by "0,-2" "${K[@]}")"
is "half the front moved 2 ft, the other half turned" "$(fig "$J" "$F" | awk '{printf "%.2f %.2f %s", $1, $3, $5}')" "848.84 116.57 Known"
says "the reply says it" "$OUT" "800.31 SF" "848.84 SF"
silent "check blames no wall" "$("$P" check "$J")" "past"

echo "== 1b. By its corners from then on; the field list =="
J="$T/e.json"; house "$J"; lay "$J" --walls
OUT="$("$P" measure "$J" "$F" boundary same --source tape)"; says "its boundary found as drawn" "$OUT" "no longer follows its walls"
"$P" measure "$J" "$W" "wall thickness" "10 in" --source tape >/dev/null
is "the walls measured after: it stays" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Known"
J="$T/f.json"; start "$J"; "$P" wall "$J" "$S" "$W" --points "0,0 32,0 32,24 0,24" --closed --height "9 ft" --status Assumed --source traced >/dev/null; lay "$J" --walls
"$P" line "$J" "$F" "Finish" plan_area --cost-type material >/dev/null; "$P" set "$J" "$F" unit_cost '$2.00/SF' --line Finish "${K[@]}" >/dev/null
OUT="$("$P" vif "$J")"
silent "the boundary is not asked for" "$OUT" "boundary"
says "the walls are, with the floor's dollars on them" "$OUT" 'wall line' '$1,592.50'
is "on each of the four" "$(grep -c '^ *[0-9]*\.\? *.*1,592.50.*wall\|wall.*1,592.50' <<<"$OUT")" 4

echo "== 2. The line is a value =="
named() { # $1 name, $2 thickness, $3 by hand, $4 a basement below
  local J="$T/n.json"; rm -f "$J"; start "$J"
  [ -n "${4:-}" ] && "$P" level "$J" basement --elevation "-9 ft" --height "9 ft" "${K[@]}" >/dev/null
  wall "$J" "0,0 32,0 32,24 0,24" --closed >/dev/null
  FT="$("$P" type "$J" floor "$1" --thickness "$2" "${K[@]}" | made)"; lay "$J" --walls
  is "$1${4:+, a basement below}" "$(fig "$J" "$F" | cut -d' ' -f1-4)" "$3"
}
OUTSIDE="796.25 SF 114.0 LF"; CENTER="768.0 SF 112.0 LF"
named "Concrete, 8 in" "8 in" "$OUTSIDE"; named "Garage floor, 6 1/2 in concrete" "6 1/2 in" "$OUTSIDE"; named "Mat foundation, 12 in" "12 in" "$OUTSIDE"
named "Garage floor, 4 in" "4 in" "$OUTSIDE" yes; named "Concrete, 4 in" "4 in" "$OUTSIDE" yes
named "Slab, no framing" "8 in" "$OUTSIDE"; named "Slab with truss-pattern mesh" "4 in" "$OUTSIDE"
# Framed floors go to the same line since call 488's ruling 1; the center lines are what a person sets.
named "Subfloor, 3/4 in T&G" "3/4 in" "$OUTSIDE"; named "Hardwood over crawlspace" "3/4 in" "$OUTSIDE"; named "Floor, 2x6 at 16 in" "5 1/2 in" "$OUTSIDE"; named "Wood floor" "6 in" "$OUTSIDE"
J="$T/g.json"; house "$J"; lay "$J" --walls --edge center
is "laid to the center lines, as said" "$(fig "$J" "$F")" "768.0 SF 112.0 LF Known"
says "the reply says the line" "$OUT" "768 SF, 112 LF, to the center lines of the walls"
says "show says it, Known" "$("$P" show "$J" "$F")" "        edge             center lines"
OUT="$("$P" set "$J" "$F" edge outside "${K[@]}")"
is "set to the outside after" "$(fig "$J" "$F")" "796.25 SF 114.0 LF Known"
says "the reply says both" "$OUT" "768 SF" "796.25 SF"
J="$T/h.json"; house "$J"; "$P" import assemblies "$J" starter >/dev/null
FT="$("$P" type "$J" floor "Floor, 8 in" --thickness "8 in" "${K[@]}" | made)"; lay "$J" --walls
is "a plain floor" "$(fig "$J" "$F")" "$OUTSIDE Assumed"; cp "$J" "$T/h2.json"
OUT="$("$P" set "$J" "$FT" priced_as "Slab on grade, 4 in")"
is "its type priced as a slab: no guess now" "$(fig "$J" "$F")" "$OUTSIDE Known"
says "the reply says it" "$OUT" "796.25 SF" "outside face" "now Known"
"$P" set "$T/h2.json" "$F" edge center "${K[@]}" >/dev/null; "$P" set "$T/h2.json" "$FT" priced_as "Slab on grade, 4 in" >/dev/null
is "one a person said stays" "$(fig "$T/h2.json" "$F" | cut -d' ' -f1-4)" "$CENTER"
J="$T/priced.json"; F="$(python3 -I -c 'import json,sys;print(next(x["path"] for x in json.load(open(sys.argv[1]))["data"] if "pl::floor" in x["attributes"]))' "$J")"
says "show says the line: a slab by its name, no guess" "$("$P" show "$J" "$F")" "        edge             outside face"
says "the takeoff says it" "$("$P" takeoff "$J")" "796.25 SF, 114 LF, to the outside face of the walls"
is "each of the slab's lines says it in the estimate" "$("$P" estimate "$J" | grep -c 'its quantity: to the outside face of the walls')" 7
"$P" export estimate "$J" "$T/e.csv" >/dev/null; is "and in the file of it" "$(grep -c 'to the outside face of the walls' "$T/e.csv")" 7

echo "== 3. A closed space with no room in it =="
J="$T/i.json"; start "$J"; wall "$J" "0,0 40,0 40,40 0,40" --closed >/dev/null; COURT="$(wall "$J" "15,15 25,15 25,25 15,25" --closed)"; cp "$J" "$T/free.json"; wall "$J" "0,20 15,20" >/dev/null; cp "$J" "$T/i2.json"
lay "$J" --walls
is "laid over" "$(fig "$J" "$F")" "1640.25 SF 162.0 LF Known"
says "the space is said" "$OUT" "90.25 SF inside wall 5, wall 6, wall 7 and wall 8 has no room: it is in the floor"
lay "$T/i2.json" --walls --open "20,20"
is "left open" "$(fig "$T/i2.json" "$F")" "1550.0 SF 200.0 LF Known"
"$P" export ifc "$T/i2.json" "$T/i.ifc" >/dev/null
is "the BIM file's outline less its opening" "$(python3 -I - "$T/i.ifc" <<'PY'
import re, sys
e = dict(re.findall(r"^#(\d+)=(.*);$", open(sys.argv[1]).read(), re.M))
p = next(v for v in e.values() if v.startswith("IFCARBITRARYPROFILEDEFWITHVOIDS")) if any(v.startswith("IFCARBITRARYPROFILEDEFWITHVOIDS") for v in e.values()) else None
def area(i):
    pts = [tuple(float(x) for x in re.search(r"\(\((.*?)\)\)", e[j]).group(1).split(",")) for j in re.findall(r"#(\d+)", e[i])]
    return abs(sum(a[0]*b[1]-b[0]*a[1] for a, b in zip(pts, pts[1:]+pts[:1])))/2
ids = re.findall(r"#(\d+)", p) if p else []
print(round(area(ids[0]) - sum(area(i) for i in ids[1:]), 4) if p else "no opening in it", "SF" if p else "")
PY
)" "1550.0 SF"
for w in $(grep -oE 'wall-[0-9]+' <<<"$COURT"); do :; done; WESTC="$(grep -oE 'wall-[0-9]+' <<<"$COURT" | sed -n 4p)"; EASTC="$(grep -oE 'wall-[0-9]+' <<<"$COURT" | sed -n 2p)"
"$P" move "$T/i2.json" "$EASTC" --by "2,0" "${K[@]}" >/dev/null; is "its east wall 2 ft out: 11.5 x 9.5 open" "$(fig "$T/i2.json" "$F")" "1531.0 SF 204.0 LF Known"
"$P" move "$T/i2.json" "$WESTC" --by "2,0" "${K[@]}" >/dev/null; is "and its west wall: the space moved whole" "$(fig "$T/i2.json" "$F")" "1550.0 SF 200.0 LF Known"
says "it reads and saves back the same" "$("$P" check "$T/i2.json")" "job checks out"
lay "$T/free.json" --walls; says "standing free it is not laid over: how big, and what to do" "$([ $RC != 0 ] && echo "$OUT")" "90.25 SF" "--open"
lay "$T/free.json" --walls --open "20,20"; is "standing free, left open" "$(fig "$T/free.json" "$F")" "1550.0 SF 200.0 LF Known"

echo "== 4. The outline round a point =="
J="$T/k.json"; house "$J"; wall "$J" "50,0 70,0 70,20 50,20" --closed >/dev/null; lay "$J" --walls; A="$F"
is "the house" "$(fig "$J" "$A")" "796.25 SF 114.0 LF Known"; says "the other is said, and how to lay it" "$OUT" "another outline" "--walls --at"
lay "$J" --walls --at "60,10"; is "the second building" "$(fig "$J" "$F")" "420.25 SF 82.0 LF Known"
lay "$J" --walls --at "6,10"; says "the house again is refused" "$([ $RC != 0 ] && echo "$OUT")" "counted twice"
lay "$J" --walls --at "45,10"; says "a point in no outline is refused" "$([ $RC != 0 ] && echo "$OUT")" "no walls enclose 45,10"
J="$T/l.json"; house "$J"; wall "$J" "32,0 44,0 44,24 32,24" >/dev/null; lay "$J" --walls --at "38,12"; is "a house with its addition" "$(fig "$J" "$F")" "1090.25 SF 138.0 LF Known"

echo "== 5. Three messages =="
J="$T/m.json"; start "$J"; wall "$J" "0,0 32,0 32,24 0,24" >/dev/null; wall "$J" "12,0 12,24" >/dev/null; lay "$J" --walls
is "the west wall forgotten" "$(fig "$J" "$F")" "502.25 SF 90.0 LF Known"; says "the walls that run on" "$OUT" "wall 1 and wall 3 run on 12 ft past the floor"
J="$T/o.json"; start "$J"; wall "$J" "0,0 32,0 32,24 0,24" >/dev/null; wall "$J" "0,24 0,0.5" >/dev/null; lay "$J" --walls
says "the gap" "$OUT" "no walls enclose an area on ground" "wall 1" "wall 4" "6 in apart"
J="$T/p.json"; house "$J"; lay "$J" --points "0,-4 16,-4 16,0 32,0 32,24 0,24"; OUT="$("$P" check "$J")"
says "a floor 4 ft out on the south" "$OUT" "floor 1 reaches 3 ft 9 in past its walls from 0,-4 to 16,-4"
silent "the back wall is not named" "$OUT" "wall 3"

echo "== 6. The BIM file =="
sort_of() { "$P" export ifc "$1" "$T/s.ifc" >/dev/null; grep -oE '=IFCSLAB.*' "$T/s.ifc" | grep -oE '\.[A-Z]+\.\)' | tr -d '.)' | tr '\n' ' ' | sed 's/ $//'; }
is "a slab on grade" "$(sort_of "$T/k.json")" "BASESLAB BASESLAB"
J="$T/q.json"; house "$J"; FT="$("$P" type "$J" floor "Floor, 12 in" --thickness "12 in" "${K[@]}" | made)"; lay "$J" --walls; is "a framed floor" "$(sort_of "$J")" "FLOOR"

echo
if [ "$FAILED" = 0 ]; then echo "PASS: a floor by its walls stays by its walls, and says which line of them it goes to"; else echo "FAIL: see above"; exit 1; fi
