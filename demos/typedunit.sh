#!/usr/bin/env bash
# A typed quantity keeps its unit, and a price list keeps its own word (DECISIONS.md call 538, contract 538B): the figures by hand
# are in demos/typedunit.md, written before it was built. From an empty job at the command line; every price is made up.
# Run from the root:  demos/typedunit.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3 (it says: $(tr '\n' '|' <<<"$2" | cut -c1-260))"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
same() { if cmp -s "$2" "$3"; then check "$1" yes "$4: the same file, byte for byte"; else check "$1" no "$4: $(diff "$2" "$3" | head -4 | tr '\n' '|')"; fi; }
A=(--status Assumed --source sketch)
J="$T/m3.json"
"$P" new "$J" "Fox Run" >/dev/null
"$P" level "$J" L1 --elevation "0 ft" --height "9 ft" "${A[@]}" >/dev/null
"$P" type "$J" wall E --thickness "6 in" "${A[@]}" >/dev/null
"$P" wall "$J" L1 E --points "0,0 36,0 36,28 0,28" --closed --face outside --height "9 ft" "${A[@]}" >/dev/null
"$P" import assemblies "$J" starter >/dev/null
"$P" set "$J" E priced_as "Exterior wall, 2x6, lap siding" >/dev/null
"$P" set "$J" "Lap siding" price '$2.85' --status Known --source "yard quote 114" >/dev/null
"$P" set "$J" job-0001 overhead 0 "${A[@]}" >/dev/null
"$P" set "$J" job-0001 profit 0 "${A[@]}" >/dev/null

echo "== u1. A typed quantity keeps the line's unit"
MOVED='the price was $3,611.52 and is $4,163.28'
for typed in 500 "250 + 250" "5 SQ" "500 SF"; do
  cp "$J" "$T/q.json"
  OUT="$("$P" set "$T/q.json" "wall 1" quantity "$typed" --line "Lap siding" "${A[@]}" 2>&1)"
  has u1 "$OUT" "$MOVED"
  hasnt u1 "$OUT" "now comes out in"
  has u1 "$("$P" estimate "$T/q.json" | grep -F "550.00 SF")" '1,567.50'
done
cp "$J" "$T/lf.json"
OUT="$("$P" set "$T/lf.json" "wall 1" quantity "40 LF" --line "Lap siding" "${A[@]}" 2>&1)"
has u1 "$OUT" "the line now comes out in LF; it came out in SF"
has u1 "$OUT" 'the price was $3,611.52 and is $2,595.78'
"$P" set "$J" "wall 1" quantity 500 --line "Lap siding" "${A[@]}" >/dev/null

echo "== u2. The price list keeps its own word"
"$P" set "$J" "Batt insulation" price '$1.10' --status Assumed --source "last year's job" >/dev/null
"$P" export prices "$J" "$T/k.csv" >/dev/null
has u2 "$(cat "$T/k.csv")" "Lap siding,SF,2.85,,Known,yard quote 114"
"$P" import prices "$J" "$T/k.csv" --status Assumed --source roundtrip >/dev/null 2>&1
"$P" export prices "$J" "$T/k2.csv" >/dev/null
same u2 "$T/k.csv" "$T/k2.csv" "brought back with a word given"
"$P" import prices "$J" "$T/k.csv" >/dev/null 2>&1
"$P" export prices "$J" "$T/k3.csv" >/dev/null
same u2 "$T/k.csv" "$T/k3.csv" "brought back with none given"
printf 'Material,Bought by,Price,How sure,Where from\nLap siding,SF,2.90,Known,yard quote 115\nBatt insulation,SF,1.20,,\n' > "$T/two.csv"
cp "$J" "$T/two.json"
"$P" import prices "$T/two.json" "$T/two.csv" --status Assumed --source "a phone call" >/dev/null 2>&1
"$P" export prices "$T/two.json" "$T/two-out.csv" >/dev/null
has u2 "$(cat "$T/two-out.csv")" "Lap siding,SF,2.9,,Known,yard quote 115"
has u2 "$(cat "$T/two-out.csv")" "Batt insulation,SF,1.2,,Assumed,a phone call"

echo "== u3. The job by its name"
for name in "the job" job "Fox Run"; do
  cp "$J" "$T/n.json"
  has u3 "$("$P" line "$T/n.json" "$name" Dumpster 1 --status Known --source "made-up count" --cost-type general 2>&1)" "added to job-0001"
done

echo "== u4. A line in any unit the estimate prints"
"$P" line "$J" "the job" Permit "1 LS" --cost-type general "${A[@]}" >/dev/null 2>&1
"$P" set "$J" "the job" unit_cost '$450/LS' --line Permit "${A[@]}" >/dev/null 2>&1
has u4 "$("$P" estimate "$J")" '$450.00/LS'
has u4 "$("$P" estimate "$J" | grep '^  General conditions ')" '$450.00'
"$P" line "$J" "the job" "Crane and operator" "8 hr" --cost-type subcontract "${A[@]}" >/dev/null 2>&1
"$P" set "$J" "the job" unit_cost 60 --line "Crane and operator" "${A[@]}" >/dev/null 2>&1
"$P" line "$J" "the job" "Floor protection" "2 sheets" --cost-type general "${A[@]}" >/dev/null 2>&1
"$P" set "$J" "the job" unit_cost 31 --line "Floor protection" "${A[@]}" >/dev/null 2>&1
E="$("$P" estimate "$J")"
has u4 "$(grep -E '^  Job cost ' <<<"$E")" '$6,422.48'
for typed in "3 days" "2 wk" "1 month" "4 rolls" "6 boxes" "5 bags" "2 pails" "12 gal" "40 lb" "3 bundles" "2.5 M"; do
  cp "$J" "$T/u.json"
  OUT="$("$P" line "$T/u.json" "the job" Sundry "$typed" --cost-type general "${A[@]}" 2>&1)"
  has u4 "$OUT" "added to job-0001"
done
for typed in "3 furlongs" "5 m"; do
  cp "$J" "$T/u.json"
  OUT="$("$P" line "$T/u.json" "the job" Sundry "$typed" --cost-type general "${A[@]}" 2>&1)"
  has u4 "$OUT" "is not a measure"
  has u4 "$OUT" "LF, SF, SQ, CY, EA, LS, hr, day, wk, mo, sheet, roll, box, bag, pail, gal, lb, bundle, M"
done

echo "== u5. What is not a Labor line, and what is 0"
OUT="$("$P" labor "$J" "the job" off --line Permit 2>&1)"
has u5 "$OUT" "Permit is General conditions: only a Labor line is switched off"
"$P" line "$J" "the job" Shoring 0 --status Known --source "made-up count" --cost-type general >/dev/null
has u5 "$("$P" estimate "$J")" "with a quantity of 0"

if [ "$FAILS" -gt 0 ]; then echo "$FAILS FAILED"; exit 1; fi
echo "all passed"
