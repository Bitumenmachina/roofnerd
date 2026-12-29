#!/usr/bin/env bash
# A model brought in whole (call 197, points 1 to 7; contract 197I). At the command line, from an empty job: the made-up whole
# house (`buildos sixteen`) is written out as an IFC4 model and brought into an empty job; the second job is set beside the first.
# What a first job has and a second must have: the fixtures and pieces of equipment, set down where they stood; the fittings, on
# their runs; the four strip footings; the roof (a hip, and a gable made on two edges); the names (a door, a window, a system); what
# is left out says what follows; the two small words. The model passes IfcOpenShell (an outside checker, never linked).
# Run from the repository root:  demos/ifc-whole.sh
# The job and every figure are made up (no real job data) and live in a temporary folder. Every step fails the script if the program
# does not say what the step expects. The figures are worked in STATUS.md ("a model brought in whole: a demonstration") and by hand
# in the comments here. NOT BUILT, held for a ruling (said by this script, not asserted): 41 written fittings come
# in as 39 where a branch is drawn inside its main (as the first job's was until contract 488F2: two refused by the change that puts a fitting where runs meet; since call 204 the two with no size are written and come back
# with their size Unknown), three of them as tees where the file says bend.
# What is connected (call 200, contract 200P): each connection of a thing and each end of a run is written as a connection point
# (IFC's IfcDistributionPort, nested by IfcRelNests), each two the model holds as joined tied (IfcRelConnectsPorts); the reader
# joins what the file's ties say and nothing else, so the second job's open ends by system are the first job's: supply air 4,
# cold water 1, sanitary 1, vent 1, power 1, the others none (takeoff's count: the first job's own).
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source "made-up tracing")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
lacks() { if grep -qF -- "$2" "$1"; then echo "FAIL: it says what it should not: $2"; cat "$1"; exit 1; fi; printf '    (not said: %s)\n' "$2"; }
# A takeoff as words and figures only: no flags, one space between.
plain() { sed 's/^ *[~?] */  /; s/^ *//; s/  */ /g' "$1"; }

