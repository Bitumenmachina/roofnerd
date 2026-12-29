#!/usr/bin/env bash
# `check` says what stands wrong (contract 543K, call 543). The figures are worked by hand in demos/checksays.md.
# Run from the repository root:  demos/checksays.sh
# Every job and every price is made up and lives in a temporary folder.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
S=(--status Known --source plan)
FAILED=0
bad() { echo "FAIL $1"; FAILED=1; }
says() { tr -s ' ' < "$2" > "$T/one.txt"; if grep -qF -- "$3" "$T/one.txt"; then printf '    %-4s %s\n' "$1" "$3"; else bad "$1: it does not say: $3"; head -14 "$2" | cut -c1-260 | sed 's/^/      | /'; fi; }
never() { if grep -qF -- "$3" "$2"; then bad "$1: it still says: $3"; fi; }
b() { "$P" "$@" >/dev/null || bad "refused: $*"; }
# A verb that is to be refused, with the job left as it was.
refused() { local id="$1"; shift; cp "$2" "$T/kept.json"; if "$P" "$@" > "$T/out.txt" 2>&1; then bad "$id: taken: $*"; fi; cmp -s "$2" "$T/kept.json" || bad "$id: a refusal changed the job"; }
# `check`'s first line, less the file's name, and how many lines follow it: `checked <id> <job> <first line> <how many>`.
checked() {
  "$P" check "$2" > "$T/check.txt" 2>&1 || bad "$1: check failed"
  local first; first="$(head -1 "$T/check.txt")"; first="${first##*: }"
  if [ "$first" = "$3" ] && [ "$(grep -c '^! ' "$T/check.txt" || true)" = "$4" ]; then printf '    %-4s %s\n' "$1" "$3"; else bad "$1: check begins \"$first\", not \"$3\", or has not $4 under it"; head -14 "$T/check.txt" | cut -c1-260 | sed 's/^/      | /'; fi
}
# The same thing on `check` and on the takeoff.
both() { says "$1" "$T/check.txt" "$3"; "$P" takeoff "$2" > "$T/take.txt"; says "$1" "$T/take.txt" "$3"; }

L="0,0 40,0 40,24 24,24 24,36 0,36"
start() {
  b new "$1" "Two storeys (made up)"; b import assemblies "$1" starter
  b level "$1" "First floor" --elevation "0 ft" --height "9 ft" "${S[@]}"; b level "$1" "Second floor" --elevation "10 ft" --height "8 ft" "${S[@]}"
  b type "$1" wall "Outside 2x6" --thickness "6 in" "${S[@]}"; b type "$1" wall "Partition 2x4" --thickness "4.5 in" "${S[@]}"
  b type "$1" floor "Floor 12" --thickness "12 in" "${S[@]}"; b type "$1" footing "Footing 16" --width "16 in" "${S[@]}"
  b type "$1" door "Entry 3068" --width "3 ft" --height "6 ft 8 in" "${S[@]}"; b type "$1" door "Door 2868" --width "2 ft 8 in" --height "6 ft 8 in" "${S[@]}"
  b type "$1" window "Win 3040" --width "3 ft" --height "4 ft" "${S[@]}"
}
# The framer's judge's house (record/research/judgment-framer-1228d.md), by its script but for the window in the east wall.
walls() {
  b wall "$1" "First floor" "Outside 2x6" --points "$L" --closed --face outside --height "9 ft" "${S[@]}"
  b wall "$1" "Second floor" "Outside 2x6" --points "$L" --closed --face outside --height "8 ft" "${S[@]}"
  local at tall
  for at in "First floor" "Second floor"; do
    tall="9 ft"; [ "$at" = "First floor" ] || tall="8 ft"
    b wall "$1" "$at" "Partition 2x4" --points "20,0.25 20,35.75" --height "$tall" "${S[@]}"
    b wall "$1" "$at" "Partition 2x4" --points "0.25,20 20,20" --height "$tall" "${S[@]}"
    b wall "$1" "$at" "Partition 2x4" --points "20,12 39.75,12" --height "$tall" "${S[@]}"
  done
}
rest() {
  b floor "$1" "First floor" "Floor 12" --walls "${S[@]}"; b floor "$1" "Second floor" "Floor 12" --walls "${S[@]}"
  b door "$1" wall-0123 "Entry 3068" --offset "10 ft" --sill "0 ft" "${S[@]}"
  b door "$1" wall-0135 "Door 2868" --offset "25 ft" --sill "0 ft" "${S[@]}"
  b door "$1" wall-0136 "Door 2868" --offset "10 ft" --sill "0 ft" "${S[@]}"
  b door "$1" wall-0137 "Door 2868" --offset "8 ft" --sill "0 ft" "${S[@]}"
  b window "$1" wall-0123 "Win 3040" --offset "30 ft" --sill "3 ft" "${S[@]}"
  b window "$1" wall-0124 "Win 3040" --offset "$2" --sill "3 ft" "${S[@]}"
  local at
  for at in "wall-0128 10" "wall-0127 12" "wall-0129 30" "wall-0134 10"; do b window "$1" "${at% *}" "Win 3040" --offset "${at#* } ft" --sill "3 ft" "${S[@]}"; done
  for at in "10,8" "10,28" "30,6" "30,18"; do b room "$1" "First floor" "Room $at" --at "$at" "${S[@]}"; b room "$1" "Second floor" "Upper $at" --at "$at" "${S[@]}"; done
  b footing "$1" "First floor" "Footing 16" --points "0.25,0.25 39.75,0.25 39.75,23.75 23.75,23.75 23.75,35.75 0.25,35.75" --closed --depth "12 in" "${S[@]}"
  b roof "$1" "Main roof" --points "$L" --pitch 6:12 --eave-height "18 ft" --overhang "1 ft" "${S[@]}"
  b set "$1" "Outside 2x6" priced_as "Exterior wall, 2x6, lap siding"; b set "$1" "Partition 2x4" priced_as "Interior partition, 2x4"
  b set "$1" "Floor 12" priced_as "Framed floor"; b set "$1" "Entry 3068" priced_as "Entry door"; b set "$1" "Door 2868" priced_as "Interior door"
  b set "$1" "Win 3040" priced_as "Window"; b set "$1" rooms priced_as "Room, hardwood floor"
  b set "$1" roofs priced_as "Asphalt shingle roof, whole roof"; b set "$1" "Footing 16" priced_as "Strip footing, formed, two #4 bars"
}
H="$T/h.json"; J="$T/j.json"; LONG='over 20 ft: ask the yard; longest 36'"'"'-0"'
again() { cp "$H" "$J"; }

