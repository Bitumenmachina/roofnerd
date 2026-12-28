#!/usr/bin/env bash
# The starter's rows a yard can quote, and a floor framed once (DECISIONS.md call 402, contract 402L; the job, the steps and
# the figures are in demos/starterrows.md, written before it was built). From an empty job, at the command line a person
# uses; every figure is made up.
# Run from the root:  demos/starterrows.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. On the starter as it was, r1, r2
# and r4 to r7 fail and r3 is refused.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
pass() { echo "PASS $1: $2"; }
fail() { echo "FAIL $1: $2"; FAILS=$((FAILS + 1)); }
check() { if [ "$2" = yes ]; then pass "$1" "$3"; else fail "$1" "$3"; fi; }
has() { grep -qF -- "$2" <<<"$1" && echo yes || echo no; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | sed -n 1p; }
# The first line of a text, cut short (never `head` under pipefail: call 382).
one() { local x="${1%%$'\n'*}"; echo "${x:0:170}"; }
A=(--status Assumed --source made-up)
# What one cost line of one thing orders, as the estimate sheet has it: `ordered <estimate> <path> <line>` gives "1.08 gal" or "11.00 EA".
ordered() { awk -v t="($2)" -v l="  $3 " '/^[^ ]/ {on=index($0, t) > 0; next} on && index($0, l) == 1 {print; exit}' <<<"$1" | sed "s/^  $3 *//" | grep -oE '[0-9,]+(\.[0-9]{2,4})? [A-Za-z]+' | sed -n 1p; }
# What one line orders as the thing's own figures have it, to four places (the sheet of a job with no price shows two):
# `to_order <path> <line>` gives "1.08 gal".
to_order() { "$P" show "$J" "$1" | grep -F "to order: $2 " | sed -n 1p | sed "s/.*to order: $2 *//" | grep -oE '^[0-9,]+\.[0-9]+ [A-Za-z]+'; }
# The lines of one thing on the estimate sheet, by name, parted by ";".
lines_of() { awk -v t="($2)" '/^[^ ]/ {on=index($0, t) > 0; next} on && /^  [^ ]/' <<<"$1" | sed -E 's/^  //; s/ {2,}.*//' | paste -sd';'; }
# A CSV file's rows, one a line, cells parted by "|".
rows() { python3 -I -c 'import csv,sys; [print("|".join(r)) for r in csv.reader(open(sys.argv[1]))]' "$1"; }

J="$T/job.json"
"$P" new "$J" "Starter rows (not a real job)" >/dev/null

# ---- r1. The starter comes in: 43 assemblies, the 2x6 partition after the 2x4, no Floor framing ----
echo "== r1"
IN="$("$P" import assemblies "$J" starter 2>&1)"
"$P" export assemblies "$J" "$T/lib.csv" >/dev/null 2>&1
LIB="$(rows "$T/lib.csv")"
ORDER="$(cut -d'|' -f1 <<<"$LIB" | uniq | grep -nE '^Interior partition, 2x(4|6)$' | tr '\n' ' ')"
FF="$(grep -cE '^Framed floor\|[^|]*\|[^|]*\|[^|]*\|[^|]*\|[^|]*\|[^|]*\|Floor framing\|' <<<"$LIB")"
FROWS="$(grep -E '^Framed floor\|' <<<"$LIB" | cut -d'|' -f8 | paste -sd';')"
check r1 "$([ "$(has "$IN" "set: 47")" = yes ] && [ "$(sed -E 's/:Interior partition, 2x[46]//g' <<<"$ORDER" | awk '{print ($2 == $1 + 1) ? "next" : "not"}')" = next ] && [ "$(grep -o 'Interior partition, 2x[46]' <<<"$ORDER" | paste -sd'/')" = "Interior partition, 2x4/Interior partition, 2x6" ] && [ "$FF" = 0 ] && echo yes || echo no)" "$(grep -oE 'set: [0-9]+' <<<"$IN") (by hand 47: 43, the ridge of wood and the framed hip of contract 410C, the ceiling under a roof and the roof's edges of contract 410D); the two partitions, in the order written out: ${ORDER% }; Framed floor's rows: $FROWS (by hand no Floor framing)"

