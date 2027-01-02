#!/usr/bin/env bash
# What the field writes on its sheet (call 461 point 4; demos/fieldnotes.md has the figures worked by hand): eight rows filled, five
# that read, two that say it is not as drawn, one that cannot be read. The five are taken, the two are kept as the field's notes with
# the value still Assumed, the one is named, and the price moves by the five only: $1,243.88 to $1,422.96.
# Run from the repository root:  demos/fieldnotes.sh
# Every step fails the script if the program does not say what the step expects.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/job.json"
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
not_said() { ! grep -qF -- "$2" "$1" || { echo "FAIL: it says: $2"; cat "$1"; exit 1; }; }
count_is() { local n; n="$(grep -oF -- "$2" "$1" | wc -l)"; [ "$n" = "$3" ] || { echo "FAIL: \"$2\" is there $n times, not $3"; exit 1; }; }
same_file() { cmp -s "$1" "$2" || { echo "FAIL: $3"; exit 1; }; }
K=(--status Known --source "made-up plan")
A=(--status Assumed --source "scaled off a made-up plan")
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1"; }
priced() { # <thing> <line> <measure> <how sure> <price>
  "$P" line "$J" "$1" "$2" "$3" --class material --status "$4" --source "walked it" >/dev/null
  "$P" set "$J" "$1" unit_cost "$5" --line "$2" "${K[@]}" >/dev/null
}
# fill <csv> <reference> <as found>
fill() { python3 -I - "$@" <<'PY'
import csv, sys
path, ref, found = sys.argv[1:4]
thing, value = ref.split(" ", 1)
ref = f"{int(thing.rsplit('-', 1)[1])} {value}"  # by the thing's number since call 464
rows = list(csv.reader(open(path, newline="", encoding="utf-8")))
hit = 0
for r in rows[1:]:
    if len(r) > 9 and r[9] == ref:
        r[6:9] = [found, "JM", "2026-12-25"]
        hit += 1
assert hit == 1, (ref, hit)
csv.writer(open(path, "w", newline="", encoding="utf-8"), lineterminator="\n").writerows(rows)
PY
}

echo "== 1. The job and its sheet: eight rows, \$1,243.88 =="
"$P" new "$J" "Field notes (not a real job)" >/dev/null
G="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
W="$("$P" wall "$J" "$G" "$WT" --points "0,0 24,0" --height "9 ft" "${K[@]}" | sed -En '1{s/^[^:]*: //; s/,.*//; p}')"
priced "$W" "Patch siding" "60 SF" Assumed '$3.00/SF'
priced "$W" "Corner trim" "24 LF" Assumed '$2.00/LF'
priced "$W" "Shutters" "4 EA" Assumed '$50.00/EA'
priced "$W" "Soffit repair" "40 SF" Assumed '$5.00/SF'
U="$(made "$("$P" place "$J" "$G" equipment "Heat pump" --at "30,8" --offset "0 ft" --size "3,3,2.5" "${A[@]}")")"
priced "$U" "Heat pump, set" "1 EA" Known '$400.00/EA'
"$P" set "$J" job-0001 overhead 10 "${K[@]}" >/dev/null
"$P" set "$J" job-0001 profit 10 "${K[@]}" >/dev/null
cp "$J" "$T/start.json"
"$P" estimate "$J" | tr -s ' ' > "$T/out.txt"
says "$T/out.txt" "PRICE ~\$1,243.88"
"$P" export field-sheet "$J" "$T/blank.csv" > "$T/out.txt"
says "$T/out.txt" "8 rows to measure"
says "$T/blank.csv" "write not as drawn and what is there"

echo
echo "== 2. Eight filled: five taken, two kept as notes, one named =="
cp "$T/blank.csv" "$T/visit.csv"
fill "$T/visit.csv" "$W \"Patch siding\" measured" "72 SF"
fill "$T/visit.csv" "$W \"Corner trim\" measured" "30 LF"
fill "$T/visit.csv" "$W \"Shutters\" measured" "6"
fill "$T/visit.csv" "$W \"Soffit repair\" measured" "about 40 SF"
fill "$T/visit.csv" "$U position" "same"
fill "$T/visit.csv" "$U height above its level" "same"
fill "$T/visit.csv" "$U what it is" "Different unit, 4 ton"
fill "$T/visit.csv" "$U size" "not as drawn, 24 x 30"
"$P" import field-sheet "$J" "$T/visit.csv" > "$T/reply.txt"
says "$T/reply.txt" "\"Shutters\" is 6 EA, measured"
says "$T/reply.txt" "($((10#${W##*-})) \"Soffit repair\" measured) not taken: \"about 40 SF\""
count_is "$T/reply.txt" "not taken: " 1
says "$T/reply.txt" "noted \"Different unit, 4 ton\""
says "$T/reply.txt" "noted \"not as drawn, 24 x 30\""
says "$T/reply.txt" "5 values were measured"
says "$T/reply.txt" "2 questions are left to verify in the field, with \$600.00 still riding on them"
tail -1 "$T/reply.txt" > "$T/last.txt"
says "$T/last.txt" "5 rows taken, 2 kept as notes, 1 not taken."

