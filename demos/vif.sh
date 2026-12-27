#!/usr/bin/env bash
# The verify-in-field list, at the command line: each question the job still asks of
# the building, what to measure or check to settle it, and the dollars riding on it,
# largest first. Then the measurements of the field demonstration, and the list after.
# Run from the repository root:  demos/vif.sh
# The job is made up (no real job data) and lives in a temporary folder. Every step fails
# the script if the program does not do what the step says. The figures expected are
# worked by hand in STATUS.md ("The verify-in-field list") and in the comments here.
set -euo pipefail
cd "$(dirname "$0")/.."
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/job.json"
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
not_said() { ! grep -qF -- "$2" "$1" || { echo "FAIL: it says: $2"; cat "$1"; exit 1; }; }
row() { grep -nF -- "$2" "$1" | head -1 | cut -d: -f1; }   # which line of the list a row is on
name() { "$P" show "$J" | sed -n "s/^ *$1  \(.*\)  \[.*/\1/p" | head -1; }   # what the job calls a thing

echo "== The job, as a tracing leaves it =="
eval "$(demos/field-job.sh "$J")"
"$P" vif "$J" > "$T/vif.txt"
# The south wall is 24.5 ft at its outside face (call 511) by 9 ft, 220.50 SF at $2.40: $529.20, flagged. Its height is
# worked from the ground level's floor and the upper level's floor: $529.20 rides on
# each. Nothing is priced on the duct or the pipes. In all, one line, counted once.
says "$T/vif.txt" "VIF list (verify in field): 5 items, ~\$529.20 cost impact on 1 line item, each counted once."
says "$T/vif.txt" "  ground [$GROUND] (level): ~\$529.20, 1 line"
says "$T/vif.txt" "  upper [$UPPER] (level): with ground (~\$529.20, 1 line)"
says "$T/vif.txt" "      measure: ~elevation, ~level height"
says "$T/vif.txt" "  $(name "$DUCT") [$DUCT] and $(name "$PIPE_A") [$PIPE_A] overlap 2 in, on ground"
says "$T/vif.txt" "  $(name "$DUCT") [$DUCT] and $(name "$PIPE_B") [$PIPE_B] overlap 5 in, on ground"
says "$T/vif.txt" "  $(name "$DUCT") [$DUCT] (duct), on ground: no cost impact"
says "$T/vif.txt" "      check: ~type, ~line on the plan; measure: ~height above its level"
# Largest first; ties in the job's order; no dollars after, clashes before things.
a="$(row "$T/vif.txt" "  ground [$GROUND] (level)")"; b="$(row "$T/vif.txt" "  upper [$UPPER] (level)")"
c="$(row "$T/vif.txt" "[$PIPE_A] overlap")"; d="$(row "$T/vif.txt" "[$PIPE_B] overlap")"
e="$(row "$T/vif.txt" "[$DUCT] (duct)")"
[ "$a" -lt "$b" ] && [ "$b" -lt "$c" ] && [ "$c" -lt "$d" ] && [ "$d" -lt "$e" ] || { echo "FAIL: the list is not in order: $a $b $c $d $e"; cat "$T/vif.txt"; exit 1; }
echo "    in order: the two levels, the two clashes, the duct"
# What is Known asks nothing.
not_said "$T/vif.txt" "[$WALL] (wall)"
not_said "$T/vif.txt" "[$PIPE_A] (pipe)"

echo
echo "== The ground level measured: its floor, and floor to floor =="
"$P" measure "$J" "$GROUND" elevation same --source "JM on site" >/dev/null
"$P" measure "$J" "$GROUND" "level height" "8'10\"1/2" --source "JM with the laser" >/dev/null
"$P" vif "$J" > "$T/vif.txt"
# The ground level is off the list. The wall is 217.4375 SF, $521.85, and Known: the upper
# level still has its own floor-to-floor to verify, and no dollars ride on that.
says "$T/vif.txt" "VIF list (verify in field): 4 items, no cost impact yet: nothing on it is priced."
not_said "$T/vif.txt" "[$GROUND] (level)"
says "$T/vif.txt" "  upper [$UPPER] (level): no cost impact"
says "$T/vif.txt" "      measure: ~level height"

echo
echo "== The duct measured: its line, its type, its underside =="
"$P" measure "$J" "$DUCT" "line on the plan" same --source "JM on site" >/dev/null
"$P" measure "$J" "$DUCT" type same --source "JM on site" >/dev/null
"$P" measure "$J" "$DUCT" "height above its level" "7'10\"3/4" --to bottom --source "JM with the laser" >/dev/null
"$P" vif "$J" > "$T/vif.txt"; "$P" clashes "$J" > "$T/clashes.txt"
# Pipe A is clear. Pipe B in the duct is a finding: it is on the clash list, and a
# finding is not a question.
says "$T/vif.txt" "VIF list (verify in field): 1 item, no cost impact yet: nothing on it is priced."
says "$T/vif.txt" "  upper [$UPPER] (level): no cost impact"
# Until call 462 (loop 5) the list said nothing of it. It is still no question: it is said
# under the head as a finding, and nowhere else on the list.
says "$T/vif.txt" "Hard clashes, all of it Known: 1. No cost impact: nothing on them is priced."
sed '/^Hard clashes, all of it Known/,/no cost impact$/d' "$T/vif.txt" > "$T/asked.txt"
not_said "$T/asked.txt" "in the same space"; not_said "$T/asked.txt" "overlap"
says "$T/clashes.txt" "Hard clashes: 1 (1 Known)"

echo
echo "== The upper level's floor-to-floor looked at: nothing left =="
"$P" measure "$J" "$UPPER" "level height" same --source "JM on site" >/dev/null
"$P" vif "$J" > "$T/vif.txt"
says "$T/vif.txt" "VIF list (verify in field): nothing. Every value that can be measured is Known, and no clash is left to verify."

echo
echo "PASS: the verify-in-field list"