# ---- The job, drawn as demos/starterrows.md has it ----
G="$(first "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${A[@]}")")"
U="$(first "$("$P" level "$J" upper --elevation "9 ft" --height "9 ft" "${A[@]}")")"
OT="$(first "$("$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"
WT="$(first "$("$P" type "$J" wall "Wet wall, 6 in" --thickness "6 in" "${A[@]}")")"
WALL="$(first "$("$P" wall "$J" "$G" "$OT" --points "0,0 30,0" --height "9 ft" "${A[@]}")")"
WINT="$(first "$("$P" type "$J" window "Window, 3 ft" --width "3 ft" --height "4 ft" "${A[@]}")")"
"$P" window "$J" "$WALL" "$WINT" --offset "12 ft" --sill "3 ft" "${A[@]}" >/dev/null
WET="$(first "$("$P" wall "$J" "$G" "$WT" --points "40,0 52,0" --height "9 ft" "${A[@]}")")"
FT="$(first "$("$P" type "$J" floor "Floor, 12 in" --thickness "12 in" "${A[@]}")")"
FLOOR="$(first "$("$P" floor "$J" "$U" "$FT" --points "0,10 20,10 20,26 0,26" "${A[@]}")")"
ST="$(first "$("$P" type "$J" floor "Slab, 4 in" --thickness "4 in" "${A[@]}")")"
SLAB="$(first "$("$P" floor "$J" "$G" "$ST" --points "100,50 160,50 160,110 100,110" "${A[@]}")")"
ROOF="$(first "$("$P" roof "$J" "Main roof" --points "100,0 160,0 160,40 100,40" --pitch 6:12 --eave-height "9 ft" "${A[@]}")")"
"$P" set "$J" "$ROOF" edge:2 gable "${A[@]}" >/dev/null
"$P" set "$J" "$ROOF" edge:4 gable "${A[@]}" >/dev/null
"$P" set "$J" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding" >/dev/null
WETSAID="$("$P" set "$J" "Wet wall, 6 in" priced_as "Interior partition, 2x6" 2>&1)"; WETRC=$?
"$P" set "$J" "Floor, 12 in" priced_as "Framed floor" >/dev/null
"$P" set "$J" "Slab, 4 in" priced_as "Slab on grade, 4 in" >/dev/null
"$P" apply "$J" "roof planes" "Asphalt shingle roof" >/dev/null
EST="$("$P" estimate "$J" 2>&1)"
PLANES="$(grep -oE '\(plane-[0-9]{4}\)' <<<"$EST" | tr -d '()' | sort -u | tr '\n' ' ')"
echo "drawn: wall $WALL, wet wall $WET, framed floor $FLOOR, slab $SLAB, roof $ROOF, its planes $PLANES"

# ---- r2. The framed floor, framed once ----
echo "== r2"
FL="$(lines_of "$EST" "$FLOOR")"
GOT="$(ordered "$EST" "$FLOOR" "Subfloor") / $(ordered "$EST" "$FLOOR" "Floor joists, 2x10 at 16 in") / $(ordered "$EST" "$FLOOR" "Rim joist, 2x10")"
check r2 "$([ "$FL" = "Subfloor;Floor joists, 2x10 at 16 in;Rim joist, 2x10;Frame the floor and lay the subfloor" ] && [ "$GOT" = "10.50 sheets / 16.00 EA / 40.00 LF" ] && echo yes || echo no)" "the floor's lines: $FL (by hand the four, no Floor framing); $GOT (by hand 320 / 32 = 10 sheets, 10.50 with 5 % waste (contract 452B2; 10.00 before it) / 16 EA / 40 LF)"

# ---- r3. The wet wall as a 2x6 partition ----
echo "== r3"
WL="$(lines_of "$EST" "$WET")"
GOT=""; for l in "Studs, 2x6 at 16 in" "Plates, 2x6" "Headers, two 2x10" "Rough sills, 2x6" "Gypsum board, both sides"; do GOT="$GOT$(ordered "$EST" "$WET" "$l");"; done
GOT="$GOT$(to_order "$WET" "Interior paint, both sides");"
MADE="$(awk -v t="($WET)" '/^[^ ]/ {on=index($0, t) > 0; next} on' <<<"$EST" | grep -oE 'made of "[^"]+"' | sort -u | paste -sd';')"
check r3 "$([ $WETRC = 0 ] && [ "$WL" = "Studs, 2x6 at 16 in;Plates, 2x6;Headers, two 2x10;Rough sills, 2x6;Gypsum board, both sides;Joint compound, both sides;Joint tape, both sides;Board screws, both sides;Primer, both sides, one coat;Interior paint, both sides;Frame the partition;Hang and finish the board;Paint the partition" ] && [ "$GOT" = "11.00 EA;3 pieces;0.00 LF;0.00 LF;7.42 sheets;1.08 gal;" ] && [ "$(has "$MADE" 'made of "Stud, 2x6"')" = yes ] && [ "$(has "$MADE" 'made of "Plate, 2x6"')" = yes ] && [ "$(has "$MADE" 'made of "Sill, 2x6"')" = yes ] && echo yes || echo no)" "exit $WETRC, $(one "$WETSAID"); its lines: $WL; ordered $GOT (by hand 11 EA; 3 pieces; 0 LF; 0 LF; 216 x 1.10 / 32 = 7.425 sheets, printed at two places 7.42, its share, contract 411D; 216 / 200 = 1.08 gal, its share, call 408); $MADE"

# ---- r4. The outside wall's paint in gallons and its weather barrier in rolls ----
echo "== r4"
GOT="$(to_order "$WALL" "Paint, inside face, two coats") / $(to_order "$WALL" "Weather barrier")"
check r4 "$([ "$GOT" = "1.29 gal / 0.3153 roll" ] && echo yes || echo no)" "the outside wall ($WALL): $GOT (by hand 258 / 200 = 1.29 gal; 258 / 900 = 0.2867 roll, 0.3153 with 10 % waste (contract 452B2): shares, call 408)"

# ---- r5. Each roof plane's underlayment in rolls ----
echo "== r5"
GOT=""; for pl in $PLANES; do GOT="$GOT$(to_order "$pl" "Underlayment");"; done
check r5 "$([ "$GOT" = "1.4758 rolls;1.4758 rolls;" ] && echo yes || echo no)" "the two planes: $GOT (by hand 1,341.6408 / 1000 = 1.3416 rolls each, 1.4758 with 10 % waste (contract 452B2))"

# ---- r6. The slab's vapor barrier in rolls ----
echo "== r6"
GOT="$(to_order "$SLAB" "Vapor barrier under the slab")"
check r6 "$([ "$GOT" = "1.2245 rolls" ] && echo yes || echo no)" "the slab ($SLAB): $GOT (by hand 3,600 / 2,940 = 1.2245 rolls)"

# ---- r7. Each coverage Assumed, from the maker's document ----
echo "== r7"
# The order cells of every row made of one material, each "by|at|whole|how sure|where from", the distinct ones.
orders() { awk -F'|' -v m="$1" '$28 == m {print $17 "|" $18 "|" $19 "|" $20 "|" $21}' <<<"$LIB" | sort -u; }
OK=yes; SAID=""
for want in "Paint|gal|200 SF/gal|no|Assumed|Benjamin Moore" "Weather barrier|roll|900 SF/roll|no|Assumed|DuPont" "Underlayment|roll|1000 SF/roll|no|Assumed|IKO" "Vapor barrier|roll|2940 SF/roll|no|Assumed|Stego Industries"; do
  IFS='|' read -r m by at whole how maker <<<"$want"
  O="$(orders "$m")"
  [ "$(grep -c . <<<"$O")" = 1 ] && [ "$(cut -d'|' -f1-4 <<<"$O")" = "$by|$at|$whole|$how" ] && [ "$(has "$(cut -d'|' -f5 <<<"$O")" "$maker")" = yes ] || OK=no
  SAID="$SAID $m: $(cut -c1-120 <<<"$O");"
done
check r7 "$OK" "$SAID"

# ---- r9. The finish trades' labor, and ceilings as rows (call 410 point 5 (b), contract 410B) ----
echo "== r9"
OK=yes; SAID=""
# Every row of one assembly as "line|cost type|quantity|waste|by|at|whole|how sure|where from|price|division|made of", in order.
of() { awk -F'|' -v a="$1" '$1 == a {print $8 "|" $9 "|" $10 "|" $14 "|" $17 "|" $18 "|" $19 "|" $20 "|" $21 "|" $22 "|" $27 "|" $28}' <<<"$LIB"; }
NROWS="$(( $(grep -c . <<<"$LIB") - 1 ))"
# 241 at contract 410B; 291 with contract 410C's fifty (demos/starterrows.md, round 3); 298 with contract 410D's seven (round 4).
[ "$NROWS" = 298 ] || OK=no
# One labor row of the rows given: line, quantity, production rate, division. Its rate is Assumed, from a page of a guide it
# names (contract 464L; until then "unknown SF/hr", Unknown, "no production rate entered").
labor_row() { [ "$(awk -F'|' -v l="$2" -v q="$3" -v at="$4" -v d="$5" '$1 == l && $2 == "Labor" && $3 == q && $4 == "" && $5 == "hr" && $6 == at && $7 == "no" && $8 == "Assumed" && index($9, "starter, to be confirmed: ") == 1 && index($9, ", p. ") && $10 == "$?/hr" && $11 == d && $12 == ""' <<<"$1" | grep -c .)" = 1 ]; }
# Since call 464 the board's and the paint's labor is measured on the faces, as their materials are; insulation stays on net_area.
for a in "Exterior wall, 2x6, lap siding" "Exterior wall, 2x6, lap siding over a stone wainscot" "Exterior wall, 2x6, brick veneer" "Exterior wall, 2x6, stucco"; do
  R="$(of "$a")"
  [ "$(grep -c '^Gypsum board, inside face|Material|inside_net_area|10|sheet|32 SF/sheet|no|Known|' <<<"$R")" = 1 ] || OK=no
  [ "$(grep -c '^Gypsum board, hung and finished|' <<<"$R")" = 0 ] || OK=no
  labor_row "$R" "Insulate the wall" net_area "83 SF/hr" 7 && labor_row "$R" "Hang and finish the board" inside_net_area "21 SF/hr" 9 && labor_row "$R" "Paint the inside face" inside_net_area "67 SF/hr" 9 || OK=no
done
for a in "Interior partition, 2x4" "Interior partition, 2x6"; do
  R="$(of "$a")"
  labor_row "$R" "Hang and finish the board" both_faces_net_area "21 SF/hr" 9 && labor_row "$R" "Paint the partition" both_faces_net_area "67 SF/hr" 9 || OK=no
done
CEIL=0
for a in "Room, hardwood floor" "Bath, tile floor" "Kitchen" "Laundry or utility room"; do
  R="$(of "$a")"
  [ "$(grep -c '^Ceiling, gypsum board and paint|' <<<"$R")" = 0 ] || OK=no
  B="$(grep '^Ceiling board|' <<<"$R")"; PN="$(grep '^Ceiling paint, two coats|' <<<"$R")"
  [ "$(cut -d'|' -f1-8 <<<"$B")|$(cut -d'|' -f10- <<<"$B")" = 'Ceiling board|Material|floor_area|10|sheet|32 SF/sheet|no|Known|$?/sheet|9|Gypsum board' ] || OK=no
  [ "$(cut -d'|' -f1-8 <<<"$PN")|$(cut -d'|' -f10- <<<"$PN")" = 'Ceiling paint, two coats|Material|floor_area||gal|200 SF/gal|no|Assumed|$?/gal|9|Paint' ] || OK=no
  # The ceiling's paint is ordered at the walls' coverage, from the same sheet (r7 holds one order for Paint).
  [ "$(has "$(cut -d'|' -f9 <<<"$PN")" "Benjamin Moore")" = yes ] || OK=no
  labor_row "$R" "Hang and finish the ceiling" floor_area "16 SF/hr" 9 && labor_row "$R" "Paint the ceiling" floor_area "67 SF/hr" 9 || OK=no
  FD="$(grep -E '^(Hardwood|Tile) flooring\|Material\|' <<<"$R" | cut -d'|' -f11)"
  case "$a" in "Room, hardwood floor"|Kitchen) LAY="31 SF/hr" ;; *) LAY="6 SF/hr" ;; esac
  [ -n "$FD" ] && labor_row "$R" "Lay the flooring" floor_area "$LAY" "$FD" || OK=no
  CEIL=$((CEIL + $(grep -c '^Ceiling board|' <<<"$R")))
  SAID="$SAID $a: $(cut -d'|' -f1 <<<"$R" | paste -sd',');"