echo "== 1. Walls alone, and with rooms: nothing is asked for that is not drawn yet (w1 to w3) =="
start "$H"
cp "$H" "$J"; b wall "$J" "First floor" "Outside 2x6" --points "0,0 40,0 40,24 0,24" --closed --face outside --height "9 ft" "${S[@]}"
checked w1 "$J" "job checks out" 0
"$P" takeoff "$J" > "$T/take.txt"; never w1 "$T/take.txt" "! "
b room "$J" "First floor" "Room" --at "10,8" "${S[@]}"; checked w2 "$J" "job checks out" 0
walls "$H"; checked w3 "$H" "job checks out" 0

echo "== 2. The judge's house: its joists are longer than lumber comes, and nothing else (h1, h2) =="
rest "$H" "5 ft"
checked h1 "$H" "2 things found" 2
says h1 "$T/check.txt" "floor 1, First floor: Floor joists, 2x10 at 16 in $LONG"; says h1 "$T/check.txt" "floor 1, Second floor: Floor joists, 2x10 at 16 in $LONG"
"$P" estimate "$H" > "$T/est.txt"
says h2 "$T/est.txt" "! $LONG"
for name in "wall 1, First floor [wall]" "wall 1, Second floor [wall]" "floor 1, First floor [floor]" "floor 1, Second floor [floor]" "window 1, First floor [window]"; do says h2 "$T/est.txt" "$name"; done
says h2 "$T/est.txt" "door 1 [door]"; if grep -q '^wall 1  \[wall\]' "$T/est.txt"; then bad "h2: a wall 1 without its level"; fi

echo "== 3. What stands wrong, one at a time (s1 to s6) =="
again; b set "$J" roof-0167 eave_height "30 ft" "${S[@]}"; checked s1 "$J" "3 things found" 3; both s1 "$J" "Main roof stands 12 ft 6 in above its walls"
"$P" estimate "$J" > "$T/est.txt" || bad "s1: it does not price"
again; b set "$J" roof-0167 eave_height "19 ft 5 in" "${S[@]}"; "$P" check "$J" > "$T/check.txt"; never s1 "$T/check.txt" "above its walls"
again; b remove "$J" footing-0162; checked s2 "$J" "3 things found" 3; both s2 "$J" "wall 2, First floor, has no footing or slab under it"
again; b remove "$J" floor-0142; "$P" check "$J" > "$T/check.txt"; both s3 "$J" "Second floor has walls and rooms and no floor"; never s3 "$T/check.txt" "First floor has walls and rooms and no floor"
again; b remove "$J" roof-0167; checked s4 "$J" "3 things found" 3; both s4 "$J" "the house has walls and no roof"
again; b measure "$J" wall-0123 height "10 ft" --source tape; checked s5 "$J" "3 things found" 3; both s5 "$J" "wall 1, First floor, stands 1 ft into the floor above"
again; "$P" move "$J" wall-0124 --by "2,0" --alone "${S[@]}" > "$T/out.txt"; "$P" check "$J" > "$T/check.txt"
both s6 "$J" "the corner of wall 1 and wall 2, First floor, is open, 2 ft apart"; both s6 "$J" "the corner of wall 2 and wall 3, First floor, is open, 2 ft apart"
# The partitions are indoors, whatever the open corners make of them.
says s6 "$T/check.txt" "wall 2, First floor, has no footing or slab under it"

