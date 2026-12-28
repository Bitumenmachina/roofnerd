#!/usr/bin/env bash
# The bid request asks for all of the work, and says what it does not carry (contract 538F; the figures are worked by hand in
# demos/requestwhole.md). Made up from end to end. Run from the repository root:  demos/requestwhole.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"
cd "$T"
K=(--status Known --source "made-up")
BAD=0
fail() { echo "FAIL: $*"; BAD=$((BAD + 1)); }
says() { if grep -qF -- "$1" <<<"$2"; then echo "    $1"; else fail "not said: $1"; fi; }
never() { if grep -qiE -- "$1" <<<"$2"; then fail "said, and should not be: $(grep -m1 -oiE -- "$1" <<<"$2")"; fi; }
is() { if [ "$2" = "$3" ]; then printf '    %-46s %s\n' "$1" "$2"; else fail "$1: got $2, wanted $3"; fi; }
# A request as a person reads its rows: a cell's doubled quotes as they were typed.
request() { "$P" export subcontractor "$1" r.csv "${@:2}" >said.txt; sed 's/""/"/g' r.csv; }
bare() { request "$@" | grep -cF 'no price of ours' || true; }
page() { "$P" export page "$1" r.html --for subcontractor "${@:2}" >/dev/null; grep -oF 'no price of ours' r.html | wc -l | tr -d ' '; }

"$P" sixteen h.json >/dev/null

echo "== 1. Drawn with no price of ours =="
cp h.json a.json
"$P" place a.json "first floor" fixture "hose bibb" --at "0,10" --offset "2 ft" --system "Cold water" "${K[@]}" >/dev/null
"$P" run a.json "first floor" pipe "Pipe 3/4 in round" --points "20,22 25,22" --height "1 ft" --system "Cold water" "${K[@]}" >/dev/null
"$P" run a.json "first floor" pipe "Pipe 3/4 in round" --points "20,24 32,24" --height "1 ft" --system "Cold water" "${K[@]}" >/dev/null
"$P" place a.json "first floor" fixture "smoke alarm" --at "12,12" --offset "7 ft" --system "Power" "${K[@]}" >/dev/null
"$P" run a.json "first floor" cable "Cable 0.4 in round, assumed" --points "2,3 21,3" --height "8 ft" --system "Power" "${K[@]}" >/dev/null
is "rows on the plain request" "$(bare a.json)" 5
says "5 drawn with no price of ours" "$(cat said.txt)"
for cut in "--system Plumbing 3" "--system Cold_water 3" "--division 15 3" "--division 16 2" "--system Power 2"; do
  read -r flag what n <<<"$cut"
  is "rows on $flag ${what/_/ }" "$(bare a.json "$flag" "${what/_/ }")" "$n"
  is "on its page" "$(page a.json "$flag" "${what/_/ }")" "$n"
done
is "on the page of all" "$(page a.json)" 5
says '3/4" pipe, material not said: first floor 71.52 LF, second floor 12.6 LF; 84.12 LF in all' "$(request a.json --system Plumbing)"

echo; echo "== 2. In no trade =="
cp h.json n.json
OUT="$("$P" place n.json "first floor" fixture "floor drain" --at "30,10" --offset "0 ft" "${K[@]}")"; echo "$OUT"
says "in no system, so on no trade's request" "$OUT"; says '--system' "$OUT"
says "in no system, so on no trade's request" "$("$P" place n.json "first floor" fixture "receptacle" --at "8,1" --offset "1 ft" "${K[@]}")"
OUT="$(request n.json)"
says "In no trade" "$OUT"; says "floor drain, first floor" "$OUT"; says "receptacle, first floor" "$OUT"
for cut in "--system Plumbing" "--division 16"; do
  says "2 things placed in no system are not in this list" "$(request n.json $cut)"
done

echo; echo "== 3. The rooms' rule =="
RULE="Receptacles: 2 drawn and priced; the rooms' rule counts 50"
says "$RULE" "$("$P" estimate h.json)"; says "$RULE" "$(request h.json --division 16)"
never "rooms' rule" "$(request h.json --system Plumbing)"

echo; echo "== 4. No fitting drawn =="
OUT="$(request h.json --system Plumbing)"
says 'Cold water: 6 places where a run meets another with no fitting drawn, Assumed: 1 of 1" x 1/2", 2 of 3/4" x 3/4", 3 of 3/4" x 1/2"' "$OUT"
says 'Hot water: 3 places where a run meets another with no fitting drawn, Assumed: 2 of 3/4" x 3/4", 1 of 3/4" x 1/2"' "$OUT"
says 'Sanitary: 4 places where a run meets another with no fitting drawn, Assumed: 1 of 4" x 2", 2 of 3" x 3" x 2", 1 of 3" x 1 1/2"' "$OUT"
never "Vent: [0-9]+ places? where" "$OUT"
never "Supply air: [0-9]+ places? where" "$OUT"
says 'By size: Fitting, installed: 3/4" elbow: first floor 6 EA; 6 EA in all' "$OUT"
says 'By size: Fitting, installed: 1/2" elbow: first floor 4 EA, second floor 4 EA; 8 EA in all' "$OUT"
is "elbows, by size" "$(grep -oE 'By size: Fitting.*; [0-9]+ EA in all' <<<"$OUT" | sed -E 's/.*; ([0-9]+) EA in all/\1/' | paste -sd+ | bc)" 29

