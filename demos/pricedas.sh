#!/usr/bin/env bash
# A thing is priced as its type or its kind is (DECISIONS.md calls 357 M2 and 363; the cottage, the steps and the figures are in
# demos/pricedas.md, written before it was built). A made-up cottage drawn from an empty job at the command line a person uses.
# Run from the root:  demos/pricedas.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# BUILDOS_OLD=<a folder holding the program as it was before call 363> also draws the cottage with that one for p10b.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. demos/pricedas-before.txt is what it
# said on the program frozen before the change.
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
# The figure of one cost line of one thing, as the estimate sheet has it: the line under the thing's heading.
line_of() { awk -v t="($2)" -v l="  $3 " 'index($0, t) && /\[/ {on=1; next} on && /\[/ {on=0} on && index($0, l) == 1 {print; exit}' <<<"$1" | grep -oE '[0-9]+\.[0-9]+ [A-Za-z]+' | head -1; }
# What a thing's assembly is, as `show` of it says (less what it says of where it came from: "(by its type ...)").
cond_of() { "$P" show "$1" "$2" 2>/dev/null | grep -E '^ +[ =] . assembly ' | sed -E 's/^ +[ =] . assembly +//; s/ \((by its type|as every) .*\)$//'; }

# The cottage, drawn: `draw <program> <job>` (the same steps on whichever program is given, so p10b can draw it twice).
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

J="$T/cottage.json"
draw "$P" "$J"
cp "$J" "$T/drawn.json"
PLANES="$(grep -oE 'plane-[0-9]{4}' <<<"$ROOF" | tr '\n' ' ')"; EAVES="$(grep -oE 'eave-[0-9]{4}' <<<"$ROOF" | tr '\n' ' ')"
HIPS="$(grep -oE 'hip-[0-9]{4}' <<<"$ROOF" | tr '\n' ' ')"; RIDGES="$(grep -oE 'ridge-[0-9]{4}' <<<"$ROOF" | tr '\n' ' ')"
echo "drawn: walls $SOUTH $EAST $NORTH $WEST $PART; doors $D1 $D2; windows $W1 $W2 $W3; floor $FLOOR; rooms $LIVING $BATH; roof $ROOF"

# ---- p0. What is refused today, and what the drawn cottage's estimate says ----
echo "== p0"
EST="$("$P" estimate "$J" 2>&1)"
check p0a "$(all "$EST" "26 with no line items (" "5 walls" "2 doors" "3 windows" "2 rooms" "4 roof planes" "4 eaves" "4 hips" "1 ridge" "1 floor")" "the drawn cottage: $(grep -F 'with no line items' <<<"$EST" | cut -c1-170)"
# What the program as it was refused, on a copy: only where that program is given.
if [ -n "${BUILDOS_OLD:-}" ]; then
  cp "$J" "$T/p0.json"
  OUT="$("$BUILDOS_OLD/plumbline" set "$T/p0.json" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding" 2>&1)"; RC=$?
  check p0b "$([ $RC != 0 ] && cmp -s "$J" "$T/p0.json" && echo yes || echo no)" "the program as it was refuses a type priced as: exit $RC, $(one "$OUT")"
  OUT="$("$BUILDOS_OLD/plumbline" apply "$T/p0.json" eaves "Gutter" --source made-up 2>&1)"; RC=$?
  check p0c "$([ $RC != 0 ] && cmp -s "$J" "$T/p0.json" && echo yes || echo no)" "and apply to every eave: exit $RC, $(one "$OUT")"
else
  echo "SKIP p0b, p0c: what the program as it was refused (BUILDOS_OLD not given)"
fi