echo "== The first job: the made-up whole house, written out as a model, brought into an empty job =="
"$P" sixteen "$T/first.json" >/dev/null
"$P" export ifc "$T/first.json" "$T/first.ifc" > "$T/export.txt"
says "$T/export.txt" "22 fixtures"
says "$T/export.txt" "41 fittings"
says "$T/export.txt" "332 connections"
says "$T/export.txt" "147 joints"
lacks "$T/export.txt" "hot to the kitchen sink, piece"
"$P" new "$T/second.json" "Second (not a real job)" >/dev/null
"$P" import ifc "$T/second.json" "$T/first.ifc" --status Known --source "made-up model" > "$T/in.txt"
# 1. By the first job's own figures: 22 fixtures and 5 pieces of equipment, each where it stood.
echo "-- Point 1: fixtures and equipment come in --"
says "$T/in.txt" "22 fixtures"
says "$T/in.txt" "5 pieces of equipment"
# 2. Fittings: 41 in the first job, 41 written (call 204 point 6: the 2 with no size are written with their place and no body), 41 brought in
#    (39 before contract 488F2, and still where a branch lies in its main: two refused where a third end meets), the 2 with no size among them, each with its size Unknown.
echo "-- Point 2: fittings come in on their runs (41 of 41; HELD for a ruling: 39 where two are refused, a third end meeting) --"
says "$T/in.txt" "41 fittings"
# Until contract 488F2 the house drew its hot branch inside the hot main, and 39 came in; that house, and its two refusals:
python3 -I demos/branch-back.py "$T/first.json" "$T/back.json"; "$P" export ifc "$T/back.json" "$T/back.ifc" >/dev/null
"$P" new "$T/second-back.json" "Second, the branch back (not a real job)" >/dev/null
"$P" import ifc "$T/second-back.json" "$T/back.ifc" --status Known --source "made-up model" > "$T/in-back.txt"
says "$T/in-back.txt" "39 fittings"
says "$T/in-back.txt" "1 pipe fitting: pipe-"
says "$T/in-back.txt" "leave (16.3, 22.7) the same way, one over the other"
# 46 connections of the 22 fixtures and 5 pieces of equipment (the first job's own), each tied to the end of a run that stands at it.
says "$T/in.txt" "46 connections on fixtures and equipment were brought in from the file's connection points, each Assumed; 46 were tied to the end of a run and are joined to it, and no other end was joined for being near"
# Where the file calls a fitting a bend and the runs that meet there make a tee: the place and both words (three of them).
[ "$(grep -c "the file calls it a bend, the runs there make a tee, and it is brought in as a tee" "$T/in.txt")" = 3 ] || { echo "FAIL: three fittings are not named as tees where the file says bend"; cat "$T/in.txt"; exit 1; }
says "$T/in.txt" "the fitting at (19, 17, 8.4) is not what the file calls it"
says "$T/in.txt" "the fitting at (21.2, 27, 0.9) is not what the file calls it"
says "$T/in.txt" "the fitting at (16.3, 26.5, 6) is not what the file calls it"
# The three hot-water runs with no size are in the file and come back, their size Unknown and counted.
says "$T/in.txt" "63 pipes"
says "$T/in.txt" "3 runs have no size: each is drawn as a line alone and comes in with its size Unknown"
# 3. Four strip footings, 136 LF (the four outside walls' 136 LF), 136 x 2 ft x 1 ft / 27 = 10.07 CY of concrete.
echo "-- Point 3: footings --"
says "$T/in.txt" "4 footings"
"$P" takeoff "$T/first.json" > "$T/first.takeoff"
"$P" takeoff "$T/second.json" > "$T/second.takeoff"
plain "$T/second.takeoff" > "$T/s.txt"
plain "$T/first.takeoff" > "$T/f.txt"
says "$T/s.txt" "footings 4 136.00 LF"
says "$T/s.txt" "footing concrete 10.07 CY"
# 4. The roof: four planes, 1,408.72 SF (14.09 SQ); eaves 144 LF; 4 hips 90 LF; 1 ridge 12 LF; the eaves of the trim, 42, 30, 42, 30 LF at 0.75 ft.
echo "-- Point 4: the roof --"
says "$T/in.txt" "1 roof"
says "$T/in.txt" "4 roof planes"
says "$T/s.txt" "roof planes 4 1,408.72 SF, 14.09 SQ"
says "$T/s.txt" "predominant pitch 6:12"
says "$T/s.txt" "eave 4 144.00 LF"
says "$T/s.txt" "hip 4 90.00 LF"
says "$T/s.txt" "ridge 1 12.00 LF"
"$P" trim "$T/second.json" > "$T/trim.txt"
for L in 42 30; do grep -qE "eave [1-4] \[eave-[0-9]+\]: ~$L LF, ~9 in overhang" "$T/trim.txt" || { echo "FAIL: the trim does not give an eave of $L LF at 0.75 ft"; cat "$T/trim.txt"; exit 1; }; done
printf '    eaves of 42 and 30 LF at 0.75 ft, as the first job gives\n'
# 5. Names kept: the front door; the nine windows of the upper level; "Supply air" with its capitals.
echo "-- Point 5: names --"
"$P" show "$T/second.json" > "$T/show.txt"
says "$T/show.txt" "front door"
says "$T/show.txt" "west window"
says "$T/show.txt" "Supply air"
lacks "$T/show.txt" "Supply Air  ["
lacks "$T/show.txt" "door 1"
# 6. The takeoff of the two jobs differs in no figure (the flags differ: everything brought in is Assumed; and the fittings,
#    the hot water's 3 pieces of no size which are not in a model, and the two Tees are the differences said above).
echo "-- Point 6: the two takeoffs, set side by side --"
for line in "walls 8 212.00 LF" "wall face, gross 2,046.00 SF" "wall face, net 1,813.11 SF" "floors 1 1,154.25 SF" "rooms 5 1,057.96 SF (the floor inside the walls)" "doors 5, windows 8" "doors 4, windows 9" "walls 4 138.67 LF"; do
    # The second job's doors and windows are Assumed, and their counts say so (call 542).
    second="$line"; case "$line" in doors*) second="$(sed -E 's/ ([0-9])/ ~\1/g' <<<"$line")";; esac
    grep -qF -- "$line" "$T/f.txt" && grep -qF -- "$second" "$T/s.txt" || { echo "FAIL: a figure differs: $line"; diff "$T/f.txt" "$T/s.txt" | head -20; exit 1; }
    printf '    both say: %s\n' "$line"