echo; echo "== 5. A resized run's elbow =="
cp h.json s.json
CHECK="cold main to the baths, elbow 1 is on it, and keeps the size it was made: check it"
says "$CHECK" "$("$P" size s.json "cold main to the baths, piece 1 of 2" "1 in" "${K[@]}")"
says "$CHECK" "$("$P" compare h.json s.json)"
cp h.json t.json; says "$CHECK" "$("$P" take t.json s.json --all)"
says "keeps the size it was made: check it" "$(request s.json --system Plumbing | grep -F '"cold main to the baths, elbow 1"')"
OUT="$("$P" size s.json "cold main to the baths, piece 2 of 2" "1 in" "${K[@]}")"; echo "$OUT"
says "cold main to the baths, elbow 1 is on it, and is 1 in now" "$OUT"; never "check it" "$OUT"
OUT="$(request s.json --system Plumbing)"
says '1" elbow' "$(grep -F '"cold main to the baths, elbow 1"' <<<"$OUT")"; never "keeps the size" "$OUT"
says '1" elbow: first floor 4 EA; 4 EA in all' "$OUT"; says '3/4" elbow: first floor 5 EA; 5 EA in all' "$OUT"

echo; echo "== 6. A fixture moved off its pipes =="
cp h.json m.json
LEFT="its cold, hot and waste connections stayed behind: 3 open ends"
OUT="$("$P" move m.json "lavatory 1" --by "2 ft east" "${K[@]}")"; echo "$OUT"
says "$LEFT" "$OUT"; never "nothing followed" "$OUT"
says "$LEFT" "$("$P" compare h.json m.json)"
OUT="$(request m.json --system Plumbing)"
says "its cold, hot and waste connections are open: 3 open ends" "$(grep -F ',lavatory 1,' <<<"$OUT")"
says "Cold water: 3 open ends: lavatory 1: its Cold water connection; water service, piece 1 of 4: its first end; cold to lavatory 1, piece 2 of 2: its second end" "$OUT"
says "Hot water: 2 open ends" "$OUT"; says "Sanitary: 3 open ends" "$OUT"

echo; echo "== 7. What the price leaves out =="
cp h.json l.json
for y in 22 24; do "$P" run l.json "first floor" pipe "Pipe 3/4 in round" --points "20,$y 25,$y" --height "1 ft" --system "Cold water" "${K[@]}" >/dev/null; done
"$P" export estimate l.json l.xlsx >/dev/null; "$P" export pm l.json pm.xlsx >/dev/null; "$P" export pm l.json pm.csv >/dev/null
says "Leaves out: 2 pipes, not priced" "$("$P" proposal l.json 2>/dev/null)"
for book in "l.xlsx Price" "pm.xlsx Job cost"; do
  read -r file row <<<"$book"
  is "$file, under the $row" "$(python3 - "$file" "$row" <<'PY'
import sys, openpyxl
file, row = sys.argv[1:]
book = openpyxl.load_workbook(file)
rows = [[c.value for c in r] for s in book for r in s.iter_rows()]
at = next(i for i, r in enumerate(rows) if r and r[0] == row)
print(rows[at + 1][0])
PY
)" "Leaves out: 2 pipes, not priced"
done
says "Leaves out: 2 pipes, not priced" "$(cat pm.csv)"

echo; echo "== 8. They and their =="
cp h.json b.json
for cut in "Plumbing 18500" "Power 4200"; do
  read -r system total <<<"$cut"
  "$P" export subcontractor b.json r.csv --system "$system" >/dev/null
  sed "s/^Total,/Total,$total/" r.csv >"$system.csv"
done
OUT="$("$P" import bid b.json Plumbing.csv --from "Test Pipe Co")"
OUT="$OUT"$'\n'"$("$P" award b.json "Test Pipe Co" "${K[@]}" 2>&1 || true)"; echo "$OUT"
says "Test Pipe Co, on system Plumbing: Awarded" "$OUT"; says 'their bid: $18,500.00' "$OUT"
"$P" import bid b.json Power.csv --from "Test Pipe Co" >/dev/null
if TWO="$("$P" award b.json "Test Pipe Co" "${K[@]}" 2>&1)"; then fail "one of two bids awarded unasked"; else echo "$TWO"; says "Test Pipe Co has 2 bids" "$TWO"; fi
never "\b(he|his|him)\b" "$OUT$TWO$("$P" bids b.json)$("$P" show b.json)"
OUT="$("$P" compare h.json m.json)"
never "job cost with it" "$OUT"; says 'job cost $394,705.37 now, $394,705.37 with all taken' "$OUT"

echo
if [ "$BAD" = 0 ]; then echo "the request asks for all of the work: as worked by hand"; else echo "$BAD wrong"; exit 1; fi