# ---- p1. By type: five commands ----
echo "== p1"
OUT="$("$P" set "$J" "Outside, 6 in" priced_as "Exterior wall, 2x6, lap siding" 2>&1)"; RC=$?
check p1a "$([ $RC = 0 ] && [ "$(has "$OUT" "4 walls take it")" = yes ] && echo yes || echo no)" "the outside walls: exit $RC, $(one "$OUT")"
OUT="$("$P" set "$J" "Partition, 4 in" priced_as "Interior partition, 2x4" 2>&1)"; RC=$?
check p1b "$([ $RC = 0 ] && [ "$(has "$OUT" "1 wall takes it")" = yes ] && echo yes || echo no)" "the partition: exit $RC, $(one "$OUT")"
OUT="$("$P" set "$J" "Door, 3 ft" priced_as "Interior door" 2>&1)"; RC=$?
check p1c "$([ $RC = 0 ] && [ "$(has "$OUT" "2 doors take it")" = yes ] && echo yes || echo no)" "the doors: exit $RC, $(one "$OUT")"
OUT="$("$P" set "$J" "Window, 3 ft" priced_as "Window" 2>&1)"; RC=$?
check p1d "$([ $RC = 0 ] && [ "$(has "$OUT" "3 windows take it")" = yes ] && echo yes || echo no)" "the windows: exit $RC, $(one "$OUT")"
OUT="$("$P" set "$J" "Floor, 12 in" priced_as "Framed floor" 2>&1)"; RC=$?
check p1e "$([ $RC = 0 ] && [ "$(has "$OUT" "1 floor takes it")" = yes ] && echo yes || echo no)" "the floor: exit $RC, $(one "$OUT")"
EST="$("$P" estimate "$J" 2>&1)"
SIDING="$(line_of "$EST" "$SOUTH" "Lap siding") / $(line_of "$EST" "$EAST" "Lap siding") / $(line_of "$EST" "$NORTH" "Lap siding") / $(line_of "$EST" "$WEST" "Lap siding")"
check p1f "$([ "$SIDING" = "253.55 SF / 202.95 SF / 288.75 SF / 202.95 SF" ] && echo yes || echo no)" "the four walls' lap siding: $SIDING (by hand, on the outside faces, 230.50, 184.50, 262.50, 184.50 SF, 862 in all; bought with 10 % waste 253.55, 202.95, 288.75, 202.95)"
SHOW="$("$P" show "$J" "$SOUTH" 2>&1 | grep -E ' assembly ')"
check p1g "$(all "$SHOW" "Exterior wall, 2x6, lap siding" "Outside, 6 in")" "show of the south wall: $(cut -c1-170 <<<"$SHOW")"

# ---- p2. By kind, held: a room has no type ----
echo "== p2"
OUT="$("$P" set "$J" rooms priced_as "Room, hardwood floor" 2>&1)"; RC=$?
check p2a "$([ $RC = 0 ] && [ "$(has "$OUT" "2 rooms take it")" = yes ] && [ "$(cond_of "$J" "$LIVING")" = "Room, hardwood floor" ] && [ "$(cond_of "$J" "$BATH")" = "Room, hardwood floor" ] && echo yes || echo no)" "rooms: exit $RC, $(one "$OUT")"

# ---- p3. By kind, once ----
echo "== p3"
OUT="$("$P" apply "$J" "roof planes" "Asphalt shingle roof" 2>&1)"; RC=$?
check p3a "$([ $RC = 0 ] && [ "$(has "$OUT" "4 roof planes took it")" = yes ] && echo yes || echo no)" "roof planes: exit $RC, $(one "$OUT")"
OUT="$("$P" apply "$J" eaves "Gutter" 2>&1)"; RC=$?
check p3b "$([ $RC = 0 ] && [ "$(has "$OUT" "4 eaves took it")" = yes ] && echo yes || echo no)" "eaves: exit $RC, $(one "$OUT")"
OUT="$("$P" apply "$J" hips "Hip cap" 2>&1)"; RC=$?
check p3c "$([ $RC = 0 ] && [ "$(has "$OUT" "4 hips took it")" = yes ] && echo yes || echo no)" "hips: exit $RC, $(one "$OUT")"
OUT="$("$P" apply "$J" ridges "Ridge, steel beam and cap" 2>&1)"; RC=$?
check p3d "$([ $RC = 0 ] && [ "$(has "$OUT" "1 ridge took it")" = yes ] && echo yes || echo no)" "ridges: exit $RC, $(one "$OUT")"
EST="$("$P" estimate "$J" 2>&1)"
check p3e "$([ "$(has "$EST" "with no line items")" = no ] && [ "$(has "$EST" "THE ESTIMATE")" = yes ] && echo yes || echo no)" "after nine commands the estimate says nothing is unpriced: $(grep -cF 'with no line items' <<<"$EST") such lines"