echo "== 4. A door or a window across the end of a partition (d1 to d6) =="
WINDOW='wall 7, First floor, ends in it; its center can go to 18 ft 3/4 in or 21 ft 5 1/4 in along the wall (18 ft 3 3/4 in or 21 ft 8 1/4 in from the outside corner)'
again; refused d1 move "$J" window-0147 --offset "20 ft" "${S[@]}"; says d1 "$T/out.txt" "window 1 on First floor: $WINDOW"
refused d2 move "$J" door-0143 --offset "19.75 ft" "${S[@]}"; says d2 "$T/out.txt" "door 1: $WINDOW"
refused d3 door "$J" wall-0128 "Door 2868" --offset "15.75 ft" --sill "0 ft" "${S[@]}"
says d3 "$T/out.txt" "the new door: wall 8, First floor, ends in it; its center can go to 14 ft 2 3/4 in or 17 ft 3 1/4 in along the wall (14 ft 5 3/4 in or 17 ft 6 1/4 in from the outside corner)"
refused d4 move "$J" window-0147 --offset "18 ft 1 in" "${S[@]}"; b move "$J" window-0147 --offset "18 ft 3/4 in" "${S[@]}"
refused d4 move "$J" window-0147 --offset "21 ft 5 in" "${S[@]}"; b move "$J" window-0147 --offset "21 ft 5 1/4 in" "${S[@]}"; checked d4 "$J" "2 things found" 2
# A job that has one, as one saved before today does: the window's offset written in the file.
python3 - "$H" "$J" <<'PY'
import re, sys
job = open(sys.argv[1]).read()
at = job.index('"offset"', job.index('"path": "window-0148"'))
open(sys.argv[2], "w").write(job[:at] + re.sub(r'"value": [0-9.]+', '"value": 12.0', job[at:], count=1))
PY
b set "$J" job-0001 overhead 10 "${S[@]}"; checked d5 "$J" "3 things found" 3
says d5 "$T/check.txt" "window-0148: wall 9, First floor, ends in it; its center can go to 10 ft 3/4 in or 13 ft 5 1/4 in along the wall (10 ft 3 3/4 in or 13 ft 8 1/4 in from the outside corner)"
b estimate "$J"; b move "$J" window-0148 --offset "13 ft 6 in" "${S[@]}"; checked d6 "$J" "2 things found" 2

echo "== 5. A level's height measured, and what is said of the money (m1 to m3) =="
again; "$P" measure "$J" level-0114 "level height" "10 ft" --source tape > "$T/out.txt"
says m1 "$T/out.txt" "9 walls on First floor stand at 9 ft by their own height and were not changed"; says m1 "$T/out.txt" "the price has no figure yet"
# Prices, all made up: 2 to 14 dollars by turns, four of them typed, and the crews at $50 an hour.
"$P" export prices "$H" "$T/p.csv" >/dev/null
python3 - "$T/p.csv" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1], newline="")))
for n, row in enumerate(rows[1:]):
    row += [""] * (6 - len(row)); row[2] = str(2 + n % 13); row[4] = "Known"; row[5] = "made up"
csv.writer(open(sys.argv[1], "w", newline="")).writerows(rows)
PY
b import prices "$H" "$T/p.csv" --status Known --source "made up"
for at in "Joist, 2x10=9" "Stud, 2x6=6" "Stud, 2x4=4" "Rafter, 2x8=12"; do b set "$H" "${at%=*}" price "${at#*=}" "${S[@]}"; done
for div in 2 3 6 7 8 9; do b crew "$H" "$div" 50 --status Known --source made-up; done
"$P" estimate "$H" > "$T/est.txt"; COST="$(grep -m1 '^ *Job cost' "$T/est.txt" | grep -oE '\$[0-9,.]+' | head -1)"; says m2 "$T/est.txt" "Job cost ~\$121,877.36"
again; "$P" measure "$J" level-0114 "level height" "10 ft" --source tape > "$T/out.txt"
says m2 "$T/out.txt" "the job cost is $COST, as it was"; never m2 "$T/out.txt" "has no figure yet"
b set "$H" job-0001 overhead 10 "${S[@]}"; b set "$H" job-0001 profit 10 "${S[@]}"
again; "$P" measure "$J" level-0114 "level height" "10 ft" --source tape > "$T/out.txt"; says m3 "$T/out.txt" "the price is \$147,471.61, as it was"; never m3 "$T/out.txt" "job cost"

[ "$FAILED" = 0 ] && echo "checksays: every check passed" || { echo "checksays: FAILED"; exit 1; }