done
# (The three hot-water runs with no size are in both now: call 200.)
grep -E "^(Duct|Pipe|Cable|Conduit) " "$T/f.txt" | sort > "$T/f.runs"
grep -E "^(Duct|Pipe|Cable|Conduit) " "$T/s.txt" | sort > "$T/s.runs"
grep -E "^(Fixture|Equipment) " "$T/f.txt" | sort > "$T/f.things"
grep -E "^(Fixture|Equipment) " "$T/s.txt" | sort > "$T/s.things"
cmp -s "$T/f.runs" "$T/s.runs" || { echo "FAIL: the runs' figures differ"; diff "$T/f.runs" "$T/s.runs"; exit 1; }
cmp -s "$T/f.things" "$T/s.things" || { echo "FAIL: the fixtures and equipment differ"; diff "$T/f.things" "$T/s.things"; exit 1; }
printf '    every run and every fixture and piece of equipment: the same lines in both\n'
"$P" check "$T/second.json" > "$T/check.txt" 2>&1 || { echo "FAIL: the second job does not check"; cat "$T/check.txt"; exit 1; }
printf '    the second job checks\n'
# The open ends, by system, are the first job's: the order of the takeoff is supply air, return air, refrigerant, cold water, hot
# water, sanitary, vent, power, lighting.
echo "-- What is connected: the open ends by system, the first job's and the second's --"
for j in first second; do grep -oE "[0-9]+ open ends?" "$T/$j.takeoff" | tr '\n' ',' > "$T/$j.open"; done
cmp -s "$T/first.open" "$T/second.open" || { echo "FAIL: the open ends differ"; cat "$T/first.open" "$T/second.open"; exit 1; }
[ "$(cat "$T/second.open")" = "4 open ends,0 open ends,0 open ends,1 open end,0 open ends,1 open end,1 open end,1 open end,0 open ends," ] || { echo "FAIL: the open ends are not supply air 4, cold water 1, sanitary 1, vent 1, power 1"; cat "$T/second.open"; exit 1; }
printf '    open ends by system, both jobs: supply air 4, return air 0, refrigerant 0, cold water 1, hot water 0, sanitary 1, vent 1, power 1, lighting 0\n'
grep -qF "Hot water  (Domestic Hot Water; 17 straight pieces" "$T/f.txt" || grep -qF "Hot water (Domestic Hot Water; 17 straight pieces" "$T/f.txt" || { echo "FAIL: the first job's hot water is not 17 pieces"; exit 1; }
grep -qF "Hot water (Domestic Hot Water; 17 straight pieces" "$T/s.txt" || { echo "FAIL: the second job's hot water does not have the runs it had"; grep -n "Hot water" "$T/s.txt"; exit 1; }
printf '    hot water: 17 straight pieces in both jobs (the three with no size among them)\n'
echo "-- Nothing is joined because it is near --"
N="$T/near.json"
"$P" new "$N" "Near (not a real job)" >/dev/null
NS="$(grep -oE 'level-[0-9]+' <("$P" level "$N" ground --elevation "0 ft" --height "9 ft" "${A[@]}") | head -1)"
NY="$(grep -oE 'system-[0-9]+' <("$P" system "$N" "Cold water" "Domestic Cold Water") | head -1)"
NT="$(grep -oE 'type-[0-9]+' <("$P" type "$N" pipe "3/4 in" --round "3/4 in" "${A[@]}") | head -1)"
"$P" place "$N" "$NS" fixture "Water closet" --at "10,10" --offset "0 ft" --size "1.5,2,2" --system "$NY" "${A[@]}" >/dev/null
"$P" run "$N" "$NS" pipe "$NT" --points "11.25,10 11.25,4" --height "1 ft" --system "$NY" "${A[@]}" >/dev/null
"$P" export ifc "$N" "$T/near.ifc" >/dev/null
"$P" new "$T/near2.json" "Near, brought in (not a real job)" >/dev/null
"$P" import ifc "$T/near2.json" "$T/near.ifc" --status Assumed --source "made-up model" > "$T/near-in.txt"
grep -qE "note: 1 run end stands within a foot of a fixture or a piece of equipment that the file gives no connection there, and reads open: pipe [0-9]* 0\.50 ft from Water closet" "$T/near-in.txt" || { echo "FAIL: an end 0.5 ft off a fixture is not said to read open"; cat "$T/near-in.txt"; exit 1; }
printf '    a run ending 0.5 ft from a fixture, nothing tied: reads open, and says so\n'
# What is still not brought in: no fixture, footing or roof in the list; and every value is Assumed, none Known on the file's say-so.
grep -E "^  not brought in" "$T/in.txt" | head -1 | grep -qF ": 0 things" || { echo "FAIL: something of the house is not brought in"; cat "$T/in.txt"; exit 1; }
grep -E "^  not brought in" "$T/in-back.txt" | head -1 | grep -qF "2 things" || { echo "FAIL: not brought in is not just the two fittings"; cat "$T/in-back.txt"; exit 1; }
lacks "$T/in.txt" "fixture or outlet"
lacks "$T/in.txt" "footings:"
lacks "$T/in.txt" "roof slabs"
"$P" show "$T/second.json" > "$T/second.show"
lacks "$T/second.show" "front door [Known"