# ---- p4. One arithmetic: a twin priced the old way, thing by thing ----
echo "== p4"
TW="$T/twin.json"; cp "$T/drawn.json" "$TW"; N=0; BAD=""
ap() { if "$P" apply "$TW" "$1" "$2" --source made-up >/dev/null 2>&1; then N=$((N + 1)); else BAD="$BAD $1"; fi; }
for w in $SOUTH $EAST $NORTH $WEST; do ap "$w" "Exterior wall, 2x6, lap siding"; done; ap "$PART" "Interior partition, 2x4"
ap "$D1" "Interior door"; ap "$D2" "Interior door"; for w in $W1 $W2 $W3; do ap "$w" "Window"; done; ap "$FLOOR" "Framed floor"
ap "$LIVING" "Room, hardwood floor"; ap "$BATH" "Room, hardwood floor"
for p in $PLANES; do ap "$p" "Asphalt shingle roof"; done; for p in $EAVES; do ap "$p" "Gutter"; done
for p in $HIPS; do ap "$p" "Hip cap"; done; for p in $RIDGES; do ap "$p" "Ridge, steel beam and cap"; done
check p4a "$([ $N = 26 ] && [ -z "$BAD" ] && echo yes || echo no)" "the twin: $N things priced one by one${BAD:+, refused on$BAD}"
"$P" estimate "$J" > "$T/est-rule.txt" 2>&1; "$P" estimate "$TW" > "$T/est-twin.txt" 2>&1
check p4b "$(cmp -s "$T/est-rule.txt" "$T/est-twin.txt" && [ -s "$T/est-rule.txt" ] && echo yes || echo no)" "the estimate, line for line: $(wc -l < "$T/est-rule.txt") lines and $(wc -l < "$T/est-twin.txt"); $(diff "$T/est-rule.txt" "$T/est-twin.txt" | grep -c '^[<>]') differ"
"$P" vif "$J" > "$T/vif-rule.txt" 2>&1; "$P" vif "$TW" > "$T/vif-twin.txt" 2>&1
check p4c "$(cmp -s "$T/vif-rule.txt" "$T/vif-twin.txt" && [ -s "$T/vif-rule.txt" ] && echo yes || echo no)" "the field list, line for line: $(wc -l < "$T/vif-rule.txt") lines and $(wc -l < "$T/vif-twin.txt"); $(diff "$T/vif-rule.txt" "$T/vif-twin.txt" | grep -c '^[<>]') differ"
"$P" export estimate "$J" "$T/rule.csv" >/dev/null 2>&1; "$P" export estimate "$TW" "$T/twin.csv" >/dev/null 2>&1
# Each line's "where from" set aside: the columns whose heading names a source.
python3 - "$T/rule.csv" "$T/twin.csv" > "$T/csv.txt" <<'PY'
import csv, sys
def rows(path):
    with open(path, newline="") as f:
        r = list(csv.reader(f))
    if not r:
        return [], []
    head = r[0]
    keep = [i for i, h in enumerate(head) if "source" not in h.lower() and "where from" not in h.lower()]
    return [h for i, h in enumerate(head) if i not in keep], [[row[i] for i in keep if i < len(row)] for row in r]
try:
    (gone_a, a), (gone_b, b) = rows(sys.argv[1]), rows(sys.argv[2])
except FileNotFoundError as e:
    print("no file:", e.filename); sys.exit(0)
same = a == b and len(a) > 1
print(("same" if same else "differ"), len(a), "rows and", len(b), "set aside:", ", ".join(gone_a) or "nothing", "differing rows:", sum(1 for x, y in zip(a, b) if x != y) + abs(len(a) - len(b)))
PY
check p4d "$([ "$(has "$(cat "$T/csv.txt")" "same ")" = yes ] && echo yes || echo no)" "the estimate's CSV: $(cat "$T/csv.txt")"