done
[ "$CEIL" = 4 ] && [ "$(grep -c '^Ceiling, gypsum board and paint|' <<<"$LIB")" = 0 ] || OK=no
[ "$(grep -cxF 'Set the cabinets and tops|Labor|1||hr|unknown hr/EA|no|Unknown|no production rate entered|$?/hr|6|' <<<"$(of Kitchen)")" = 1 ] || OK=no
check r9 "$OK" "$NROWS rows (by hand 208 + 33 + 50 + 7 = 298); the four outside walls' board \"Gypsum board, inside face\" and three labor rows each, the four outside walls' on inside_net_area, the two partitions' two on both_faces_net_area; ceilings in $CEIL rooms (by hand 4) as four rows;$SAID"

# ---- r10. The roof's members, waste, and what a finisher buys beside the board (call 410 point 5 (c), contract 410C) ----
echo "== r10"
OK=yes; SAID=""
# The new assemblies, row by row.
RB="$(of "Ridge, board and cap")"; HR="$(of "Hip, rafter and cap")"
[ "$(cut -d'|' -f1-3,10- <<<"$RB" | paste -sd';')" = 'Ridge board, 2x10|Material|true_length|$?/LF|6|Ridge board, 2x10;Ridge cap and vent|Material|true_length|$?/LF|7|' ] || OK=no
[ "$(cut -d'|' -f1-3,10- <<<"$HR" | paste -sd';')" = 'Hip rafter, 2x10|Material|true_length|$?/LF|6|Hip rafter, 2x10;Hip cap|Material|true_length|$?/LF|7|' ] || OK=no
[ "$(grep -c '^Ridge, board and cap|Ridge|' <<<"$LIB")" = 2 ] && [ "$(grep -c '^Hip, rafter and cap|Hip|' <<<"$LIB")" = 2 ] || OK=no
# The steel ridge and the plain hip cap stay.
[ "$(of "Ridge, steel beam and cap" | cut -d'|' -f1 | paste -sd';')" = "Steel ridge beam;Ridge cap and vent" ] && [ "$(of "Hip cap" | cut -d'|' -f1)" = "Hip cap" ] || OK=no
# Waste: "line|waste|where from begins".
waste() { awk -F'|' -v a="$1" -v l="$2" '$1 == a && $8 == l {print $14 "|" $15 "|" substr($16, 1, 40)}' <<<"$LIB"; }
for w in "Room, hardwood floor|Hardwood flooring|5|Assumed|AHF (Bruce), solid strip installation in" "Kitchen|Hardwood flooring|5|Assumed|AHF (Bruce), solid strip installation in" "Bath, tile floor|Tile flooring|10|Assumed|10 % for cuts: a tile maker's guidance r" "Laundry or utility room|Tile flooring|10|Assumed|10 % for cuts: a tile maker's guidance r" "Slab on grade, 4 in|Concrete, 4 in slab|5|Assumed|NRMCA CIP 31: order 4% to 10% over the p"; do
  IFS='|' read -r a l rest <<<"$w"
  [ "$(waste "$a" "$l")" = "$rest" ] || OK=no
