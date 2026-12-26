#!/usr/bin/env bash
# The starter library of assemblies (library/sixteen-divisions.csv): 47 assemblies (call 196: Bought and set; call 402: the 2x6 partition; contract 410C: a ridge board, framed hips; contract 410D: the ceiling under a roof, the roof's edges) with a
# line in every one of the sixteen divisions, labor lines among them, and no price and
# no wage in it; fifty-six of its labor lines carry a production rate, Assumed, from a published guide (contract 464L). It is brought into an
# empty job, its assemblies are applied to a small made-up house, the takeoff comes out
# by division with no price on anything, and three prices are typed.
# Run from the repository root:  demos/library.sh
# The job and every price are made up (no real job data) and live in a temporary folder.
# Every step fails the script if the program does not say what the step expects. The
# figures are worked by hand in the comments and in STATUS.md ("A starter library").
set -euo pipefail
cd "$(dirname "$0")/.."
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
LIB="$PWD/library/sixteen-divisions.csv"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1" | head -1; }
says() { grep -qF -- "$2" <<<"$OUT" || { echo "FAIL: $1: not said: $2"; echo "$OUT"; exit 1; }; printf '    %s\n' "$2"; }

echo "== The library has no price in it =="
python3 - "$LIB" <<'PY'
import csv, re, sys
rows = list(csv.reader(open(sys.argv[1])))
head, lines = rows[0], rows[1:]
cost, division, ctype, made = head.index("Unit cost"), head.index("Division"), head.index("Cost type"), head.index("Made of the element's material")
# Call 196: a line made of the element's material has no price of its own (its price is the material's, or the item's) and, on a thing set
# down, takes its item's trade as its division. Only a line whose "Made of the element's material" cell is set is excused; every other line is checked.
own = [r for r in lines if not r[made]]
assert all(re.fullmatch(r"\$\?/[A-Za-z]+", r[cost]) for r in own), "a unit cost that is not $?/unit"
assert all(not r[cost] and not r[division] for r in lines if r[made]), "a line made of the material with a price or a division of its own"
assert not any(re.search(r"\$\s*\d", cell) for r in lines for cell in r), "a dollar figure in the library"
assert all(r[ctype] for r in lines) and all(r[division] for r in own), "a line with no cost type or no division"
labor = [r for r in lines if r[ctype] == "Labor"]
assert len(labor) == 61 and all(r[head.index("Ordered by")] == "hr" and ((r[head.index("Ordered at: how sure")], r[head.index("Ordered at: where from")]) == ("Unknown", "no production rate entered") if r[head.index("Ordered at")].startswith("unknown ") else r[head.index("Ordered at: how sure")] == "Assumed" and r[head.index("Ordered at: where from")].startswith("starter, to be confirmed: ")) for r in labor), "a labor line not in hours, or with a production rate that does not say where it came from"
assert sum(r[head.index("Ordered at")].startswith("unknown ") for r in labor) == 5, "not five labor lines with no production rate"
print("    %d labor lines, each in hours with no wage: 56 at a published guide's production rate, Assumed, and 5 with none" % len(labor))
print("    %d assemblies, %d lines, a line in each of divisions %s; every unit cost is $?, and no dollar figure is in the file"
      % (len({r[0] for r in lines}), len(lines), ", ".join(str(d) for d in sorted({int(r[division]) for r in own}))))
assert sorted({int(r[division]) for r in own}) == list(range(1, 17)) and len({r[0] for r in lines}) == 47 and len(lines) == 298
PY