echo
echo "== A gable made on two edges comes back a gable =="
G="$T/gable.json"
"$P" new "$G" "Gable (not a real job)" >/dev/null
S="$(grep -oE 'level-[0-9]+' <("$P" level "$G" ground --elevation "0 ft" --height "9 ft" "${A[@]}") | head -1)"
WT="$(grep -oE 'type-[0-9]+' <("$P" type "$G" wall "wall 6 in" --thickness "6 in" "${A[@]}") | head -1)"
"$P" wall "$G" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${A[@]}" >/dev/null
R="$(grep -oE 'roof-[0-9]+' <("$P" roof "$G" "Main roof" --points "-1,-1 25,-1 25,17 -1,17" --pitch 6:12 --eave-height "9 ft" "${A[@]}") | head -1)"
"$P" set "$G" "$R" "edge:2" gable "${A[@]}" >/dev/null
"$P" set "$G" "$R" "edge:4" gable "${A[@]}" >/dev/null
"$P" export ifc "$G" "$T/gable.ifc" > "$T/gable-export.txt"
grep -qF "'BuildOS_Roof'" "$T/gable.ifc" || { echo "FAIL: the roof carries no list of what makes it again"; exit 1; }
for property in "'Outline'" "'EdgeRise'" "'EaveHeight'" "'Basis'" "IFCLABEL('gable')" "IFCLABEL('6:12')"; do
    grep -qF -- "$property" "$T/gable.ifc" || { echo "FAIL: the roof's list lacks $property"; exit 1; }
