#!/usr/bin/env bash
# A copy of the job goes out to another party and comes back: who is working, what differs, each change taken or left
# (contract 379C; the figures are worked by hand in demos/copyback.md). Made up from end to end.
# Run from the repository root:  demos/copyback.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"     # the name kept for this run, not the one of whoever runs it
cd "$T"
K=(--status Known --source "made-up plan")
M=(--status Known --source "made-up price")
DAY="$(date -u +%F)"
fail() { echo "FAIL: $*"; exit 1; }
says() { grep -qF -- "$1" <<<"$2" || { echo "$2"; fail "not said: $1"; }; echo "    $1"; }
never() { ! grep -qF -- "$1" <<<"$2" || { echo "$2"; fail "said, and should not be: $1"; }; }
cost() { "$P" estimate "$1" | awk '/^  Job cost/ {print $3}'; }
is() { [ "$2" = "$3" ] || fail "$1: got $2, wanted $3"; printf '    %-46s %s\n' "$1" "$2"; }
refused() { local want="$1" out; shift
  if out="$("$@" 2>&1)"; then fail "accepted: $*"; fi
  grep -qF -- "$want" <<<"$out" || { echo "$out"; fail "the refusal does not say: $want"; }
  [ "$(wc -l <<<"$out")" = 1 ] || { echo "$out"; fail "a refusal of more than one line"; }
  echo "    refused: $out"
}
value() { # file, path, part, value: what the saved job holds
  python3 - "$@" <<'PY'
import json, sys
d = next((x for x in json.load(open(sys.argv[1]))["data"] if x["path"] == sys.argv[2]), None)
print("gone" if d is None else json.dumps(d["attributes"][sys.argv[3]][sys.argv[4]][sys.argv[5]]))
PY
}

