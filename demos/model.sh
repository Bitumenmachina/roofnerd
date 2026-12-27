#!/usr/bin/env bash
# Another trade's or a designer's model brought in, at the command line: a made-up IFC4
# model of a small house (demos/ifc/made-up-house.ifc; tools/made-up-ifc.py writes it, in
# meters) into an empty job. What comes in is measured and checked for clashes like
# anything drawn here; what does not is listed.
# Run from the repository root:  demos/model.sh
# The model is made up. Every step fails the script if the program does not do what it says.
set -euo pipefail
cd "$(dirname "$0")/.."
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
says() { grep -qF -- "$2" <<<"$3" || { echo "FAIL: $1: not said: $2"; echo "$3"; exit 1; }; printf '    %s\n' "$2"; }
refused() { local want="$1"; shift; local out
  if out="$("$@" 2>&1)"; then echo "FAIL: accepted: $*"; exit 1; fi
  echo "    refused: ${out%%$'\n'*}" | cut -c1-200
  grep -qF -- "$want" <<<"$out" || { echo "FAIL: the refusal does not say \"$want\""; exit 1; }
}

echo "== An empty job, and the model brought into it =="
"$P" new "$J" "Brought in from a model (not a real job)" >/dev/null
cp "$J" "$T/before.json"
refused "say how sure the model is and where it came from" "$P" import ifc "$J" demos/ifc/made-up-house.ifc
cmp -s "$J" "$T/before.json" || { echo "FAIL: a refused model changed the job"; exit 1; }
OUT="$("$P" import ifc "$J" demos/ifc/made-up-house.ifc --status Assumed --source "the designer's model (made up)")"
echo "$OUT" | sed 's/^/    /'
# The model holds two levels, four walls, a door, a window, a slab, a space, a duct, a
# pipe, and a beam, a stair and a chair. The chair is set down as a furnishing (call 197, point 1); the beam, a straight box 0.1 m by 0.3 m and
# 9.144 m long, level, comes in as a beam (call 204, point 5): 30 ft, 3.937 in by 11.811 in.
for made in "2 levels" "4 walls" "1 door" "1 window" "1 floor" "1 room" "1 duct" "1 pipe" "1 furnishing" "1 beam"; do says "brought in" "$made" "$OUT"; done
says "what was not" "not brought in: 1 thing" "$OUT"
for left in "1 stair: nothing here to bring it in as"; do says "listed" "$left" "$OUT"; done
says "its unit" "the model is in meters: every length was turned into feet" "$OUT"
"$P" check "$J"

echo
echo "== What it measures to =="
OUT="$("$P" takeoff "$J" | tr -s ' ')"
echo "$OUT" | sed 's/^/    /' | sed -n 1,24p
# In meters the house is 9.144 by 6.096, its walls 2.4384 tall: 30 ft by 20 ft by 8 ft.
#   walls 30 by 20 on their center lines, at the outside face (call 505) 2 x (30.5 + 20.5) = 102 LF; gross 102 x 8 = 816 SF;
#   less a 3 x 7 door and a 4 x 3 window, 816 - 21 - 12 = 783 SF. The slab 30 x 20 = 600 SF. The room inside 6 in walls
#   on their center lines, 29.5 x 19.5 = 575.25 SF. The duct 6.096 m = 20 LF; the pipe
#   3.048 m = 10 LF. Every one Assumed: the model was brought in as that.
says "walls" "~ walls 4 102.00 LF" "$OUT"
says "gross" "~ wall face, gross 816.00 SF" "$OUT"
says "net" "~ wall face, net 783.00 SF" "$OUT"
says "floor" "~ floors 1 600.00 SF" "$OUT"
says "room" "~ rooms 1 575.25 SF" "$OUT"
says "duct" "~ Duct 6\" round 1 piece 20.00 LF" "$OUT"
says "pipe" "~ Pipe 1\" round 1 piece 10.00 LF" "$OUT"

echo
echo "== What the model hid: its duct and its pipe are in the same space =="
OUT="$("$P" clashes "$J")"
echo "$OUT" | sed 's/^/    /' | sed -n 1,4p
# Both 2.1336 m, 7 ft, up; they cross at (10, 10) ft. A 6 in duct and a 1 in pipe on one
# center height: 3 in + 1/2 in. A question for the field: the model is Assumed.
# Call 204, point 5: the ridge beam is in the job now (it was left out), and the duct, 6 in round and 7 ft up along y = 10 ft, lies in it: the beam's
# bottom is 2.15 m = 7.0538 ft up and the duct's top 7.25 ft, so 7.25 - 7.0538 = 0.1962 ft = 2.35 in, at the duct's middle (15, 10, 7.15): a second question.
says "the clashes" "Hard clashes: 2 (2 to verify)" "$OUT"
says "by how much, and where" "overlap 3 1/2 in, at (10, 10, 7)" "$OUT"
says "the beam and the duct" "Supply duct [duct-0019] and Ridge beam [beam-0023]: overlap 2 3/8 in, at (15, 10, 7.1519)" "$OUT"

echo
echo "== What is refused, and leaves the job as it was =="
cp "$J" "$T/before.json"
echo "not a model" > "$T/notes.ifc"
refused "it is not an IFC file this can read" "$P" import ifc "$J" "$T/notes.ifc" --status Assumed --source "x"
refused "does not take --add" "$P" import ifc "$J" demos/ifc/made-up-house.ifc --add --status Assumed --source "x"
cmp -s "$J" "$T/before.json" || { echo "FAIL: a refused model changed the job"; exit 1; }
echo "    the job is byte for byte what it was before the refusals"

echo
echo "PASS: a model in meters was brought into an empty job as levels, walls, a door, a window, a floor, a room, a duct, a pipe and a beam, measured to the figures worked by hand, with what was not brought in listed and the clash it hid found"