done
printf '    the roof carries BuildOS_Roof: Outline, EdgeRise (6:12, gable, 6:12, gable), EaveHeight, Basis\n'
"$P" new "$T/gable2.json" "Second gable (not a real job)" >/dev/null
"$P" import ifc "$T/gable2.json" "$T/gable.ifc" --status Assumed --source "made-up model" > "$T/gable-in.txt"
says "$T/gable-in.txt" "1 roof"
says "$T/gable-in.txt" "2 roof planes"
"$P" takeoff "$G" > "$T/g1.takeoff"; "$P" takeoff "$T/gable2.json" > "$T/g2.takeoff"
plain "$T/g1.takeoff" > "$T/g1.txt"; plain "$T/g2.takeoff" > "$T/g2.txt"
# Two planes, each 26 ft long and 9 ft on the plan to the ridge, 9 x sqrt(1.25) = 10.062 ft up the slope: 2 x 26 x 10.062 = 523.24 SF; eaves 2 x 26 = 52 LF; rakes 2 x 10.062 x 2.
for line in "roof planes 2 523.24 SF" "eave 2 52.00 LF"; do
    grep -qF -- "$line" "$T/g1.txt" && grep -qF -- "$line" "$T/g2.txt" || { echo "FAIL: the gable roof differs: $line"; diff "$T/g1.txt" "$T/g2.txt"; exit 1; }
    printf '    both say: %s\n' "$line"
done
"$P" gable "$T/gable2.json" > "$T/gable2.txt"
"$P" gable "$G" > "$T/gable1.txt"
grep -c "gable " "$T/gable1.txt" > "$T/n1"; grep -c "gable " "$T/gable2.txt" > "$T/n2"
cmp -s "$T/n1" "$T/n2" || { echo "FAIL: the gable ends differ"; cat "$T/gable1.txt" "$T/gable2.txt"; exit 1; }
printf '    the same gable ends in both\n'
# A roof slab from a file with no such list is left out and said, as before.
sed "s/'BuildOS_Roof'/'Somebody_Elses'/" "$T/gable.ifc" > "$T/other.ifc"
"$P" new "$T/other.json" "Other (not a real job)" >/dev/null
"$P" import ifc "$T/other.json" "$T/other.ifc" --status Assumed --source "made-up model" > "$T/other-in.txt"
says "$T/other-in.txt" "a roof with no outline of this program's in the file is not brought in"

echo
echo "== What is left out says what follows from it (point 6) =="
sed 's/=IFCSANITARYTERMINAL(/=IFCBUILDINGELEMENTPROXY(/; s/\.TOILETPAN\./.ELEMENT./; s/\.WASHHANDBASIN\./.ELEMENT./; s/\.BATH\./.ELEMENT./' "$T/first.ifc" > "$T/without.ifc"
"$P" new "$T/without.json" "Without (not a real job)" >/dev/null
"$P" import ifc "$T/without.json" "$T/without.ifc" --status Assumed --source "made-up model" > "$T/without.txt"
grep -qE "note: [0-9]+ run ends? read open here: .* stood on .*thing of no stated kind" "$T/without.txt" || { echo "FAIL: it does not say how many runs read open"; cat "$T/without.txt"; exit 1; }
printf '    %s\n' "$(grep -oE 'note: [0-9]+ run ends? read open here[^(]*' "$T/without.txt" | head -1)"

echo
echo "== The two small words (point 7) =="
"$P" gable "$T/second.json" > "$T/gable-said.txt"
says "$T/gable-said.txt" "~ none: an eave is over it"
"$P" import items "$T/second.json" starter >/dev/null
"$P" items "$T/second.json" > "$T/items.txt"
says "$T/items.txt" "drawn as an outdoor unit"
lacks "$T/items.txt" "a outdoor"

