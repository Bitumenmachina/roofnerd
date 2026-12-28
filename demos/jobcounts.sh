#!/usr/bin/env bash
# The job's counts are the job's (call 473 point 5, contract 473O). Every figure is worked by hand in demos/jobcounts.md.
# Run from the repository root:  demos/jobcounts.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source "made-up sketch")
J="$T/counts.json"
FAILED=0
counts() { "$P" show "$J" | awk '/^  in the building: / {sub(/^ *in the building: /,""); gsub(/[^0-9 ]/,""); b=$1" "$2" "$3} /^  in the catalog: / {sub(/^ *in the catalog: /,""); gsub(/[^0-9 ]/,""); c=$1" "$2" "$3} END {print b" | "c}'; }
check() { # check <step> <what the job and the tables should be>
  local got; got="$(counts)"
  if [ "$got" = "$2" ]; then echo "PASS $1: job | tables = $got"; else echo "FAIL $1: job | tables = $got, by hand $2"; FAILED=1; fi
}
first() { grep -oE "$1-[0-9]+" <<<"$("$P" show "$J")" | head -1; }

"$P" new "$J" "Counts (not a real job)" >/dev/null
"$P" import items "$J" starter >/dev/null
"$P" import assemblies "$J" starter >/dev/null
# Since call 511 (contract 488F2a point 7) a count is of the rows of its list, where an item's three sizes from one place are one row
# (call 505): 51 of the starter's 57 items say one for three, 102 fewer; and a thing set down from an item does not say its size again.
check s1 "0 0 0 | 178 92 179"
"$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${A[@]}" >/dev/null
L="$(first level)"
check s2 "0 2 0 | 178 92 179"
TY="$("$P" type "$J" wall "Wall 6 in" --thickness "6 in" "${A[@]}" | grep -oE 'type-[0-9]+' | head -1)"
check s3 "0 2 0 | 178 93 179"
"$P" wall "$J" "$L" "$TY" --points "0,0 20,0" --height "8 ft" "${A[@]}" >/dev/null
W="$(first wall)"
# Since call 464 a wall says seven face figures more (outside and inside length, area and net area, and both faces'
# net area), all Assumed here: the job's Assumed is 7 more from s4 on, 11 before it.
check s4 "1 18 0 | 178 92 179"
"$P" place "$J" "$L" Refrigerator --at "5,3" "${A[@]}" >/dev/null
X="$(first equipment)"
check s5 "5 25 2 | 175 91 177"
printf '%s\n' "$(head -1 library/items.csv)" '"Made-up bench",12 Furnishings,furnishing,table,48 in,Assumed,made up,18 in,Assumed,made up,18 in,Assumed,made up,,Unknown,not chosen,,Unknown,not chosen,,Unknown,not said,,,Unknown,not said' > "$T/bench.csv"
"$P" import items "$J" "$T/bench.csv" >/dev/null
check s6 "5 25 2 | 178 92 179"
"$P" remove "$J" "$X" >/dev/null
check s7 "1 18 0 | 181 93 181"
"$P" line "$J" "$W" "Blocking" net_area --cost-type material >/dev/null
check s8 "1 19 5 | 181 93 181"
"$P" set "$J" "$W" made_of "Gravel base, 4 in" --line "Blocking" >/dev/null
check s9 "4 20 5 | 180 93 180"
# The total line is the two added.
SUM="$(counts | awk '{printf "%d Known, %d Assumed, %d Unknown", $1+$5, $2+$6, $3+$7}')"
grep -qxF "$SUM" <<<"$("$P" show "$J")" && echo "PASS s10: the total is $SUM" || { echo "FAIL s10: no total line $SUM"; FAILED=1; }
[ "$FAILED" = 0 ] && echo "jobcounts: all pass" || { echo "jobcounts: FAILED"; exit 1; }