done
grep -q 'search extract, not opened' <<<"$(awk -F'|' '$8 == "Tile flooring" {print $16}' <<<"$LIB")" || OK=no
# Beside every board row, the finisher's three; before every paint row, the primer: "line|type|quantity|by|at|whole|how sure|division|made of".
fin() { awk -F'|' -v a="$1" '$1 == a && ($28 == "Joint compound" || $28 == "Joint tape" || $28 == "Board screws" || $28 == "Primer" || $28 == "Thinset mortar" || $28 == "Grout" || $28 == "Underlayment paper") {print $8 "|" $9 "|" $10 "|" $17 "|" $18 "|" $19 "|" $20 "|" $27 "|" $28}' <<<"$LIB" | paste -sd';'; }
# Compound by the pail and tape by the roll since contract 411D (call 429): the maker's rate over the package.
four() { echo "Joint compound$2|Material|$1|pail|0.002088889 pail/SF|no|Assumed|9|Joint compound;Joint tape$2|Material|$1|roll|0.00148 roll/SF|no|Assumed|9|Joint tape;Board screws$2|Material|$1|lb|0.0027 lb/SF|no|Assumed|9|Board screws;Primer, ${2:+both sides, }one coat|Material|$1|gal|350 SF/gal|no|Assumed|9|Primer"; }
for a in "Exterior wall, 2x6, lap siding" "Exterior wall, 2x6, lap siding over a stone wainscot" "Exterior wall, 2x6, brick veneer" "Exterior wall, 2x6, stucco"; do
  [ "$(fin "$a")" = "$(four inside_net_area "")" ] || OK=no