echo
echo "== The house: 24 ft by 16 ft, 9 ft walls, a partition, a door, a window, a floor, two rooms, a hip roof, a duct, a cable =="
"$P" new "$J" "From the library (not a real job)"
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
FT="$(made "$("$P" type "$J" floor "slab 4 in" --thickness "4 in" "${K[@]}")")"
DT="$(made "$("$P" type "$J" door "door 3 ft" --width "3 ft" --height "7 ft" "${K[@]}")")"
NT="$(made "$("$P" type "$J" window "window 3 ft" --width "3 ft" --height "5 ft" "${K[@]}")")"
UT="$(made "$("$P" type "$J" duct "8 in round" --round "8 in" "${K[@]}")")"
CT="$(made "$("$P" type "$J" cable "12-2" --round "0.5 in" "${K[@]}")")"
read -r SOUTH EAST NORTH WEST <<<"$("$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
PART="$("$P" wall "$J" "$S" "$WT" --points "12,0 12,16" --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | head -1)"
DOOR="$(made "$("$P" door "$J" "$SOUTH" "$DT" --offset "6 ft" --sill "0 ft" "${K[@]}")")"
WIN="$(made "$("$P" window "$J" "$SOUTH" "$NT" --offset "18 ft" --sill "2.5 ft" "${K[@]}")")"
FLOOR="$(made "$("$P" floor "$J" "$S" "$FT" --walls "${K[@]}")")"
KITCHEN="$(made "$("$P" room "$J" "$S" "Kitchen" --at "6,8" "${K[@]}")")"
BATH="$(made "$("$P" room "$J" "$S" "Bath" --at "18,8" "${K[@]}")")"
"$P" roof "$J" "Main roof" --points "0,0 24,0 24,16 0,16" --pitch 8:12 --eave-height "9 ft" "${K[@]}" >/dev/null
AIR="$(made "$("$P" system "$J" "Supply air" "Supply Air")")"
POWER="$(made "$("$P" system "$J" "Power" "Power")")"
DUCT="$("$P" run "$J" "$S" duct "$UT" --points "2,2 10,2" --height "8 ft" --system "$AIR" "${K[@]}" | grep -oE 'duct-[0-9]+' | head -1)"
CABLE="$("$P" run "$J" "$S" cable "$CT" --points "14,2 22,2" --height "8.5 ft" --system "$POWER" "${K[@]}" | grep -oE 'cable-[0-9]+' | head -1)"
"$P" check "$J"
ALL="$("$P" show "$J")"
of() { grep -oE "$1-[0-9]+" <<<"$ALL" | sort -u; }

echo
echo "== The library comes in: 47 assemblies, none refused =="
OUT="$("$P" import assemblies "$J" "$LIB")"; echo "$OUT" | grep -E "rows|set:|same|not used" | sed 's/^/  /'
says "all of them" "set: 47"
says "none refused" "not used: 0"

echo
echo "== Each thing given its assembly =="
apply() { "$P" apply "$J" "$1" "$2" --source "the starter library" >/dev/null || { echo "FAIL: $2 was not taken by $1"; exit 1; }; }
for w in "$SOUTH" "$EAST" "$WEST"; do apply "$w" "Exterior wall, 2x6, lap siding"; done
apply "$NORTH" "Exterior wall, 2x6, lap siding over a stone wainscot"
apply "$PART" "Interior partition, 2x4"
apply "$FLOOR" "Slab on grade, 4 in"
apply "$KITCHEN" "Kitchen"; apply "$BATH" "Bath, tile floor"
for p in $(of plane); do apply "$p" "Asphalt shingle roof"; done
for r in $(of ridge); do apply "$r" "Ridge, steel beam and cap"; done
for h in $(of hip); do apply "$h" "Hip cap"; done
for e in $(of eave); do apply "$e" "Gutter"; done
apply "$WIN" "Window"; apply "$DOOR" "Entry door"; apply "$DUCT" "Duct run"; apply "$CABLE" "Cable run"
apply "$(grep -oE 'job-[0-9]+' <<<"$ALL" | head -1)" "General conditions"
"$P" check "$J"

echo
echo "== The takeoff, with no price on anything =="
OUT="$("$P" estimate "$J" | tr -s ' ')"
# The south wall's outside face runs to the outside corners (call 464): 24 + 0.5 = 24.5 ft by 9 is 220.5 SF; less
# the door, 21, and the window, 15: 184.5. With the starter's 10 % waste (Assumed, contract 452B2) 202.95 SF.
says "the south wall's siding" "Lap siding ~202.95 SF no price"
# Its sheathing over the whole outside face: 220.5 at 32 SF to the sheet is 6.890625, with the starter's 5 % waste 7.2352 (two places in a job with no price), worked exact on the line (contract 411D); the
# yard's sheet rounds up once, on the job's total.
says "its sheathing, its share of the sheets" "Wall sheathing ~7.24 sheet no price"
# The slab: 24.5 by 16.5 to the walls' outside faces is 404.25 SF (contract 452C; 384 to their center lines before it);
# at 81 SF to the cubic yard (27 CF at 4 in), 4.99. With its 5 % (NRMCA CIP 31, Assumed: contract 410C) 424.4625 SF,
# 5.2403 (4.9778 before), marked Assumed (~): it
# rests on the waste. Exact on the line since contract 410D (the yard's sheet buys 5, once); a job with no price prints
# it at two places.
says "the slab's concrete, its share of the yards" "Concrete, 4 in slab ~5.24 CY no price"
says "nothing comes to a figure" "Job cost none"
# Lines in every division but 13 and 14, which this house has nothing for.
for d in "1 General Requirements" "2 Site Construction" "3 Concrete" "4 Masonry" "5 Metals" "6 Wood and Plastics" "7 Thermal and Moisture Protection" "8 Doors and Windows" "9 Finishes" "10 Specialties" "11 Equipment" "12 Furnishings" "15 Mechanical" "16 Electrical"; do
  says "work in it and no price yet" " $d no figure"
