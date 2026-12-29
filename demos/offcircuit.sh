#!/usr/bin/env bash
# A device moved off its circuit says so, whatever verb moved it, and what has no price is counted (contract 542F; the figures are worked
# by hand in demos/offcircuit.md). Made up from end to end. Run from the repository root:  demos/offcircuit.sh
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
never() { if grep -qiF -- "$1" <<<"$2"; then fail "said, and should not be: $1"; fi; }
is() { if [ "$2" = "$3" ]; then printf '    %-46s %s\n' "$1" "$2"; else fail "$1: got $2, wanted $3"; fi; }
refused() { if OUT="$("$P" "$@" 2>&1)"; then fail "taken, and should be refused: $*"; fi; }
power() { "$P" takeoff "$1" | sed -n '/^Power /,/^$/p'; }
request() { "$P" export subcontractor "$1" r.csv "${@:2}" >said.txt; sed 's/""/"/g' r.csv; }

"$P" sixteen h.json >/dev/null
LEFT="its power connection stayed behind: 1 open end"
BOX="receptacle, living"

echo "== 1. A receptacle raised off its cable =="
"$P" copy h.json e.json --for "Sparks Electric" >/dev/null
says "Power: 1 open end" "Power: $(power h.json | grep -oE '[0-9]+ open ends?')"
OUT="$("$P" measure e.json "$BOX" "height above its level" "18 in" --source Sparks)"; echo "$OUT"
says "$LEFT" "$OUT"
says "$LEFT" "$("$P" compare h.json e.json)"
cp h.json t.json; says "$BOX: $LEFT" "$("$P" take t.json e.json --all)"
OUT="$(power t.json)"
says "2 open ends" "$OUT"; says "open: living circuit, piece 4 of 4: its second end at (30, 0.35, 1.4)" "$OUT"
says "living circuit, piece 4 of 4 passes over receptacle, living's Power connection at (30, 0.35, 1.7): no end of it is there, and its second end is open" "$OUT"
never "joined to it" "$OUT"
cp h.json m.json; says "$LEFT" "$("$P" move m.json "$BOX" --by "1 ft east" "${K[@]}")"
says "3 open ends" "$(power m.json)"
printf 'Reference,As found,Measured by,On\n271 height above its level,18 in,Sam,2026-12-20\n' >found.csv
cp h.json f.json; says "$LEFT" "$("$P" import field-sheet f.json found.csv --anyway)"
refused set h.json "$BOX" "height above its level" "18 in" "${K[@]}"; says 'is a measurement: measure' "$OUT"

echo; echo "== 2. The same words for every trade =="
LAV="its cold, hot and waste connections stayed behind: 3 open ends"
cp h.json m.json; says "its supply connection stayed behind: 1 open end" "$("$P" move m.json "register, living west" --by "1 ft east" "${K[@]}")"
"$P" copy h.json l.json --for "Drip Plumbing" >/dev/null
says "$LAV" "$("$P" measure l.json "lavatory 1" "height above its level" "36 in" --source Drip)"
says "$LAV" "$("$P" compare h.json l.json)"
cp h.json m.json; says "$LAV" "$("$P" turn m.json "lavatory 1" --by 180 "${K[@]}")"

echo; echo "== 3. A run taken out =="
COLD="water closet 1: its cold connection is open: 1 open end"
"$P" copy h.json w.json --for "Drip Plumbing" >/dev/null
says "$COLD" "$("$P" remove w.json "cold to water closet 1")"
says "$COLD" "$("$P" compare h.json w.json)"
cp h.json t.json; says "$COLD" "$("$P" take t.json w.json --all)"
says "its cold connection is open: 1 open end" "$(request t.json --system Plumbing | grep -F ',water closet 1,')"

echo; echo "== 4. Drawn, and priced =="
says "Receptacles: 2 drawn and priced; the rooms' rule counts 50" "$("$P" estimate h.json)"
never "no price of ours" "$(request h.json --division 16)"
"$P" copy h.json c.json --for "Sparks Electric" >/dev/null
"$P" copy c.json "receptacle, kitchen" --by "6 ft west" --source Sparks >/dev/null
says "added work with no price: 1 thing" "$("$P" compare h.json c.json)"
cp h.json t.json; says "1 thing added has no price yet" "$("$P" take t.json c.json --all)"
RULE="Receptacles: 3 drawn, 2 priced; the rooms' rule counts 50"
says "$RULE" "$("$P" estimate t.json)"
OUT="$(request t.json --division 16)"
says "$RULE" "$OUT"; says "no price of ours" "$(grep -F ',Duplex receptacle,' <<<"$OUT")"
is "rows with no price of ours" "$(grep -cF 'no price of ours' <<<"$OUT")" 1
says "1 drawn with no price of ours" "$(cat said.txt)"
"$P" run c.json "first floor" cable "Cable 0.4 in round, assumed" --points "2,3 21,3" --height "8 ft" --system Power "${K[@]}" >/dev/null
"$P" place c.json "first floor" fixture Switch --at "20,0.3" --offset "48 in" --system Power "${K[@]}" >/dev/null
says "added work with no price: 3 things" "$("$P" compare h.json c.json)"
cp h.json t.json; says "3 things added have no price yet" "$("$P" take t.json c.json --all)"
is "rows with no price of ours" "$(request t.json --division 16 | grep -cF 'no price of ours')" 3

echo; echo "== 5. A system by the name of its kind =="
cp h.json s.json
RUN=("first floor" pipe "Pipe 1/2 in round" --points "30,3 30,9" --height "2 ft" "${K[@]}" --system)
says "in Cold water" "$("$P" run s.json "${RUN[@]}" "Domestic Cold Water")"
says "Cold water  (Domestic Cold Water; 23 straight pieces, 75.62 LF)" "$("$P" takeoff s.json)"
never "in Cold water" "$("$P" run s.json "${RUN[@]}" "Cold water")"
"$P" system s.json "Cold, upstairs" "Domestic Cold Water" >/dev/null
HAVE='which is not a system in this job: it has "Supply air", "Return air", "Refrigerant", "Cold water", "Hot water", "Sanitary", "Vent", "Power", "Lighting"'
refused run s.json "${RUN[@]}" "Domestic Cold Water"; says "$HAVE, \"Cold, upstairs\"" "$OUT"
refused run h.json "${RUN[@]}" "Exhaust Air"; says "$HAVE" "$OUT"

echo
if [ "$BAD" = 0 ]; then echo "offcircuit: all of it holds"; else echo "offcircuit: $BAD FAILED"; exit 1; fi
