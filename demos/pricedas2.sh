#!/usr/bin/env bash
# The mends of the pricing rule's judgment (DECISIONS.md call 367): the cottage, the steps and the figures are in
# demos/pricedas2.md, written before they were built. A made-up cottage drawn from an empty job at the command line a person uses.
# Run from the root:  demos/pricedas2.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# BUILDOS_OLD=<a folder holding the program of a973e0f> also draws and shows with that one, byte for byte (m5, m9).
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. demos/pricedas2-before.txt is what
# it said on the program as it was (m1 to m7 red).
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
all() { for want in "${@:2}"; do [ "$(has "$1" "$want")" = yes ] || { echo no; return; }; done; echo yes; }
paths() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | tr '\n' ' '; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
one() { head -1 <<<"$1" | cut -c1-170; }
A=(--status Assumed --source made-up)
line_of() { awk -v t="($2)" -v l="  $3 " 'index($0, t) && /\[/ {on=1; next} on && /\[/ {on=0} on && index($0, l) == 1 {print; exit}' <<<"$1" | grep -oE '[0-9]+\.[0-9]+ [A-Za-z]+' | head -1; }
# How many cost lines stand under a thing's heading in the estimate.
count_under() { awk -v t="($2)" 'index($0, t) && /\[/ {on=1; next} on && /\[/ {on=0} on && /^  [^ ]/ {n++} END {print n + 0}' <<<"$1"; }
# The descriptions of the cost lines under a thing's heading in the estimate, one a line, sorted.
names_under() { awk -v t="($2)" 'index($0, t) && /\[/ {on=1; next} on && /\[/ {on=0} on && /^  [^ ]/ {sub(/ {2,}.*$/, ""); sub(/^ +/, ""); print}' <<<"$1" | sort; }
cond_of() { "$P" show "$1" "$2" 2>/dev/null | grep -E '^ +[ =] . assembly ' | sed -E 's/^ +[ =] . assembly +//; s/ \((by its type|as every) .*\)$//'; }
sum_sf() { local s=0 v; for w in "$@"; do v="$(line_of "$EST" "$w" "Lap siding" | cut -d' ' -f1)"; [ -n "$v" ] && s=$(awk -v a="$s" -v b="$v" 'BEGIN {printf "%g", a + b}'); done; echo "$s"; }

# The cottage, drawn, and one more wall, "Wing".
draw() {
  local X="$1" J="$2" OUT
  "$X" new "$J" "A made-up cottage (not a real job)" >/dev/null
  "$X" import assemblies "$J" starter >/dev/null
  LEVEL="$(first "$("$X" level "$J" "Main" --elevation "0 ft" --height "9 ft" "${A[@]}")")"
  OUTSIDE="$(first "$("$X" type "$J" wall "Outside, 6 in" --thickness "6 in" "${A[@]}")")"
  PARTITION="$(first "$("$X" type "$J" wall "Partition, 4 in" --thickness "4 in" "${A[@]}")")"
  read -r SOUTH EAST NORTH WEST <<<"$(paths "$("$X" wall "$J" "$LEVEL" "$OUTSIDE" --points "0,0 30,0 30,20 0,20" --closed --height "9 ft" "${A[@]}")")"
  PART="$(first "$("$X" wall "$J" "$LEVEL" "$PARTITION" --points "18,0 18,20" --height "9 ft" "${A[@]}")")"
  DOORT="$(first "$("$X" type "$J" door "Door, 3 ft" --width "3 ft" --height "6 ft 8 in" "${A[@]}")")"
  WINT="$(first "$("$X" type "$J" window "Window, 3 ft" --width "3 ft" --height "4 ft" "${A[@]}")")"
  D1="$(first "$("$X" door "$J" "$SOUTH" "$DOORT" --offset "5 ft" --sill "0 ft" "${A[@]}")")"
  D2="$(first "$("$X" door "$J" "$PART" "$DOORT" --offset "8 ft" --sill "0 ft" "${A[@]}")")"
  W1="$(first "$("$X" window "$J" "$SOUTH" "$WINT" --offset "12 ft" --sill "3 ft" "${A[@]}")")"
  W2="$(first "$("$X" window "$J" "$SOUTH" "$WINT" --offset "20 ft" --sill "3 ft" "${A[@]}")")"
  W3="$(first "$("$X" window "$J" "$NORTH" "$WINT" --offset "10 ft" --sill "3 ft" "${A[@]}")")"
  FLOORT="$(first "$("$X" type "$J" floor "Floor, 12 in" --thickness "12 in" "${A[@]}")")"
  FLOOR="$(first "$("$X" floor "$J" "$LEVEL" "$FLOORT" --walls "${A[@]}")")"
  LIVING="$(first "$("$X" room "$J" "$LEVEL" "Living" --at "8,10" "${A[@]}")")"
  BATH="$(first "$("$X" room "$J" "$LEVEL" "Bath" --at "24,10" "${A[@]}")")"
  OUT="$("$X" roof "$J" "Main roof" --points "0,0 30,0 30,20 0,20" --pitch 6:12 --eave-height "9 ft" "${A[@]}")"
  ROOF="$(paths "$OUT")"
}
J0="$T/cottage.json"
draw "$P" "$J0"
cp "$J0" "$T/plain.json"
WING="$(first "$("$P" wall "$J0" "$LEVEL" "$OUTSIDE" --points "30,0 40,0" --height "9 ft" "${A[@]}")")"
MARK=(--status Known --source "made-up survey")
echo "drawn: walls $SOUTH $EAST $NORTH $WEST $PART wing $WING; doors $D1 $D2; windows $W1 $W2 $W3; floor $FLOOR; rooms $LIVING $BATH; roof $ROOF"
LAP="Exterior wall, 2x6, lap siding"; STUCCO="Exterior wall, 2x6, stucco"