done
says "no sauna" " 13 Special Construction none"
says "no elevator" " 14 Conveying Systems none"

echo
echo "== Three prices typed: the estimate reads by division =="
"$P" set "$J" "$SOUTH" unit_cost '$9.50/SF' --line "Lap siding" --status Known --source "made-up price" >/dev/null
"$P" set "$J" "$FLOOR" unit_cost '$165/CY' --line "Concrete, 4 in slab" --status Known --source "made-up price" >/dev/null
"$P" set "$J" "$(grep -oE 'job-[0-9]+' <<<"$ALL" | head -1)" unit_cost '$1,200' --line "Building permit" --status Known --source "made-up price" >/dev/null
OUT="$("$P" estimate "$J" | tr -s ' ')"
# 202.95 SF at $9.50 is $1,928.03 (184.5 SF, $1,752.75, before contract 452B2); 5.2403 CY at $165 is $864.65 (4.9778 CY, $821.34, before contract 452C); the
# permit is $1,200.00.
says "the siding" "Lap siding ~202.95 SF \$9.50/SF ~\$1,928.03"
says "the concrete" "Concrete, 4 in slab ~5.2403 CY \$165.00/CY ~\$864.65"
# Each division has its figure and is flagged (~): it still leaves lines out, and names them.
says "Division 1" " 1 General Requirements ~\$1,200.00 1 line"
says "what Division 1 leaves out" "? left out: job-0001: \"Dumpsters\": the line has no price (no price entered)"
says "Division 3" " 3 Concrete ~\$864.65 1 line"
# The siding's price typed on the south wall is the material's (call 392), so the other three walls' siding follows:
# east and west 16.5 by 9 = 148.5 SF each, x 1.10 = 163.35 SF, $1,551.83 ($1,410.75 before the waste); north 24.5 by 9 = 220.5 less the 3 ft wainscot, 73.5: 147 SF,
# x 1.10 = 161.70 SF, $1,536.15 ($1,396.50). Division 7: 1,928.03 + 2 x 1,551.83 + 1,536.15 = 6,567.84, 4 lines (5,970.75).
says "Division 7" " 7 Thermal and Moisture Protection ~\$6,567.84 4 lines"
# 1,200.00 + 864.65 + 6,567.84 = 8,632.49 (8,035.40).
says "the job cost" "Job cost ~\$8,632.49 6 lines"

echo
echo "== Labor: the partition's framing at the starter's production rate, then as typed =="
# 144 SF of face at the starter's 30 SF/hr is 4.8 hr, and no price (contract 464L; until then no hours either).
says "its hours at the starter's rate, no price" "Frame the partition ~4.8000 hr no price"
"$P" set "$J" "$PART" order unknown --line "Frame the partition" --status Unknown --source "not timed yet" >/dev/null
OUT="$("$P" estimate "$J" | tr -s ' ')"
says "no rate, no hours, no price" "Frame the partition no figure no price"
"$P" set "$J" "$PART" order "30 SF/hr" --line "Frame the partition" --status Assumed --source "made-up crew" >/dev/null
"$P" set "$J" "$PART" unit_cost '$60/hr' --line "Frame the partition" --status Assumed --source "made-up wage" >/dev/null
OUT="$("$P" estimate "$J" | tr -s ' ')"
# The partition is 16 ft by 9 ft: 144 SF of face. At 30 SF/hr, 4.8 hr; at $60.00, $288.00.
says "its hours and what they come to" "Frame the partition ~4.8000 hr ~\$60.00/hr ~\$288.00"
# 8,632.49 + 288.00 = 8,920.49 (8,323.40 before the waste; call 392: the siding on four walls).
says "the job cost with it" "Job cost ~\$8,920.49 7 lines"

echo
echo "== The house is dressed from the same lines =="
OUT="$("$P" finishes "$J")"
says "the south wall" "($SOUTH): lap siding, on its south face (the line \"Lap siding\")"
says "the north wall" "($NORTH): lap siding, on its north face (the line \"Lap siding\"); stone veneer wainscot to 3' 0\" (the line \"Stone veneer wainscot, 3 ft\")"
says "the partition" "($PART): a partition: both its faces are inside"
says "a roof plane" "asphalt shingles (the line \"Asphalt shingles\")"
says "an eave" "a gutter (the line \"Gutter\")"
echo "  PASS: the starter library came into an empty job with no price in it, its assemblies gave a small house its takeoff in fourteen of the sixteen divisions, three typed prices came out by division to the figures worked by hand, and the house is dressed from the same lines"