echo
echo "== Call 204, point 6: a fitting with no size is written with its place and no body, and comes back with its size Unknown =="
# The two elbows between the kitchen's three hot-water pieces with no size: 41 written (the export said so above), not 39 and two said to
# have no shape; both come back, by the name the file gives them, at their place, and say their size is unknown.
lacks "$T/export.txt" "it has no shape: its size is not known"
for elbow in "hot to the kitchen sink, elbow 1" "hot to the kitchen sink, elbow 2"; do
    path="$(grep -oE "fitting-[0-9]+  $elbow  \[fitting\]" "$T/second.show" | grep -oE 'fitting-[0-9]+' | head -1)"
    [ -n "$path" ] || { echo "FAIL: the second job has no fitting called \"$elbow\""; exit 1; }
    "$P" show "$T/second.json" "$path" > "$T/elbow.txt"
    grep -qE "^ +\? size +unknown" "$T/elbow.txt" || { echo "FAIL: $elbow does not say its size is unknown"; cat "$T/elbow.txt"; exit 1; }
    printf '    %s [%s]: back, its size unknown\n' "$elbow" "$path"
done
grep -c "IFCPIPEFITTING" "$T/first.ifc" | { read -r n; [ "$n" -ge 2 ] || { echo "FAIL: no pipe fittings in the file"; exit 1; }; }
grep -E "=IFCPIPEFITTING\(.*'hot to the kitchen sink, elbow [12]'.*,\\$,\\$,\.BEND\.\)" "$T/first.ifc" | wc -l | { read -r n; [ "$n" = 2 ] || { echo "FAIL: the two elbows are not written with no body ($n)"; exit 1; }; }
printf '    in the file: two pipe fittings (.BEND.) with a place and no body ($ for the shape)\n'

echo
echo "== Call 204, point 5: a beam and a column come in as a beam and a post =="
# A made-up file with a beam 12 ft long, 3 1/2 in by 9 1/4 in, its top 8 ft up, and a post 8 ft high, 3 1/2 in square.
F="$T/framing.json"
"$P" new "$F" "Framing (not a real job)" >/dev/null
FL="$(grep -oE 'level-[0-9]+' <("$P" level "$F" ground --elevation "0 ft" --height "9 ft" "${A[@]}") | head -1)"
BT="$(grep -oE 'type-[0-9]+' <("$P" type "$F" beam "beam 3 1/2 by 9 1/4" --width "3 1/2 in" --depth "9 1/4 in" "${A[@]}") | head -1)"
PT="$(grep -oE 'type-[0-9]+' <("$P" type "$F" post "post 3 1/2 square" --width "3 1/2 in" --depth "3 1/2 in" "${A[@]}") | head -1)"
"$P" beam "$F" "$FL" "$BT" --points "2,3 14,3" --top "8 ft" "${A[@]}" >/dev/null
"$P" post "$F" "$FL" "$PT" --at "5,7" --height "8 ft" "${A[@]}" >/dev/null
"$P" export ifc "$F" "$T/framing.ifc" > "$T/framing-export.txt"
says "$T/framing-export.txt" "1 beam, 1 level, 1 post"
"$P" new "$T/framing2.json" "Second framing (not a real job)" >/dev/null
"$P" import ifc "$T/framing2.json" "$T/framing.ifc" --status Known --source "made-up model" > "$T/framing-in.txt"
says "$T/framing-in.txt" "1 beam"
says "$T/framing-in.txt" "1 post"
says "$T/framing-in.txt" "not brought in: 0 things"
"$P" structure "$T/framing2.json" > "$T/framing-structure.txt"
says "$T/framing-structure.txt" "12 LF, top 8 ft above the floor"
says "$T/framing-structure.txt" "size 3 1/2 in × 9 1/4 in (Assumed: made-up model: framing.ifc"
says "$T/framing-structure.txt" "8 LF tall, its base on the floor"
says "$T/framing-structure.txt" "size 3 1/2 in × 3 1/2 in (Assumed: made-up model: framing.ifc"
printf '    the beam: 12 LF, 3 1/2 in by 9 1/4 in, its top 8 ft up; the post: 8 ft tall, 3 1/2 in square; every size Assumed, sourced to the file (said Known: not taken as Known)\n'
# The same file again counts neither twice: refused, and says why.
if "$P" import ifc "$T/framing2.json" "$T/framing.ifc" --status Known --source "made-up model" > "$T/framing-again.txt" 2>&1; then echo "FAIL: the same beam and post came in twice"; cat "$T/framing-again.txt"; exit 1; fi
says "$T/framing-again.txt" "this model is already in the job: nothing was brought in. 2 of its 2 things are in the job already, in the same place, so a second would be counted twice (1 beam, 1 post)"
# A beam that slopes is left out, and says why.
"$P" new "$T/slope.json" "Slope (not a real job)" >/dev/null
SL="$(grep -oE 'level-[0-9]+' <("$P" level "$T/slope.json" ground --elevation "0 ft" --height "9 ft" "${A[@]}") | head -1)"
ST="$(grep -oE 'type-[0-9]+' <("$P" type "$T/slope.json" beam "pole 8 in" --round "8 in" "${A[@]}") | head -1)"
"$P" beam "$T/slope.json" "$SL" "$ST" --points "0,0 10,0" --top "8 ft" "${A[@]}" >/dev/null
"$P" export ifc "$T/slope.json" "$T/round.ifc" >/dev/null
"$P" new "$T/round.json" "Round (not a real job)" >/dev/null
if "$P" import ifc "$T/round.json" "$T/round.ifc" --status Assumed --source "made-up model" > "$T/round-in.txt" 2>&1; then echo "FAIL: a round beam came in as a rectangle"; cat "$T/round-in.txt"; exit 1; fi
says "$T/round-in.txt" "1 beam (its section is round, not a rectangle: only a rectangular section is read)"