# ---- m0. The drawn cottage, as the work begins ----
echo "== m0"
EST="$("$P" estimate "$J0" 2>&1)"
check m0 "$([ "$(has "$EST" "27 with no line items (")" = yes ] && echo yes || echo no)" "the cottage and its wing: $(grep -F 'with no line items' <<<"$EST" | cut -c1-170)"

# ---- m1. A rule prices new work ----
echo "== m1"
J1="$T/m1.json"; cp "$J0" "$J1"
"$P" mark "$J1" "$EAST" existing "${MARK[@]}" >/dev/null 2>&1; "$P" mark "$J1" "$WING" demolish "${MARK[@]}" >/dev/null 2>&1
EST="$("$P" estimate "$J1" 2>&1)"
check m1a "$([ "$(has "$EST" "26 with no line items (")" = yes ] && [ "$(has "$EST" "5 walls")" = yes ] && echo yes || echo no)" "east wall existing, wing to demolish: $(grep -F 'with no line items' <<<"$EST" | cut -c1-170)"
OUT="$("$P" set "$J1" "Outside, 6 in" priced_as "$LAP" 2>&1)"; RC=$?
check m1b "$([ $RC = 0 ] && [ "$(all "$OUT" "3 walls take it" "$EAST" "is left as it was: existing to remain" "$WING" "is left as it was: to demolish")" = yes ] && echo yes || echo no)" "the type priced as lap siding: exit $RC; $(tr '\n' '|' <<<"$OUT" | cut -c1-300)"
EST="$("$P" estimate "$J1" 2>&1)"
S1="$(line_of "$EST" "$SOUTH" "Lap siding") / $(line_of "$EST" "$NORTH" "Lap siding") / $(line_of "$EST" "$WEST" "Lap siding") / [$(line_of "$EST" "$EAST" "Lap siding")] / [$(line_of "$EST" "$WING" "Lap siding")]"
check m1c "$([ "$S1" = "251.07 SF / 288.75 SF / 202.95 SF / [] / []" ] && [ "$(sum_sf $SOUTH $EAST $NORTH $WEST $WING)" = 742.77 ] && echo yes || echo no)" "lap siding south / north / west / [east] / [wing]: $S1 (by hand on the outside faces 228.25, 262.50, 184.50, 675.25 SF; with 10 % waste 251.075, 288.75, 202.95, 742.775 SF; none on the east wall or the wing)"
check m1d "$([ "$(count_under "$EST" "$EAST")" = 0 ] && [ "$(count_under "$EST" "$WING")" = 0 ] && [ "$(count_under "$EST" "$SOUTH")" -gt 0 ] && echo yes || echo no)" "no line under the east wall ($(count_under "$EST" "$EAST")) or the wing ($(count_under "$EST" "$WING")); $(count_under "$EST" "$SOUTH") under the south wall"
check m1e "$(all "$EST" "23 with no line items (" "2 walls" "2 doors" "3 windows" "1 floor" "2 rooms" "4 roof planes" "4 eaves" "4 hips" "1 ridge")" "after the rule: $(grep -F 'with no line items' <<<"$EST" | cut -c1-170)"
TW="$T/m1-twin.json"; cp "$J0" "$TW"
"$P" mark "$TW" "$EAST" existing "${MARK[@]}" >/dev/null 2>&1; "$P" mark "$TW" "$WING" demolish "${MARK[@]}" >/dev/null 2>&1
for w in $SOUTH $NORTH $WEST; do "$P" apply "$TW" "$w" "$LAP" --source made-up >/dev/null 2>&1; done
"$P" estimate "$J1" > "$T/e1.txt" 2>&1; "$P" estimate "$TW" > "$T/e1t.txt" 2>&1
check m1f "$(cmp -s "$T/e1.txt" "$T/e1t.txt" && [ -s "$T/e1.txt" ] && echo yes || echo no)" "the estimate against a twin where those three walls took it by hand: $(wc -l < "$T/e1.txt") lines and $(wc -l < "$T/e1t.txt"); $(diff "$T/e1.txt" "$T/e1t.txt" | grep -c '^[<>]') differ"

# ---- m2. And leaves marked work as it is ----
echo "== m2"
J2="$T/m2.json"; cp "$J1" "$J2"
# A line with a figure entered on it, so the count of what came off has something named (m8).
"$P" set "$J2" "$SOUTH" unit_cost '$4.50/SF' --line "Lap siding" --status Assumed --source made-up >/dev/null 2>&1
"$P" mark "$J2" "$WEST" existing --keep "${MARK[@]}" >/dev/null 2>&1
EST="$("$P" estimate "$J2" 2>&1)"
names_under "$EST" "$SOUTH" > "$T/b-s.txt"; names_under "$EST" "$NORTH" > "$T/b-n.txt"
OUT="$("$P" set "$J2" "Outside, 6 in" priced_as "$STUCCO" 2>&1)"; RC=$?
echo "$OUT" > "$T/m2-out.txt"
EST="$("$P" estimate "$J2" 2>&1)"
names_under "$EST" "$SOUTH" > "$T/a-s.txt"; names_under "$EST" "$NORTH" > "$T/a-n.txt"
BEFORE=$(( $(comm -23 "$T/b-s.txt" "$T/a-s.txt" | wc -l) + $(comm -23 "$T/b-n.txt" "$T/a-n.txt" | wc -l) ))
check m2a "$([ $RC = 0 ] && [ "$(all "$OUT" "2 walls take it" "$WEST" "$EAST" "$WING")" = yes ] && [ "$(grep -F "$WEST" <<<"$OUT" | grep -cF 'is left as it was: existing to remain')" = 1 ] && echo yes || echo no)" "stucco: exit $RC; $(tr '\n' '|' <<<"$OUT" | cut -c1-300)"
check m2b "$([ "$(line_of "$EST" "$WEST" "Lap siding")" = "202.95 SF" ] && [ "$(cond_of "$J2" "$WEST")" = "$LAP" ] && [ "$(cond_of "$J2" "$SOUTH")" = "$STUCCO" ] && [ "$(cond_of "$J2" "$NORTH")" = "$STUCCO" ] && echo yes || echo no)" "the west wall keeps its lap siding: $(line_of "$EST" "$WEST" "Lap siding") (by hand 184.50 x 1.10 = 202.95 SF); south is \"$(cond_of "$J2" "$SOUTH")\""
OUT="$("$P" set "$J2" "Outside, 6 in" priced_as unknown 2>&1)"; RC=$?
EST="$("$P" estimate "$J2" 2>&1)"
check m2c "$([ $RC = 0 ] && [ "$(has "$OUT" "comes off 2 walls")" = yes ] && [ "$(grep -F "$WEST" <<<"$OUT" | grep -cF 'is left as it was: existing to remain')" = 1 ] && [ "$(line_of "$EST" "$WEST" "Lap siding")" = "202.95 SF" ] && [ -z "$(cond_of "$J2" "$SOUTH")" ] && echo yes || echo no)" "priced as unknown: exit $RC; the west wall's lap siding still $(line_of "$EST" "$WEST" "Lap siding"); $(tr '\n' '|' <<<"$OUT" | cut -c1-200)"

# ---- m3. Said again, it takes up what missed it ----
echo "== m3"
J3="$T/m3.json"; cp "$J1" "$J3"
"$P" mark "$J3" "$WING" new "${MARK[@]}" >/dev/null 2>&1
OUT="$("$P" set "$J3" "Outside, 6 in" priced_as "$LAP" 2>&1)"; RC=$?
EST="$("$P" estimate "$J3" 2>&1)"
check m3a "$([ $RC = 0 ] && [ "$(has "$OUT" "1 wall takes it")" = yes ] && [ "$(has "$OUT" "$EAST")" = yes ] && [ "$(has "$OUT" "is left as it was: existing to remain")" = yes ] && [ "$(line_of "$EST" "$WING" "Lap siding")" = "96.53 SF" ] && [ "$(sum_sf $SOUTH $EAST $NORTH $WEST $WING)" = 839.3 ] && echo yes || echo no)" "said again, the wing now new: exit $RC; the wing's lap siding $(line_of "$EST" "$WING" "Lap siding") (by hand 87.75 x 1.10 = 96.525 SF), $(sum_sf $SOUTH $EAST $NORTH $WEST $WING) SF in the job (742.775 + 96.525 = 839.30); $(tr '\n' '|' <<<"$OUT" | cut -c1-200)"
cp "$J3" "$T/m3-before.json"
OUT="$("$P" set "$J3" "Outside, 6 in" priced_as "$LAP" 2>&1)"; RC=$?
check m3b "$([ $RC = 0 ] && [ "$(all "$OUT" "already priced as" "nothing changes" "$EAST" "existing to remain")" = yes ] && cmp -s "$J3" "$T/m3-before.json" && echo yes || echo no)" "said a third time: exit $RC, the job the same file; $(tr '\n' '|' <<<"$OUT" | cut -c1-240)"

# ---- m4. An assembly a rule names is not taken from under it ----
echo "== m4"
J4="$T/m4.json"; cp "$J0" "$J4"
"$P" type "$J4" wall "Garage, 6 in" --thickness "6 in" "${A[@]}" >/dev/null 2>&1
"$P" set "$J4" "Garage, 6 in" priced_as "Exterior wall, 2x6, brick veneer" >/dev/null 2>&1
BRICK="$("$P" show "$J4" 2>/dev/null | grep -E '^ *condition-[0-9]+ +Exterior wall, 2x6, brick veneer ' | grep -oE 'condition-[0-9]+' | head -1)"
cp "$J4" "$T/m4-before.json"
OUT="$("$P" remove "$J4" "$BRICK" 2>&1)"; RC=$?
check m4a "$([ $RC != 0 ] && [ "$(all "$OUT" "$BRICK" "is what" '"Garage, 6 in"' "is priced as: price it as something else first")" = yes ] && cmp -s "$J4" "$T/m4-before.json" && echo yes || echo no)" "the assembly of a type with nothing drawn: exit $RC, the job as it was; $(one "$OUT")"
"$P" set "$J4" rooms priced_as "Room, hardwood floor" >/dev/null 2>&1
"$P" apply "$J4" "$LIVING" "Kitchen" --source made-up --change >/dev/null 2>&1; "$P" apply "$J4" "$BATH" "Bath, tile floor" --source made-up --change >/dev/null 2>&1
HARD="$("$P" show "$J4" 2>/dev/null | grep -E '^ *condition-[0-9]+ +Room, hardwood floor ' | grep -oE 'condition-[0-9]+' | head -1)"
cp "$J4" "$T/m4-before2.json"
OUT="$("$P" remove "$J4" "$HARD" 2>&1)"; RC=$?
check m4b "$([ $RC != 0 ] && [ "$(all "$OUT" "$HARD" "is what" "rooms are priced as: price them as something else first")" = yes ] && cmp -s "$J4" "$T/m4-before2.json" && echo yes || echo no)" "rooms priced as it, both given another by hand: exit $RC, the job as it was; $(one "$OUT")"
"$P" set "$J4" rooms priced_as unknown >/dev/null 2>&1
OUT="$("$P" remove "$J4" "$HARD" 2>&1)"; RC=$?
check m4c "$([ $RC = 0 ] && [ -z "$("$P" show "$J4" 2>/dev/null | grep -E "^ *$HARD ")" ] && echo yes || echo no)" "with the rule said unknown the removal goes through: exit $RC; $(one "$OUT")"

# ---- m5. The rule can be read back ----
echo "== m5"
J5="$T/m5.json"; cp "$J1" "$J5"
"$P" set "$J5" rooms priced_as "Room, hardwood floor" >/dev/null 2>&1
OUT="$("$P" show "$J5" "Outside, 6 in" 2>&1)"; RC=$?
check m5a "$([ $RC = 0 ] && [ "$(all "$OUT" "priced as" "$LAP")" = yes ] && echo yes || echo no)" "show of the type: exit $RC; $(grep -F 'priced as' <<<"$OUT" | head -1 | cut -c1-170)"
OUT="$("$P" show "$J5" 2>&1)"
check m5b "$([ "$(all "$OUT" "rooms are priced as" "Room, hardwood floor")" = yes ] && echo yes || echo no)" "show of the job: $(grep -F 'rooms are priced as' <<<"$OUT" | head -1 | cut -c1-170)"
# A job that says no rule shows as it did: the plain cottage and the sample house, whole and type by type (sha256, first 16).
shows() { local X="$1" J="$2"; { "$X" show "$J" 2>&1; for t in $(grep -oE 'type-[0-9]{4}' <(cat "$J") | sort -u); do "$X" show "$J" "$t" 2>&1; done; } | sed -E "${3:-}" | sha256sum | cut -c1-16; }
# A floor laid by its walls says which line of them it is measured to (contract 452C2): the cottage's floor has one value more, center lines,
# Assumed, so the job counts 199 Assumed and not 198. With that value taken back out, the mark is as it was.
# The job's own count (call 473, contract 473O) leaves out the 65 starter materials nothing here buys: in the building 12 Known,
# 199 Assumed, 65 Unknown became 4, 177, 0, and those 8, 22 and 65 are the tables'. Nothing else of the cottage's show moved.
# Since call 464 the five walls say seven face figures each, all Assumed: 199 Assumed became 234, 177 became 212.
# Since contract 452B2 235 and 234: the shingles' bundle is Assumed, where a square of 100 SF was Known (12 Known became 11).
# Since call 470 this floor, which says neither slab nor frame on the lowest level, goes to the outside face.
EDGE='/~ edge +center lines$/d; /floor 1 edge: center lines/d; s/235 ([Aa])ssumed/234 \1ssumed/; s/212 assumed/211 assumed/'
# A door says its hand (call 485, contract 485D): the cottage's two doors have "hand not said" each, so the job counts 67 Unknown and not
# 65, 2 in the building and not 0. With those taken back out as well, the mark is as it was before either.
EDGE="$EDGE"'; /\? hand +hand not said$/d; / hand: hand not said /d; s/67 Unknown/65 Unknown/; s/assumed, 2 unknown/assumed, 0 unknown/'
# Since call 505 a wall's plan length, face area and net area say they are on its center line, and each room says its clear size (17 ft 7 in
# by 19 ft 6 in; 11 ft 7 in by 19 ft 6 in). No figure moved; with those words taken back out, the mark is as it was.
EDGE="$EDGE"'; s/ \(on its center line\)$//; /^ +clear size: /d'
# Since contract 488F2 (call 488 ruling 1) this floor is framed, and goes to the outside face as a slab does: 30.5 x 20.5 = 625.25 SF, 102 LF
# (600 and 100); and the starter's lines name their lumber. With those put back as well, the mark is as it was.
EDGE="$EDGE"'; /~ edge +outside face$/d; /floor 1 edge: outside face/d; s/Rim joist, 2x10/Rim joist/; s/Headers, two 2x10/Headers, two plies/'
EDGE="$EDGE"'; s/(~ perimeter +|floor 1 perimeter: )102 LF/\1100 LF/; s/(~ plan area +|floor 1 plan area: )625.25 SF/\1600 SF/; s/(floor 1 boundary: 4 points ft .)the outside face/\1the outline/'
# Since call 558 the starter's board is Drywall. With the old names put back as well, the mark is as it was.
EDGE="$EDGE"'; s/Ceiling, drywall and paint/Ceiling, gypsum board and paint/g; s/Hang and finish drywall/Hang and finish the board/g; s/Ceiling drywall/Ceiling board/g; s/Drywall screws/Board screws/g; s/Drywall/Gypsum board/g; s/drywall/gypsum board/g'
"$P" sample "$T/sample.json" >/dev/null 2>&1
# Contract 465W3: compared line by line with the program before it (1,130 lines and 266), each figure is as it was but a factor under a
# hundredth, said for 1,000 (0.002088889 pail/SF is 2.088889 pails per 1,000 SF), and the job is headed by its name.
SUM1="$(shows "$P" "$T/plain.json")"; SUM2="$(shows "$P" "$T/sample.json")"
if [ -n "${BUILDOS_OLD:-}" ]; then
  OLD1="$(shows "$BUILDOS_OLD/plumbline" "$T/plain.json")"; OLD2="$(shows "$BUILDOS_OLD/plumbline" "$T/sample.json")"
  check m5c "$([ "$SUM1" = "$OLD1" ] && [ "$SUM2" = "$OLD2" ] && echo yes || echo no)" "no rule said, whole and type by type, against the program in $BUILDOS_OLD: cottage $SUM1 / $OLD1, sample house $SUM2 / $OLD2"
else
  # The cottage's mark was 7edf8891d0e57c43 (before call 385).
  SUM0="$(shows "$P" "$T/plain.json" "$EDGE")"
  check m5c "$([ "$SUM1" = "4c116556987e47b8" ] && [ "$SUM0" = "ba1376cd83d90259" ] && [ "$SUM2" = "18384b23cb679b36" ] && echo yes || echo no)" "no rule said, whole and type by type (sha256 begins): cottage $SUM1 (the mark is 4c116556987e47b8; a5f0afe941d7146a before call 558 named the board Drywall: every file the demonstration writes was compared, the old program against this one, and with the old names put back each is the same but for the spaces of a printed line and the order of rows kept by name; 5bb38f4c2b307ade before contract 488F2; d96d6d098f143073 before call 505 said which face a wall's figures are on and each room's clear size, and with those words taken out the mark under them holds; e298318b0949848a, and fb6b4085357f6fc4 with the edge and the hands taken out, before contract 465W3 put the replies in the trade's words; 1b31faf8c3ae2938 before contract 485D (a door says its hand); 5fb87d4630dbd2b6, and 42312f6a29e397ba without the floor's edge value, before contract 452B2; f15f8929d7f70fbb, and c5ab61aa651ebf27 without the floor's edge value, before call 464; 23527ebac607d5cd, and aa9c688a0131bf7b without the floor's edge value, before call 483 point 1; c8af37f19f47054a, and 2a9ce523fe76398f without the floor's edge value, before contract 464L gave the starter's labor rows a rate; bda157e953684d8d before contract 473O counted the job apart from its tables: contract 452C2 made the floor's edge a row of show, and call 409 changed the job's id, its first line; 08b2ee452ad6464d with 452C2 alone; without the value that says what its floor is measured to $SUM0, which was ae0b5460b79f22d5 before contract 473O, call 409's own mark, b469ed6a6abdda80 before it; 803216f6434cdaf9 before contract 410D added two assemblies and two materials and gave a plane's sheathing its waste; 51ff7986b45f4bd9 before call 433 showed an ordered-at in full, 8ce072f6a280bdcd before contract 411D, cf2840bf9974c11d before contract 410C, 66312e3e85d381f8 before contract 410B, 921f28dbadf97a35 before call 410, 993d91f7bca1b547 before call 402), sample house $SUM2 (was abe1c2cbba0c2bb0 before contract 465W3, ee255ce516be8694 before call 409)"
fi

# ---- m6. One thing is said to be priced one way ----
echo "== m6"
J6="$T/m6.json"
"$P" new "$J6" "A made-up job" >/dev/null; "$P" import assemblies "$J6" starter >/dev/null
"$P" set "$J6" roofs priced_as "Asphalt shingle roof, whole roof" >/dev/null 2>&1
"$P" set "$J6" "low-slope areas" priced_as "Low-slope roof, tapered insulation, single-ply membrane" >/dev/null 2>&1
OUT="$("$P" low-slope "$J6" "Porch" --points "40,0 60,0 60,10 40,10" --pitch 1/4:12 --height "11 ft" "${A[@]}" 2>&1)"; RC=$?
AREA="$(first "$OUT")"
check m6a "$([ $RC = 0 ] && [ "$(has "$OUT" "as every low-slope area is")" = yes ] && [ "$(has "$OUT" "as every roof is")" = no ] && [ "$(grep -c 'priced as' <<<"$OUT")" = 1 ] && echo yes || echo no)" "a low-slope area drawn: exit $RC; $(tr '\n' '|' <<<"$OUT" | cut -c1-260)"
SHOW="$("$P" show "$J6" "$AREA" 2>&1 | grep -E ' assembly ')"
check m6b "$([ "$(has "$SHOW" "Low-slope roof, tapered insulation")" = yes ] && [ "$(has "$SHOW" "as every low-slope area is")" = yes ] && echo yes || echo no)" "show of the area agrees: $(cut -c1-170 <<<"$SHOW")"
ROOF6="$("$P" show "$J6" 2>&1 | grep -E '^ *roof-[0-9]{4} ' | grep -oE 'roof-[0-9]{4}' | head -1)"
SHOWR="$("$P" show "$J6" "$ROOF6" 2>&1)"
check m6c "$([ -n "$ROOF6" ] && [ "$(has "$SHOWR" "Asphalt shingle")" = no ] && [ "$(has "$("$P" estimate "$J6" 2>&1)" "shingles")" = no ] && echo yes || echo no)" "the roof that holds it takes no shingles from the rule for roofs: $ROOF6; shingle lines in the estimate: $("$P" estimate "$J6" 2>&1 | grep -c -i shingles)"
OUT="$("$P" set "$J6" roofs priced_as "Asphalt shingle roof, whole roof" 2>&1)"
check m6d "$([ "$(has "$OUT" "nothing changes")" = yes ] && [ "$(has "$OUT" "a low-slope roof, priced on its area")" = yes ] && echo yes || echo no)" "said again, the rule names it as left: $(tr '\n' '|' <<<"$OUT" | cut -c1-240)"

# ---- m7. Four answers in plain words ----
echo "== m7"
J7="$T/m7.json"; cp "$J0" "$J7"; cp "$J7" "$T/m7-before.json"
for w in planes runs pads "$SOUTH"; do
  OUT="$("$P" set "$J7" "$w" priced_as "Gutter" 2>&1)"; RC=$?
  check "m7-$w" "$([ $RC != 0 ] && [ "$(all "$OUT" "no type of this job and no kind priced by kind" "rooms" "eaves" "low-slope areas")" = yes ] && [ "$(has "$OUT" "status")" = no ] && cmp -s "$J7" "$T/m7-before.json" && echo yes || echo no)" "$w: exit $RC, the job as it was; $(one "$OUT")"
done
OUT="$("$P" set "$J7" "Outside, 6 in" priced_as 2>&1)"; RC=$?
check m7b "$([ $RC != 0 ] && [ "$(has "$OUT" "name the assembly")" = yes ] && [ "$(wc -l <<<"$OUT")" = 1 ] && [ "$(has "$OUT" "usage")" = no ] && cmp -s "$J7" "$T/m7-before.json" && echo yes || echo no)" "priced_as with nothing after: exit $RC, $(wc -l <<<"$OUT") line; $(one "$OUT")"
OUT="$("$P" set "$J7" footings priced_as "Gutter" 2>&1)"; RC=$?
check m7c "$([ $RC != 0 ] && [ "$(has "$OUT" "footings are priced by their type, and this job has no footing type yet")" = yes ] && cmp -s "$J7" "$T/m7-before.json" && echo yes || echo no)" "footings with no footing type: exit $RC; $(one "$OUT")"
OUT="$("$P" apply "$J7" eaves "Gutter" 2>&1)"; RC=$?
check m7d "$([ $RC = 0 ] && [ "$(has "$OUT" "4 eaves took it")" = yes ] && echo yes || echo no)" "apply to every eave with no source: exit $RC; $(one "$OUT")"
check m7e "$([ "$(grep -c 'applied to every eave: Gutter' "$J7")" -ge 4 ] && [ "$(grep -c 'said once' "$J7")" = 0 ] && echo yes || echo no)" "each eave's assembly is sourced \"applied to every eave: Gutter\": $(grep -c 'applied to every eave: Gutter' "$J7") times in the job file, \"said once\" $(grep -c 'said once' "$J7") times"

# ---- m8. The count reads as the list ----
echo "== m8"
OUT="$(cat "$T/m2-out.txt")"
NAMED="$(grep -cE '^  "[^"]+" came off ' <<<"$OUT")"
COUNTED="$(grep -E ' lines? came off ' <<<"$OUT" | grep -oE '^ +[0-9]+' | tr -d ' ' | head -1)"
CLOSE="$(grep -E ' came off [0-9]+ walls?, with ' <<<"$OUT" | head -1)"
check m8a "$([ $((NAMED + ${COUNTED:-0})) = "$BEFORE" ] && [ "${NAMED}" -gt 0 ] && echo yes || echo no)" "lines named one by one $NAMED and counted ${COUNTED:-0} come to $((NAMED + ${COUNTED:-0})); the south and north walls lost $BEFORE lines of the lap siding assembly in all"
CLOSE2="$(grep -E ' more lines? came off ' <<<"$OUT" | head -1)"
check m8b "$([ -n "$CLOSE2" ] && [ "$(has "$CLOSE2" "with nothing entered and no cost")" = yes ] && [ "$(has "$OUT" "with nothing entered on them")" = no ] && echo yes || echo no)" "the closing sentence: $(cut -c1-170 <<<"${CLOSE2:-$CLOSE}")"

# ---- m9. Nothing else moved ----
echo "== m9"
"$P" sixteen "$T/h.json" >/dev/null 2>&1
SUM="$(sha256sum "$T/h.json" | cut -c1-16)"
check m9a "$([ "$SUM" = 3c22b2aa849db36e ] && echo yes || echo no)" "the sample whole house (sha256 begins) $SUM, was 3c22b2aa849db36e; 945f47204b9a39b0 before call 464"
# The day a new job is stamped with is set aside (call 372): held whole, this line passed only on the day it was written.
# The header's two words that name the program (its id and its author) are another in the program as it was (call 409): set aside.
unnamed() { grep -vE '^    "(id|author)": ' "$1"; }
unstamped() { grep -v '"timestamp"' "$1" | sha256sum | cut -c1-16; }
SUM="$(unstamped "$T/plain.json")"
# The drawn cottage's mark was 8e8699997b226bb9 (before call 385: the starter now makes its materials and its lines say what they are made of).
if [ -n "${BUILDOS_OLD:-}" ]; then
  draw "$BUILDOS_OLD/plumbline" "$T/plain-old.json"
  check m9b "$([ "$SUM" = 7a2916c7cfd5581a ] && cmp -s <(unnamed "$T/plain.json") <(unnamed "$T/plain-old.json") && echo yes || echo no)" "the drawn cottage, from this program and from the one in $BUILDOS_OLD: $SUM, $(unstamped "$T/plain-old.json") (was 8e8699997b226bb9)"
else
  check m9b "$([ "$SUM" = 7a2916c7cfd5581a ] && echo yes || echo no)" "the drawn cottage (sha256 begins) $SUM, the mark is 7a2916c7cfd5581a; 79c250736903b6f9 before call 558 named the board Drywall; 69b4c6135a71cc16 before contract 488F2; c1b27f844ffcc2a0 before contract 452B2 (the starter's waste, the plane's shingles by the bundle, the paint's two names); 223a084d3fe97f9b before call 464; e5f0b39138a5e2f2 before call 483 point 1; 218e449dfdc88e86 before contract 464L; 68879864112db741 before contract 452C4b (the floor laid by its walls is saved as following them: calls 466 point 3 and 476), 0778679709e74910 before call 409 (the header's id and author), 65cb29a509f5b625 before contract 410D, 9191b919e4e93bfc before contract 411D, 7e9c3b14264943e7 before contract 410C, c29a8de955ba9cff before contract 410B, 0978e34b267bf030 before call 410, 9203972716fbb25a before call 408, 91f256040dff7537 before call 402"
fi

echo
if [ $FAILS = 0 ]; then echo "pricedas2: every point passes"; else echo "pricedas2: $FAILS points fail"; exit 1; fi