echo "== The house =="
"$P" new house.json "Copy back (not a real job)" >/dev/null
"$P" level house.json ground --elevation "0 ft" --height "8 ft" "${K[@]}" >/dev/null
"$P" type house.json wall "wall 6 in" --thickness "6 in" "${K[@]}" >/dev/null
"$P" type house.json pipe "pipe 3/4 in" --round "3/4 in" "${K[@]}" >/dev/null
"$P" system house.json "cold water" "Domestic Cold Water" >/dev/null
"$P" wall house.json level-0002 type-0003 --points "0,0 20,0 20,10 0,10" --closed --height "8 ft" "${K[@]}" >/dev/null
W5="$("$P" wall house.json level-0002 type-0003 --points "0,6 8,6" --height "8 ft" "${K[@]}" | grep -o 'wall-[0-9]*')"
RUN="$("$P" run house.json level-0002 pipe type-0004 --points "2,2 12,2" --height "1 ft" --system system-0005 "${K[@]}" | grep -o 'pipe-[0-9]*')"
"$P" import items house.json starter >/dev/null
LAV="$("$P" items house.json | sed -n 's/.*Lavatory \[\(type-[0-9]*\)\].*/\1/p')"
WH="$("$P" items house.json | sed -n 's/.*Water heater, 50 gal \[\(type-[0-9]*\)\].*/\1/p')"
HEATER="$("$P" place house.json level-0002 "$WH" --at "16,6" "${K[@]}" | grep -o '^equipment-[0-9]*')"
priced() { # file, thing, line, quantity, price, cost type, division
  local n=(); [[ "$4" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); "$P" line "$1" "$2" "$3" "$4" "${n[@]}" --cost-type "$6" --division "$7" >/dev/null
  "$P" set "$1" "$2" unit_cost "$5" --line "$3" "${M[@]}" >/dev/null
}
priced house.json "$W5" "Partition framing" face_area 4 material 6
priced house.json "$HEATER" "Water heater, set" 1 1450 subcontract 15
priced house.json "$RUN" "Copper pipe, installed" true_length 9.50 subcontract 15
"$P" set house.json job-0001 overhead 10 "${K[@]}" >/dev/null
"$P" set house.json job-0001 profit 10 "${K[@]}" >/dev/null
# Marked since contract 482E: the water heater and its line are on an item whose sizes are the starter's, Assumed. The dollars are the same.
is "job cost, by hand 256 + 1,450 + 95" "$(cost house.json)" '~$1,801.00'
cp house.json asitwas.json

echo; echo "== 1. The plumber's copy =="
OUT="$("$P" copy house.json plumber.json --for "Reyes Plumbing" --with costs)"
says "a copy for Reyes Plumbing" "$OUT"
cmp -s house.json asitwas.json || fail "making a copy changed the job"
"$P" check plumber.json >/dev/null || fail "the copy does not check"
refused "is already there" "$P" copy house.json plumber.json --for "Reyes Plumbing"
is "nothing changed yet: job cost of the copy" "$(cost plumber.json)" '~$1,801.00'
says "0 added, 0 removed, 0 changed, 0 both changed" "$("$P" compare house.json plumber.json)"

"$P" me "Ana Ruiz" "plumbing"
L1="$("$P" place plumber.json level-0002 "$LAV" --at "3,8" "${K[@]}" | grep -o '^fixture-[0-9]*')"
priced plumber.json "$L1" "Lavatory, set" 1 620 subcontract 15
"$P" move plumber.json "$RUN" --by "0,1" "${K[@]}" >/dev/null
"$P" measure plumber.json "$WH" width "20 in" --source "laser" >/dev/null
is "the measurement says who" "$(value plumber.json "$WH" pl::item width source)" "\"laser, Ana Ruiz, plumbing, $DAY\""
"$P" me none >/dev/null
"$P" move house.json "$W5" --by "0,1" "${K[@]}" >/dev/null
"$P" measure house.json "$WH" width "24 in" --source "tape" >/dev/null
is "with no name kept, a source is as typed" "$(value house.json "$WH" pl::item width source)" '"tape"'

cp house.json h.json; cp plumber.json p.json
OUT="$("$P" compare house.json plumber.json)"; echo "$OUT"
cmp -s house.json h.json && cmp -s plumber.json p.json || fail "compare changed a file"
says "Reyes Plumbing" "$OUT"
says "added     Lavatory (new in the copy)" "$OUT"     # no number of the job's (contract 544T point 7)
says 'job cost $1,801.00 now, $2,421.00 with this taken' "$OUT"
says "(2, 2) to (12, 2) ft; in the copy (2, 3) to (12, 3) ft" "$OUT"
never 'job cost $1,801.00 now, $1,801.00 with this taken' "$OUT"
says "both changed  Water heater, 50 gal ($WH), width" "$OUT"
says "laser, Ana Ruiz, plumbing, $DAY" "$OUT"
says "1 added, 0 removed, 1 changed, 1 both changed" "$OUT"
says 'job cost $1,801.00 now, $2,421.00 with all taken' "$OUT"
says 'price $2,179.21 now, $2,929.41 with all taken' "$OUT"
never "wall 5" "$OUT"
never "$HEATER" "$OUT"

echo "-- taken, but the heater"
refused "is not in the list" "$P" take house.json plumber.json --but "Water heeter"
cmp -s house.json h.json || fail "a refused take changed the job"
OUT="$("$P" take house.json plumber.json --but "Water heater, 50 gal")"; echo "$OUT"
says "taken     Lavatory" "$OUT"
says "both changed  Water heater, 50 gal" "$OUT"
says 'the job cost was $1,801.00 and is now $2,421.00' "$OUT"
is "job cost by the estimate" "$(cost house.json)" '~$2,421.00'
is "the run" "$(value house.json "$RUN" pl::segment line value)" "[[2.0, 3.0], [12.0, 3.0]]"
says "taken from the copy (Reyes Plumbing)" "$(value house.json "$RUN" pl::segment line source)"
says "Ana Ruiz, plumbing, $DAY" "$(value house.json "$RUN" pl::segment line source)"
is "the heater, as the job has it" "$(value house.json "$WH" pl::item width value)" "24.0"
is "wall 5, where the job moved it" "$(value house.json "$W5" pl::wall line value)" "[[0.0, 7.0], [8.0, 7.0]]"
"$P" check house.json || fail "check"
cmp -s plumber.json p.json || fail "take changed the copy"
cp house.json h.json
OUT="$("$P" take house.json plumber.json --all)"
says "nothing to take" "$OUT"
cmp -s house.json h.json || fail "a second take changed the job"

echo; echo "== 2. One name on two things, one removed, one gone =="
cp asitwas.json house.json
"$P" copy house.json second.json --for "Reyes Plumbing" >/dev/null
A="$("$P" place second.json level-0002 "$LAV" --at "3,8" "${K[@]}" | grep -o '^fixture-[0-9]*')"
priced second.json "$A" "Lavatory, set" 1 620 subcontract 15
"$P" remove second.json "$RUN" >/dev/null
B="$("$P" place house.json level-0002 "$LAV" --at "15,3" "${K[@]}" | grep -o '^fixture-[0-9]*')"
priced house.json "$B" "Lavatory, set" 1 700 subcontract 15
is "job cost, by hand 1,801 + 700" "$(cost house.json)" '~$2,501.00'
OUT="$("$P" compare house.json second.json)"; echo "$OUT"
says "comes in as Lavatory 2" "$OUT"
says 'job cost $2,501.00 now, $3,121.00 with this taken' "$OUT"
says "removed   pipe" "$OUT"
says 'job cost $2,501.00 now, $2,406.00 with this taken' "$OUT"
says 'job cost $2,501.00 now, $3,026.00 with all taken' "$OUT"
OUT="$("$P" take house.json second.json --only "Lavatory")"; echo "$OUT"
says "left      " "$OUT"
is "job cost with the lavatory" "$(cost house.json)" '~$3,121.00'
"$P" take house.json second.json --all >/dev/null
is "job cost with both" "$(cost house.json)" '~$3,026.00'
is "the job's own lavatory stands where it did" "$(value house.json "$B" pl::placed at value)" "[15.0, 3.0]"
[ "$("$P" show house.json | grep -c '  Lavatory .*\[fixture\]')" = 2 ] || fail "not two lavatories"
"$P" check house.json || fail "check"
cp asitwas.json house.json
"$P" copy house.json third.json --for "Reyes Plumbing" >/dev/null
"$P" move third.json "$RUN" --by "0,1" "${K[@]}" >/dev/null
"$P" remove house.json "$RUN" >/dev/null
OUT="$("$P" compare house.json third.json)"
says "both changed  pipe" "$OUT"
says "not in the job now" "$OUT"
says "nothing to take" "$("$P" take house.json third.json --all)"

echo; echo "== 3. What is not a copy of this job =="
cp asitwas.json house.json; cp asitwas.json plain.json
"$P" move plain.json "$RUN" --by "0,1" "${K[@]}" >/dev/null
B="$("$P" place house.json level-0002 "$LAV" --at "15,3" "${K[@]}" | grep -o '^fixture-[0-9]*')"
OUT="$("$P" compare house.json plain.json)"
says "compared by name and kind" "$OUT"
says "0 added, 1 removed, 1 changed, 0 both changed" "$OUT"
OUT="$("$P" take house.json plain.json --all)"
says "left      Lavatory ($B)" "$OUT"
[ "$(value house.json "$B" pl::placed at value)" = "[15.0, 3.0]" ] || fail "a thing the job added was taken off"
"$P" new other.json "Another job (not a real one)" >/dev/null
"$P" copy other.json othercopy.json --for "Reyes Plumbing" >/dev/null
cp house.json h.json
refused "is not a copy of this job" "$P" compare house.json othercopy.json
refused "is not a copy of this job" "$P" compare house.json other.json
refused "is not a copy of this job" "$P" take house.json othercopy.json --all
refused "say what to take" "$P" take house.json plain.json
cmp -s house.json h.json || fail "a refusal changed the job"

echo; echo "== 4. Who is working =="
says "no name is kept" "$("$P" me)"
"$P" me "Ana Ruiz" "plumbing" >/dev/null
says "Ana Ruiz, plumbing" "$("$P" me)"
never "Ana Ruiz" "$(cat asitwas.json)"
refused "a name and a trade" "$P" me "Ana Ruiz"

echo; echo "== 5. What it changed, said so another trade can trust it (contract 499C) =="
"$P" me none >/dev/null
S=(--status Known --source)
echo "-- a line taken off, one added, a run added, overhead"
cp asitwas.json house.json
refused '--for "<party>"' "$P" copy house.json forgot.json
[ ! -e forgot.json ] || fail "a copy for nobody was written"
"$P" copy house.json sub.json --for "Reyes Plumbing" --with costs >/dev/null
"$P" remove-line sub.json "$W5" "Partition framing" >/dev/null
"$P" line sub.json "$W5" "Blocking" face_area --cost-type material --division 6 >/dev/null
NEW="$("$P" run sub.json level-0002 pipe type-0004 --points "2,4 12,4" --height "1 ft" --system system-0005 "${K[@]}" | grep -o 'pipe-[0-9]*')"
OUT="$("$P" set sub.json job-0001 overhead 20 "${K[@]}")"
says "overhead was 10% and is now 20%" "$OUT"
says 'the price is as it was: $2,179.21' "$OUT"          # the builder's, as it was sent: 1,801.00 x 1.1 x 1.1 (contract 533E)
never "no measure changed" "$OUT"
OUT="$("$P" compare house.json sub.json)"; echo "$OUT"
says "removed   wall 5 ($W5), line Partition framing taken off: 64 SF, \$256.00" "$OUT"
says 'job cost $1,801.00 now, $1,545.00 with this taken' "$OUT"
says "added     wall 5 ($W5), line Blocking: 64 SF, not priced" "$OUT"
says "(new in the copy), pipe: 3/4 in cold water, 10 ft long, ground, not priced" "$OUT"
never "($NEW)" "$OUT"
says "the job's overhead: 10 %; in the copy 20 %" "$OUT"
says 'price $2,179.21 now, $2,377.32 with this taken' "$OUT"
says "by Reyes Plumbing: made-up plan" "$OUT"
says "things: 1 added, 0 removed, 1 changed, 0 both changed" "$OUT"
says "lines: 1 added, 1 removed, 0 changed, 0 both changed" "$OUT"
"$P" take house.json sub.json --all >/dev/null
is "the job's cost is the copy's" "$(cost house.json)" "$(cost sub.json)"
OUT="$("$P" compare house.json sub.json)"
says "things: 0 added, 0 removed, 0 changed, 0 both changed" "$OUT"
says "lines: 0 added, 0 removed, 0 changed, 0 both changed" "$OUT"

echo "-- both changed one line: each side said, and the copy's side taken by its word"
cp asitwas.json house.json
"$P" copy house.json framer.json --for "Framer" >/dev/null
"$P" set framer.json "$W5" waste 15 --line "Partition framing" "${S[@]}" "the crew" >/dev/null
"$P" set house.json "$W5" waste 10 --line "Partition framing" "${S[@]}" "the book" >/dev/null
is "in the job, by hand 281.60 + 1,545" "$(cost house.json)" '~$1,826.60'
cp house.json h.json
OUT="$("$P" take house.json framer.json --only "Partition framing")"; echo "$OUT"
says "waste: 10 %; in the copy 15 %: left for you" "$OUT"
says "--use-copy \"$W5: Partition framing, waste\"; or set it by hand" "$OUT"
cmp -s house.json h.json || fail "what both changed was settled without a word"
OUT="$("$P" take house.json framer.json --use-copy "$W5: Partition framing, waste")"; echo "$OUT"
says 'the job cost was $1,826.60 and is now $1,839.40' "$OUT"
says "the crew, taken from the copy (Framer)" "$(cat house.json)"
cp asitwas.json house.json
"$P" remove-line house.json "$W5" "Partition framing" >/dev/null
OUT="$("$P" compare house.json framer.json)"
says "line Partition framing: taken off in the job; in the copy its waste is 15 %" "$OUT"
says "by Framer: the crew" "$OUT"

echo "-- the mounting heights, a row at a time"
cp asitwas.json house.json
"$P" copy house.json volt.json --for "Volt Electric" >/dev/null
"$P" export database volt.json tables >/dev/null
sed -i 's/^switch,[^,]*,[^,]*,.*/switch,top 3 ft up,Known,our own/; s/^panelboard,[^,]*,[^,]*,.*/panelboard,top 5 ft up,Known,our own/' "tables/mounting heights.csv"
"$P" import database volt.json tables >/dev/null
OUT="$("$P" compare house.json volt.json)"; echo "$OUT"
says "the job's mounting height, switch: top 4 ft up, Assumed; in the copy top 3 ft up, Known" "$OUT"
says "the job's mounting height, panelboard: top 6 ft up, Assumed; in the copy top 5 ft up, Known" "$OUT"
says "by Volt Electric: our own" "$OUT"
never "job-0001 (job-0001)" "$OUT"
never "as the copy has it" "$OUT"
"$P" take house.json volt.json --only switch >/dev/null
OUT="$("$P" compare house.json volt.json)"
never "mounting height, switch" "$OUT"
says "things: 0 added, 0 removed, 1 changed, 0 both changed" "$OUT"

echo "-- the sample house: board swapped for tile, and the soil stack moved"
"$P" sixteen sample.json >/dev/null
# The closets are put against the stack, 0.15 ft north, as the sample drew them until contract 488F2: two clashes to be gone.
for c in fixture-0154 fixture-0157; do "$P" move sample.json $c --by "0,0.15" "${K[@]}" >/dev/null; done
BOARD="Gypsum board, both sides"
"$P" material sample.json "Gypsum board 1/2 in" sheet >/dev/null
"$P" set sample.json "Gypsum board 1/2 in" order "32 SF/sheet" "${M[@]}" >/dev/null
"$P" set sample.json "Gypsum board 1/2 in" price 16 "${M[@]}" >/dev/null
"$P" material sample.json "Tile flooring" SF >/dev/null
"$P" set sample.json "Tile flooring" price 9 "${M[@]}" >/dev/null
"$P" set sample.json wall-0017 made_of "Gypsum board 1/2 in" --line "$BOARD" >/dev/null
"$P" copy sample.json owner.json --for "Pat Owner" --with costs >/dev/null
"$P" copy sample.json reyes.json --for "Reyes Plumbing" >/dev/null
"$P" set owner.json wall-0017 made_of "Tile flooring" --line "$BOARD" >/dev/null
"$P" move reyes.json pipe-0246 --by "0,0.5" "${K[@]}" >/dev/null
"$P" compare sample.json owner.json >owner.txt & ONE=$!
"$P" compare sample.json reyes.json >reyes.txt & TWO=$!
"$P" clashes sample.json >was.txt & THREE=$!
"$P" clashes reyes.json >is.txt & FOUR=$!
wait $ONE; wait $TWO; wait $THREE; wait $FOUR
OUT="$(cat owner.txt)"; echo "$OUT"
says "line Gypsum board, both sides, made of: Gypsum board 1/2 in; in the copy Tile flooring" "$OUT"
says "with all taken" "$(grep -F "job cost $(cost sample.json | tr -d '~') now, $(cost owner.json | tr -d '~') with all taken" owner.txt)"
says "by Pat Owner" "$OUT"
says "lines: 0 added, 0 removed, 1 changed, 0 both changed" "$OUT"
says "clashes with all taken: none gone, none new" "$OUT"
never "order factor" "$OUT"
OUT="$(cat reyes.txt)"; echo "$OUT"
says "clashes with all taken: 2 gone, 2 new" "$OUT"
says "gone  Water closet and 3 in waste stack: first floor" "$OUT"
says "gone  Water closet and 3 in waste stack: second floor" "$OUT"
says "new   3/4 in cold water and 3 in waste stack: first floor" "$OUT"
says "new   3/4 in cold water and 3 in waste stack: second floor" "$OUT"
# The clash list's own words, of the two files: the same two pairs go and the same two come.
stack() { sed -n '/^Hard clashes/,/^Within tolerance/p' "$1" | grep -F "[pipe-0246]" | grep -c "$2"; }
is "closets on the stack, before" "$(stack was.txt 'Water closet')" 2
is "closets on the stack, after" "$(stack is.txt 'Water closet' || true)" 0
is "cold water on the stack, before" "$(stack was.txt 'cold' || true)" 0
is "cold water on the stack, after" "$(stack is.txt 'cold')" 2

echo; echo "demos/copyback.sh: all as worked by hand"