# ---- p5. Drawn after ----
echo "== p5"
OUT="$("$P" wall "$J" "$LEVEL" "$OUTSIDE" --points "30,0 40,0" --height "9 ft" "${A[@]}" 2>&1)"; RC=$?
NEW="$(first "$OUT")"
EST="$("$P" estimate "$J" 2>&1)"
check p5a "$([ $RC = 0 ] && [ "$(line_of "$EST" "$NEW" "Lap siding")" = "96.53 SF" ] && [ "$(all "$OUT" "Exterior wall, 2x6, lap siding" "Outside, 6 in")" = yes ] && echo yes || echo no)" "a wall of \"Outside, 6 in\" from 30,0 to 40,0: exit $RC, its lap siding $(line_of "$EST" "$NEW" "Lap siding") (by hand 9.75 x 9 = 87.75, with 10 % waste 96.525, SF, from the east wall's face to its end); it says: $(tail -n +2 <<<"$OUT" | head -1 | cut -c1-150)"
OUT="$("$P" window "$J" "$EAST" "$WINT" --offset "8 ft" --sill "3 ft" "${A[@]}" 2>&1)"; RC=$?
W4="$(first "$OUT")"
EST="$("$P" estimate "$J" 2>&1)"
check p5b "$([ $RC = 0 ] && [ "$(cond_of "$J" "$W4")" = "Window" ] && [ "$(line_of "$EST" "$EAST" "Lap siding")" = "184.80 SF" ] && [ "$(has "$OUT" "Window, 3 ft")" = yes ] && echo yes || echo no)" "a window in the east wall at 8 ft: exit $RC, its assembly \"$(cond_of "$J" "$W4")\", the east wall's siding $(line_of "$EST" "$EAST" "Lap siding") (by hand 180 - 12 = 168 SF, 184.80 with 10 % waste); it says: $(tail -n +2 <<<"$OUT" | head -1 | cut -c1-120)"
OUT="$("$P" roof "$J" "Porch" --points "40,0 60,0 60,10 40,10" --pitch 6:12 --eave-height "9 ft" "${A[@]}" 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"
check p5c "$([ $RC = 0 ] && [ "$(all "$EST" "13 with no line items (" "4 roof planes" "4 eaves" "4 hips" "1 ridge")" = yes ] && echo yes || echo no)" "the porch roof arrives unpriced: exit $RC, $(grep -F 'with no line items' <<<"$EST" | cut -c1-150)"
# The estimate says what the model says and no more (call 365: the line naming the two steps is withdrawn).
check p5d "$([ "$(grep -c -F 'priced_as' <<<"$EST")" = 0 ] && echo yes || echo no)" "the estimate's words are as they were: no line names a command"

# ---- p6. A thing given its own ----
echo "== p6"
"$P" apply "$J" "$BATH" "Bath, tile floor" --source made-up --change >/dev/null 2>&1; RC=$?
OUT="$("$P" set "$J" rooms priced_as "Kitchen" 2>&1)"; RC2=$?
check p6a "$([ $RC = 0 ] && [ $RC2 = 0 ] && [ "$(cond_of "$J" "$LIVING")" = "Kitchen" ] && [ "$(cond_of "$J" "$BATH")" = "Bath, tile floor" ] && [ "$(all "$OUT" "Bath" "is left as it was" "an assembly of its own")" = yes ] && echo yes || echo no)" "rooms priced as \"Kitchen\": exit $RC2, Living is \"$(cond_of "$J" "$LIVING")\", the Bath \"$(cond_of "$J" "$BATH")\"; $(grep -F 'left as it was' <<<"$OUT" | head -1 | cut -c1-120)"
OUT="$("$P" set "$J" rooms priced_as "Room, hardwood floor" 2>&1)"; RC=$?
check p6b "$([ $RC = 0 ] && [ "$(cond_of "$J" "$LIVING")" = "Room, hardwood floor" ] && [ "$(cond_of "$J" "$BATH")" = "Bath, tile floor" ] && echo yes || echo no)" "and back: exit $RC, Living is \"$(cond_of "$J" "$LIVING")\""