echo
echo "== 3. The price moves by the five only; the three stay Assumed =="
"$P" estimate "$J" | tr -s ' ' > "$T/out.txt"
says "$T/out.txt" "PRICE ~\$1,422.96"
says "$T/out.txt" "Soffit repair ~40.00 SF"
"$P" show "$J" | tr -s ' ' > "$T/show.txt"
says "$T/show.txt" "~ size 36 × 36 × 30 in"
says "$T/show.txt" "~ what it is Heat pump"
says "$J" 'walked it"'
says "$J" 'scaled off a made-up plan [the field says \"not as drawn, 24 x 30\" (JM, 2026-12-25, field sheet \"visit.csv\", row '
says "$J" 'measured in the field by JM on 2026-12-25: field sheet \"visit.csv\", row '

echo
echo "== 4. The list still asks, with the field's words beside it =="
"$P" vif "$J" > "$T/vif.txt"
says "$T/vif.txt" "~what it is, ~size"
says "$T/vif.txt" "On what it is, the field says \"Different unit, 4 ton\" (JM, 2026-12-25"
says "$T/vif.txt" "On its size, the field says \"not as drawn, 24 x 30\" (JM, 2026-12-25"
"$P" export vif "$J" "$T/vif.csv" >/dev/null
says "$T/vif.csv" "On its size, the field says"
"$P" export field-sheet "$J" "$T/next.csv" >/dev/null
says "$T/next.csv" "On its size, the field says"

echo
echo "== 5. The one row put right and the same sheet brought in again: 41 SF, \$1,429.01, no note twice =="
fill "$T/visit.csv" "$W \"Soffit repair\" measured" "41 SF"
"$P" import field-sheet "$J" "$T/visit.csv" > "$T/reply.txt"
not_said "$T/reply.txt" "not taken: "
says "$T/reply.txt" "6 rows taken, 2 kept as notes, 0 not taken."
"$P" estimate "$J" | tr -s ' ' > "$T/out.txt"
# "PRICE $1,429.01" before contract 482E: every row is measured, and the heat pump its $400.00 line is on is still where a plan was scaled.
says "$T/out.txt" "PRICE ~\$1,429.01"
count_is "$J" '[the field says \"not as drawn, 24 x 30\"' 1
"$P" measure "$J" "$U" size same --source "KT on site" >/dev/null
"$P" vif "$J" > "$T/vif.txt"
says "$T/vif.txt" "Different unit, 4 ton"
not_said "$T/vif.txt" "24 x 30"

echo
echo "== 6. A sheet of which no row reads brings nothing in =="
cp "$T/start.json" "$J"
cp "$T/blank.csv" "$T/bad.csv"
fill "$T/bad.csv" "$U height above its level" "9"
if "$P" import field-sheet "$J" "$T/bad.csv" > "$T/reply.txt" 2>&1; then echo "FAIL: accepted"; cat "$T/reply.txt"; exit 1; fi
says "$T/reply.txt" "has no unit"
says "$T/reply.txt" "nothing was brought in"
same_file "$J" "$T/start.json" "a refused sheet changed the job"
# Call 567: a figure is a reading. Two sizes where three are asked are not kept as words, and a row with no name is not taken.
cp "$T/blank.csv" "$T/bad.csv"
fill "$T/bad.csv" "$U size" "24 x 30"
if "$P" import field-sheet "$J" "$T/bad.csv" > "$T/reply.txt" 2>&1; then echo "FAIL: accepted"; cat "$T/reply.txt"; exit 1; fi
says "$T/reply.txt" "not taken: \"24 x 30\""
says "$T/reply.txt" "is not a size: write all three"
says "$T/reply.txt" "To keep the words as a note, write not as drawn before them"
same_file "$J" "$T/start.json" "a refused sheet changed the job"
echo "    the job is byte for byte what it was"

echo
echo "== 7. A sheet that reads whole says what it did =="
cp "$T/blank.csv" "$T/good.csv"
fill "$T/good.csv" "$W \"Patch siding\" measured" "72 SF"
"$P" import field-sheet "$J" "$T/good.csv" > "$T/reply.txt"
says "$T/reply.txt" "1 value was measured; 7 rows were blank and left alone; 2 questions are left"
not_said "$T/reply.txt" "not taken"
echo
echo "field notes: PASS"