done
for a in "Interior partition, 2x4" "Interior partition, 2x6"; do [ "$(fin "$a")" = "$(four both_faces_net_area ", both sides")" ] || OK=no; done
TILE="Thinset mortar|Material|floor_area|bag|85 SF/bag|no|Assumed|9|Thinset mortar;Grout|Material|floor_area|bag|177 SF/bag|no|Assumed|9|Grout"
PAPER="Underlayment paper|Material|floor_area|roll|500 SF/roll|no|Assumed|9|Underlayment paper"
for a in "Room, hardwood floor" "Kitchen"; do [ "$(fin "$a")" = "$PAPER;$(four floor_area "")" ] || OK=no; done
for a in "Bath, tile floor" "Laundry or utility room"; do [ "$(fin "$a")" = "$TILE;$(four floor_area "")" ] || OK=no; done
# In order: the three after the board row, the primer just before the paint row.
WALLROWS="$(of "Exterior wall, 2x6, stucco" | cut -d'|' -f1 | paste -sd';')"
grep -qF "Gypsum board, inside face;Joint compound;Joint tape;Board screws;Primer, one coat;Paint, inside face, two coats" <<<"$WALLROWS" || OK=no
# Each source names its maker's page.
for m in "Joint compound|USG" "Joint tape|USG" "Board screws|USG" "Primer|Benjamin Moore, Ultra Spec 500 Interior Latex Primer N534" "Thinset mortar|Custom Building Products" "Grout|Custom Building Products"; do
  [ "$(has "$(awk -F'|' -v x="${m%%|*}" '$28 == x {print $21}' <<<"$LIB" | sort -u)" "${m#*|}")" = yes ] || OK=no
done
# What this job orders.
GOT="$(to_order "$WALL" "Joint compound");$(to_order "$WALL" "Joint tape");$(to_order "$WALL" "Board screws");$(to_order "$WALL" "Primer, one coat");$(to_order "$WET" "Joint compound, both sides");$(to_order "$WET" "Joint tape, both sides");$(to_order "$WET" "Board screws, both sides");$(to_order "$WET" "Primer, both sides, one coat");$(to_order "$SLAB" "Concrete, 4 in slab")"
[ "$GOT" = "0.5389 pail;0.3818 roll;0.6966 lb;0.7371 gal;0.4512 pail;0.3197 roll;0.5832 lb;0.6171 gal;46.6667 CY" ] || OK=no
check r10 "$OK" "ordered: $GOT (by hand the outside wall 258 SF: 258 x 0.002088889 = 0.5389 pail, 258 x 0.00148 = 0.3818 roll, 0.6966 lb, 0.7371 gal; the wet wall 216 SF: 0.4512 pail, 0.3197 roll, 0.5832 lb, 0.6171 gal; the slab 3,780 / 81 = 46.6667 CY, exact on the line since contract 410D); the ridge's rows: $(cut -d'|' -f1 <<<"$RB" | paste -sd','); the hip's: $(cut -d'|' -f1 <<<"$HR" | paste -sd','); the stucco wall's rows: $(cut -c1-200 <<<"$WALLROWS")"

# ---- r11. The ceiling under a roof, the roof's edges, the slab's yards and a plane's sheathing (contract 410D) ----
echo "== r11"
OK=yes
# The new assemblies' rows by their cells: "line|cost type|quantity|waste|by|at|whole|how sure|where from|price|division|made of".
CU="$(of "Ceiling under a roof")"; RE="$(of "Roof edges and flashing")"
CUW='Ceiling joists, 2x8 at 16 in|Material|joists|||||||$?/EA|6|Joist, 2x8
Attic insulation, blown, R-49|Material|plan_area||bag|39.9 SF/bag|no|Assumed|Owens Corning, AttiCat PINK Blown-In Insulation product page, its coverage chart at R-49: 25 bags to 1,000 SF, 17 in settled, 39.9 SF the most one bag covers; the product bought decides|$?/bag|7|Attic insulation, blown
Frame the ceiling|Labor|plan_area||hr|40 SF/hr|no|Assumed|starter, to be confirmed: US Army FM 5-412, Project Management (1994), table 9-1, p. 9-3: ceiling joists 25 man-hours to 1,000 bd ft, a 2x8 at 16 in being 1 bd ft/SF|$?/hr|6|
Blow the attic|Labor|plan_area||hr|62 SF/hr|no|Assumed|starter, to be confirmed: US Army FM 5-412, Project Management (1994), table 9-3, p. 9-4: loose rock wool 16 man-hours to 1,000 SF|$?/hr|7|'
[ "$CU" = "$CUW" ] || OK=no
# The drip edge and the ice barrier as the whole shingle roof has them, cell for cell after the assembly's own cells.
cells() { awk -F'|' -v a="$1" -v l="$2" '$1 == a && $8 == l {for (i = 8; i <= NF; i++) printf "%s|", $i; print ""}' <<<"$LIB"; }
for l in "Drip edge" "Ice barrier, eaves and valleys"; do
  [ -n "$(cells "Roof edges and flashing" "$l")" ] && [ "$(cells "Roof edges and flashing" "$l")" = "$(cells "Asphalt shingle roof, whole roof" "$l")" ] || OK=no
done
BOOT="$(awk -F'|' '$1 == "Roof edges and flashing" && $8 == "Pipe boots" {print $9 "|" $10 "|" $22 "|" $27 "|" $28 "|" $29 "|" $30 "|" $31}' <<<"$LIB")"
[ "$BOOT" = "Material|boots|\$?/EA|7|Pipe boot|boots = unknown EA|Unknown|how many is the job's to say: give the count" ] || OK=no
[ "$(cut -d'|' -f1 <<<"$RE" | paste -sd';')" = "Drip edge;Ice barrier, eaves and valleys;Pipe boots" ] || OK=no
[ "$(grep -c '^Ceiling under a roof|Floor|' <<<"$LIB")" = 4 ] && [ "$(grep -c '^Roof edges and flashing|Roof|' <<<"$LIB")" = 3 ] || OK=no
# The four rows changed: the slab's yards not whole on the line; each plane's sheathing with its 10 %.
WH="$(of "Slab on grade, 4 in" | awk -F'|' '$1 == "Gravel base, 4 in" || $1 == "Concrete, 4 in slab" {print $1 "=" $7}' | paste -sd';')"
[ "$WH" = "Gravel base, 4 in=no;Concrete, 4 in slab=no" ] || OK=no
SH="$(awk -F'|' '($1 == "Asphalt shingle roof" || $1 == "Standing seam roof") && $8 == "Roof sheathing" {print $1 "=" $14 "|" $15 "|" $16}' <<<"$LIB" | paste -sd';')"
[ "$SH" = "Asphalt shingle roof=10|Assumed|cuts at the hips and valleys: the estimator's allowance; no standard sets it;Standing seam roof=10|Assumed|cuts at the hips and valleys: the estimator's allowance; no standard sets it" ] || OK=no
# On this job: a ceiling on a level of its own, and a porch roof priced by its edges.
J2="$T/job2.json"; cp "$J" "$J2"
AT="$(first "$("$P" level "$J2" attic --elevation "18 ft" --height "8 ft" "${A[@]}")")"
CT="$(first "$("$P" type "$J2" floor "Ceiling, 8 in" --thickness "8 in" "${A[@]}")")"
CEILING="$(first "$("$P" floor "$J2" "$AT" "$CT" --points "0,30 24,30 24,46 0,46" "${A[@]}")")"
PORCH="$(first "$("$P" roof "$J2" "Porch roof" --points "200,0 230,0 230,12 200,12" --pitch 6:12 --eave-height "9 ft" "${A[@]}")")"
"$P" set "$J2" "$PORCH" edge:2 gable "${A[@]}" >/dev/null
"$P" set "$J2" "$PORCH" edge:4 gable "${A[@]}" >/dev/null
"$P" apply "$J2" "$CEILING" "Ceiling under a roof" --source made-up >/dev/null
"$P" apply "$J2" "$PORCH" "Roof edges and flashing" --source made-up >/dev/null
EST2="$("$P" estimate "$J2" 2>&1)"
CL="$(lines_of "$EST2" "$CEILING" | tr ';' '\n' | grep -v '^column totals$' | paste -sd';')"; PL="$(lines_of "$EST2" "$PORCH" | tr ';' '\n' | grep -v '^column totals$' | paste -sd';')"
[ "$CL" = "Ceiling joists, 2x8 at 16 in;Attic insulation, blown, R-49;Frame the ceiling;Blow the attic" ] && [ "$PL" = "Drip edge;Ice barrier, eaves and valleys;Pipe boots" ] || OK=no
SHOWN="$("$P" show "$J2" "$CEILING")"
# What a line orders as the thing's own figures have it (`show`), whole or not: `order2 <path> <line>`.
order2() { grep -F "to order: $2 " <<<"$("$P" show "$J2" "$1")" | sed -n 1p | sed "s/.*to order: $2 *//" | grep -oE '^[0-9,.]+ [A-Za-z]+'; }
GOT="$(order2 "$CEILING" "Attic insulation, blown, R-49");$(grep -oE '= .*joists +[0-9]+ EA' <<<"$SHOWN" | grep -oE '[0-9]+ EA');$(grep -oE 'joist longest +[0-9.]+ ft' <<<"$SHOWN" | grep -oE '[0-9.]+ ft');$(grep -oE 'joist length +[0-9.]+ LF' <<<"$SHOWN" | grep -oE '[0-9.]+ LF');$(order2 "$PORCH" "Drip edge");$(order2 "$PORCH" "Ice barrier, eaves and valleys")"
BOOTS="$(awk -v t="($PORCH)" -v l="  Pipe boots " '/^[^ ]/ {on=index($0, t) > 0; next} on && index($0, l) == 1 {print; exit}' <<<"$EST2" | tr -s ' ')"
TWICE2="$(grep -c 'counted twice' <<<"$EST2")"
[ "$GOT" = "9.6241 bags;19 EA;16 ft;304 LF;9 pieces;1 roll" ] && [ "$(has "$BOOTS" "Unknown")" = yes ] && [ "$TWICE2" = 0 ] || OK=no
check r11 "$OK" "the ceiling ($CEILING): $CL; the porch roof ($PORCH): $PL; ordered: $GOT (by hand 384 / 39.9 = 9.6241 bags; 19 joists of 16 ft, 304 LF; (60 + 26.8328) / 9.8333 = 8.8305, 9 pieces whole on the line, as the row buys them; 180 / 200 = 0.9, 1 roll whole); the boots: \"$BOOTS\" (by hand no quantity: "no figure", the count Unknown); \"counted twice\" $TWICE2 (by hand 0); the slab's whole ones only: $WH (by hand no, no); the sheathing's waste: $(cut -c1-160 <<<"$SH")"

# ---- r12. The books' waste on the envelope's rows, the plane's shingles as the whole roof's, the paint's two names (contract 452B2) ----
echo "== r12"
OK=yes; SAID=""
# Every row of the kinds below, in every assembly: how many there are, the waste each carries, and where from begins.
for want in "Lap siding|2|10|Craftsman, National Construction Estimator: siding" "Weather barrier|4|10|Craftsman, National Construction Estimator: building wrap" "Wall sheathing|4|5|Craftsman, National Construction Estimator: wall sheathing" "Subfloor|1|5|Craftsman, National Construction Estimator: plywood subfloor" "Underlayment|2|10|GAF, planning worksheet" "Roof sheathing|3|10|cuts at the hips and valleys"; do
  IFS='|' read -r l n pc from <<<"$want"
  ALL="$(awk -F'|' -v l="$l" '$8 == l && $9 == "Material"' <<<"$LIB" | grep -c .)"
  R="$(awk -F'|' -v l="$l" -v p="$pc" -v f="$from" '$8 == l && $9 == "Material" && $14 == p && $15 == "Assumed" && index($16, f) == 1' <<<"$LIB" | grep -c .)"
  [ "$ALL" = "$n" ] && [ "$R" = "$n" ] || OK=no
  SAID="$SAID $l $pc % on $R of $ALL rows;"
done
# The plane's field shingles bought as the whole roof's are: waste, by, at. A plane's are its share, bought whole once on the job; the
# whole roof's one line is whole on the line (the lead's ruling 9).
shingle() { awk -F'|' -v a="$1" -v l="$2" '$1 == a && $8 == l {print $14 "|" $15 "|" $17 "|" $18 "|" $19}' <<<"$LIB"; }
SP="$(shingle "Asphalt shingle roof" "Asphalt shingles")"; SW="$(shingle "Asphalt shingle roof, whole roof" "Field shingles")"
[ "$SP" = "15|Assumed|bundle|3 bundle/SQ|no" ] && [ "$SW" = "15|Assumed|bundle|3 bundle/SQ|yes" ] || OK=no
[ "$(grep -c 'field shingles only: starter, cap, drip edge and ice barrier are on the whole roof' <<<"$LIB")" = 1 ] || OK=no
GOT=""; for pl in $PLANES; do GOT="$GOT$("$P" show "$J" "$pl" | grep -F "to order: Asphalt shingles " | grep -oE '[0-9,.]+ bundles?');"; done
WHOLE="$("$P" export supplier "$J" "$T/r12.csv" >/dev/null 2>&1; grep '^Asphalt shingles,' "$T/r12.csv" | cut -d, -f2,3)"
[ "$WHOLE" = "93,bundle" ] || OK=no
# A roofer's price by the square is taken: at 3 bundles to the square $105.00 is $35.00 a bundle (ruling 8), and so is $1.05
# by the SF, 100 SF to the square; so for the other units of area; by any other unit it is refused, with those it takes named.
cp "$J" "$T/sq.json"; SQ="$("$P" set "$T/sq.json" "Asphalt shingles" price '$105.00/SQ' --status Assumed --source "made up" 2>&1 | sed -n 1p)"
cp "$J" "$T/sf.json"; SF="$("$P" set "$T/sf.json" "Asphalt shingles" price '$1.05/SF' --status Assumed --source "made up" 2>&1 | sed -n 1p)"
LF="$("$P" set "$T/sf.json" "Asphalt shingles" price '$1.05/LF' --status Assumed --source "made up" 2>&1 || true)"
[ "$SQ" = "Asphalt shingles: \$35.00/bundle; \$105.00/SQ taken as \$35.00/bundle" ] && [ "$SF" = "Asphalt shingles: \$35.00/bundle; \$1.05/SF taken as \$35.00/bundle" ] && [ "$(has "$LF" "bought by the bundle and priced by the LF; it takes a price by the bundle or a unit of area (SF, SQ, SY, MSF)")" = yes ] || OK=no
[ "$GOT" = "46.2867 bundles;46.2867 bundles;" ] || OK=no
# The two names no row has any more, and the two they became, on each partition.
[ "$(grep -cE '\|(Paint, both sides|Paint both sides)\|' <<<"$LIB")" = 0 ] && [ "$(grep -c '|Interior paint, both sides|Material|' <<<"$LIB")" = 2 ] && [ "$(grep -c '|Paint the partition|Labor|' <<<"$LIB")" = 2 ] || OK=no
check r12 "$OK" "$SAID the plane's shingles $SP, the whole roof's $SW; the two planes order $GOT (by hand 13.4164 SQ x 1.15 x 3 = 46.2867, 92.5734 on the two, 93 bought once); the yard is asked for $WHOLE; $SQ; by the SF: $SF; by the LF: $LF"

# ---- r8. The sample house without the flag is as it was ----
echo "== r8"
"$P" sixteen "$T/s.json" >/dev/null 2>&1
SUM="$(sha256sum "$T/s.json" | cut -c1-16)"
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
check r8 "$([ "$SUM" = ea720735ebadb007 ] && echo yes || echo no)" "(sha256 begins) sixteen $SUM, was ea720735ebadb007"

echo
if [ $FAILS = 0 ]; then echo "starterrows: every point passes"; else echo "starterrows: $FAILS points fail"; exit 1; fi