# ---- p7. Once is once ----
echo "== p7"
OUT="$("$P" apply "$J" eaves "Gutter" 2>&1)"; RC=$?
check p7a "$([ $RC = 0 ] && [ "$(all "$OUT" "4 eaves took it" "4 had it already")" = yes ] && echo yes || echo no)" "eaves again: exit $RC, $(one "$OUT")"
cp "$J" "$T/before-p7b.json"
OUT="$("$P" apply "$J" walls "Take down a partition" 2>&1)"; RC=$?
check p7b "$([ $RC = 0 ] && [ "$(all "$OUT" "no wall took it" "6 walls have an assembly")" = yes ] && cmp -s "$J" "$T/before-p7b.json" && echo yes || echo no)" "walls: exit $RC, $(one "$OUT"); the job file unchanged"

# ---- p8. Refusals ----
echo "== p8"
cp "$J" "$T/before-p8.json"
OUT="$("$P" set "$J" walls priced_as "Exterior wall, 2x6, lap siding" 2>&1)"; RC=$?
check p8a "$([ $RC != 0 ] && [ "$(all "$OUT" "by their type" "Outside, 6 in" "Partition, 4 in")" = yes ] && cmp -s "$J" "$T/before-p8.json" && echo yes || echo no)" "walls priced as: exit $RC, $(one "$OUT")"
OUT="$("$P" set "$J" "Outside, 6 in" priced_as "Window" 2>&1)"; RC=$?
check p8b "$([ $RC != 0 ] && [ "$(all "$OUT" "goes on a window, not a wall")" = yes ] && cmp -s "$J" "$T/before-p8.json" && echo yes || echo no)" "a wall type priced as a window's assembly: exit $RC, $(one "$OUT")"
OUT="$("$P" set "$J" "Outside, 6 in" priced_as "No such" 2>&1)"; RC=$?
check p8c "$([ $RC != 0 ] && [ "$(all "$OUT" 'no assembly "No such" in this job')" = yes ] && cmp -s "$J" "$T/before-p8.json" && echo yes || echo no)" "an assembly the job does not have: exit $RC, $(one "$OUT")"

# ---- p9. Said as nothing ----
echo "== p9"
OUT="$("$P" set "$J" "Window, 3 ft" priced_as unknown 2>&1)"; RC=$?
EST="$("$P" estimate "$J" 2>&1)"
NONE=0; for w in $W1 $W2 $W3 $W4; do [ -z "$(cond_of "$J" "$w")" ] && NONE=$((NONE + 1)); done
SIDING="$(line_of "$EST" "$SOUTH" "Lap siding") / $(line_of "$EST" "$EAST" "Lap siding") / $(line_of "$EST" "$NORTH" "Lap siding") / $(line_of "$EST" "$WEST" "Lap siding") / $(line_of "$EST" "$NEW" "Lap siding")"
check p9a "$([ $RC = 0 ] && [ $NONE = 4 ] && [ "$(has "$(grep -F 'with no line items' <<<"$EST")" "4 windows")" = yes ] && echo yes || echo no)" "windows priced as nothing: exit $RC, $NONE of the 4 windows have no assembly; $(grep -F 'with no line items' <<<"$EST" | cut -c1-140); it says: $(one "$OUT")"
check p9b "$([ "$SIDING" = "251.07 SF / 184.80 SF / 288.75 SF / 202.95 SF / 96.53 SF" ] && echo yes || echo no)" "the walls' siding as it was: $SIDING"