echo
echo "== The model passes IfcOpenShell (an outside checker, never linked) =="
if python3 -c "import ifcopenshell" 2>/dev/null; then
    python3 tools/ifc-check.py "$T/first.ifc" > "$T/checked.txt" || { echo "FAIL: IfcOpenShell finds a fault in the house"; cat "$T/checked.txt"; exit 1; }
    python3 tools/ifc-check.py "$T/gable.ifc" > "$T/checked-gable.txt" || { echo "FAIL: IfcOpenShell finds a fault in the gable roof"; cat "$T/checked-gable.txt"; exit 1; }
    python3 tools/ifc-check.py "$T/framing.ifc" > "$T/checked-framing.txt" || { echo "FAIL: IfcOpenShell finds a fault in the beam and the post"; cat "$T/checked-framing.txt"; exit 1; }
    # And the ties, by an outside check of its own: the two ports of each IfcRelConnectsPorts are at one place in space.
    python3 - "$T/first.ifc" <<'PY' || { echo "FAIL: a tie joins two points that are not at one place"; exit 1; }
import sys, ifcopenshell, ifcopenshell.util.placement as pl
m = ifcopenshell.open(sys.argv[1])
ties = m.by_type("IfcRelConnectsPorts")
bad = 0
for t in ties:
    a = pl.get_local_placement(t.RelatingPort.ObjectPlacement)[:3, 3]
    b = pl.get_local_placement(t.RelatedPort.ObjectPlacement)[:3, 3]
    if max(abs(a - b)) > 0.011:
        bad += 1
print(f"    {len(ties)} ties, {len(m.by_type('IfcDistributionPort'))} ports: each tie's two ports at one place" if not bad else f"    {bad} ties join two ports that are apart")
sys.exit(1 if bad else 0)
PY
    sed 's/^/    /' "$T/checked.txt" | head -2
    sed 's/^/    /' "$T/checked-gable.txt" | head -1
else
    echo "demos/ifc-whole.sh needs IfcOpenShell to validate the model (python3 -c 'import ifcopenshell' fails; set PYTHONPATH to where it is)"; exit 2
fi
echo
echo "ifc-whole: all of it holds (points 1 to 7 of call 197, and what is connected: call 200 points 1 to 3)."