# ---- p10. The saved job ----
echo "== p10"
"$P" sixteen "$T/h.json" >/dev/null 2>&1
SUM="$(sha256sum "$T/h.json" | cut -c1-16)"
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
check p10a "$([ "$SUM" = 3c22b2aa849db36e ] && echo yes || echo no)" "the sample whole house (sha256 begins) $SUM, was 3c22b2aa849db36e"
# The drawn cottage before p1: the same file from the program as it was (sha256 of what it wrote, first 16) and from this one.
DRAWN=7a2916c7cfd5581a   # 79c250736903b6f9 (before call 558 named the board Drywall: with the old names put back the job is the old one but for the order of its rows kept by name); 69b4c6135a71cc16 (before contract 488F2: the starter's headers, rim joist and sheets say their size, and the 12 in floor goes to the walls' outside faces, 30.5 by 20.5 ft); c1b27f844ffcc2a0 (before contract 452B2 gave the starter the books' waste, bought a plane's shingles by the bundle at 15 % and named the partitions' paint and its labor apart: the drawn cottage differs in those rows and in no other); 223a084d3fe97f9b (before call 464: the walls' face figures and the rows that name them); e5f0b39138a5e2f2 (before call 483 point 1 named the three poured rows "Place ..." and gave them by the CY); 218e449dfdc88e86 (before contract 464L gave 56 of the starter's labor rows a production rate); 68879864112db741 before contract 452C4b (the floor laid by its walls is saved as following them: calls 466 point 3 and 476); 0778679709e74910 before call 409 (the header's id and author, nothing else); 65cb29a509f5b625 (before contract 410D: no "Ceiling under a roof" and no "Roof edges and flashing", their two materials "Joist, 2x8" and "Attic insulation, blown", the 4 in slab's gravel and concrete whole on the line, no waste on a plane's sheathing; drawn by both programs the cottage differs in those two materials' round_up, the two planes' assemblies' sheathing waste, the four things added and the job's next id, and nothing drawn: the worker's notes of contract 410D); 9191b919e4e93bfc (before contract 411D: the starter's sheet rows whole on the line, paper, tape and compound by the SF, LF and gal, no waste on the pad's concrete; the drawn cottage differs from it in those rows of its materials and assemblies and nothing else); 7e9c3b14264943e7 (before contract 410C: the ridge board and framed hip, waste on the floors and the slab, what a finisher buys beside the board); c29a8de955ba9cff (before contract 410B: the finish trades' labor rows, the board named for the inside face, a room's ceiling as four rows); 0978e34b267bf030 (before call 410: paint at 200 SF a gallon, the outside walls' line named for the inside face); 9203972716fbb25a (before call 408: whole rolls and gallons on each line); 91f256040dff7537 (before call 402: the starter's 2x6 partition, a framed floor framed once, paint by the gallon and three rolls); 8e8699997b226bb9 (before call 385: the starter now makes its materials and its lines say what they are made of)
# The day a new job is stamped with is set aside (call 372): held whole, this line passed only on the day it was written.
# The header's two words that name the program (its id and its author) are another in the program as it was (call 409): set aside.
unnamed() { grep -vE '^    "(id|author)": ' "$1"; }
unstamped() { grep -v '"timestamp"' "$1" | sha256sum | cut -c1-16; }
SUM="$(unstamped "$T/drawn.json")"
if [ -n "${BUILDOS_OLD:-}" ]; then
  draw "$BUILDOS_OLD/plumbline" "$T/drawn-old.json"
  check p10b "$([ "$SUM" = "$DRAWN" ] && cmp -s <(unnamed "$T/drawn.json") <(unnamed "$T/drawn-old.json") && echo yes || echo no)" "the drawn cottage, from this program and from the one in $BUILDOS_OLD: $SUM, $(unstamped "$T/drawn-old.json") (was $DRAWN)"
else
  check p10b "$([ "$SUM" = "$DRAWN" ] && echo yes || echo no)" "the drawn cottage (sha256 begins) $SUM, the program as it was wrote $DRAWN"
fi
cp "$J" "$T/after-p9.json"
OUT="$("$P" set "$J" rooms priced_as "Room, hardwood floor" 2>&1)"; RC=$?
check p10c "$([ $RC = 0 ] && cmp -s "$J" "$T/after-p9.json" && [ "$(has "$OUT" "already")" = yes ] && echo yes || echo no)" "the cottage after p9, read and written again: exit $RC, $(cmp -s "$J" "$T/after-p9.json" && echo "the same file" || echo "not the same file"); $(one "$OUT")"

echo
if [ $FAILS = 0 ]; then echo "pricedas: every point passes"; else echo "pricedas: $FAILS points fail"; exit 1; fi
