#!/usr/bin/env bash
# Posts, beams and pad footings in the takeoff; a size written "5/4 x 6" (calls 291 and 319). From an empty job, with the command
# line: a box with a strip footing, a beam, two posts and two pads; `buildos takeoff` lists the pads, their concrete, the posts
# and the beam under the level, after the strip footings and before the floors, each from the model's own figures; marked work
# said three ways; a pad of unknown thickness left out by name; and trim lines written "5/4 x 6" and "1 x 8" drawn at their size,
# with no quantity or price moving. The seven points of demos/structure-takeoff.md, each figure as that page works it by hand.
# Run from the repository root:  demos/structure-takeoff.sh
# The job and every price are made up (no real job data) and live in a temporary folder.
# Every step fails the script if the program does not say what the step expects.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up survey")
A=(--status Assumed --source "drawn size, not an engineer's")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
lacks() { if grep -qF -- "$2" "$1"; then echo "FAIL: it says what it should not: $2"; cat "$1"; exit 1; fi; printf '    (not said: %s)\n' "$2"; }
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
# The lines of a takeoff from the level's strip footings to its floors, as they are printed.
block() { sed -n '/^ .  *footings /,/^ .  *floors /p' "$1" | sed '$d'; }
same() {
    if ! diff -u "$2" "$1" > "$T/diff.txt"; then echo "FAIL: $3"; cat "$T/diff.txt"; exit 1; fi
    sed 's/^/    | /' "$1"
}

echo "== The job: a box 24 ft by 16 ft, 6 in walls 9 ft high (Known), a strip footing 20 in (Assumed) by 10 in under them; a beam"
echo "   LVL 3 1/2 x 11 7/8 from 12,0 to 12,16, its top at 9 ft; two 6x6 posts 8 ft high at 12,4 and 12,12; two pads 36 x 36"
echo "   (Assumed) 12 in thick under them, their tops 1 ft below the floor =="
"$P" new "$J" "Post and beam (not a real job)" >/dev/null
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
read -r SOUTH EAST NORTH WEST <<<"$("$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
FT="$(made "$("$P" type "$J" footing "Footing 20 x 10" --width "20 in" "${A[@]}")")"
"$P" footing "$J" "$S" "$FT" --points "0,0 24,0 24,16 0,16" --closed --depth "10 in" "${K[@]}" >/dev/null
LVL="$(made "$("$P" type "$J" beam "LVL 3 1/2 x 11 7/8" --width "3.5 in" --depth "11.875 in" "${A[@]}")")"
BEAM="$(made "$("$P" beam "$J" "$S" "$LVL" --points "12,0 12,16" --top "9 ft" "${K[@]}")")"
POSTT="$(made "$("$P" type "$J" post "6x6 post" --width "5.5 in" --depth "5.5 in" "${A[@]}")")"
P1="$(made "$("$P" post "$J" "$S" "$POSTT" --at "12,4" --height "8 ft" "${K[@]}")")"
P2="$(made "$("$P" post "$J" "$S" "$POSTT" --at "12,12" --height "8 ft" "${K[@]}")")"
PADT="$(made "$("$P" type "$J" pad "Pad 36 x 36" --width "3 ft" --depth "3 ft" "${A[@]}")")"
D1="$(made "$("$P" pad "$J" "$S" "$PADT" --at "12,4" --thickness "12 in" --top "-1 ft" "${K[@]}")")"
D2="$(made "$("$P" pad "$J" "$S" "$PADT" --at "12,12" --thickness "12 in" --top "-1 ft" "${K[@]}")")"
echo "    walls $SOUTH $EAST $NORTH $WEST; beam $BEAM; posts $P1 $P2; pads $D1 $D2"

echo
echo "== 1. The takeoff, under the ground level, after the strip footings and before the floors (by hand: footings 4, 24 + 16 + 24 + 16"
echo "   = 80.00 LF; their concrete 80 x 20/12 x 10/12 = 111.11 CF = 4.12 CY, Assumed, as before; 2 pads, each 3 x 3 x 1 = 9 CF:"
echo "   18 CF = 0.6667 CY, shown 0.67 CY, Assumed; 2 posts; 1 beam, 16.00 LF) =="
"$P" takeoff "$J" > "$T/takeoff.txt"
block "$T/takeoff.txt" > "$T/block.txt"
cat > "$T/want.txt" <<'EOF'
    footings 4         80.00 LF
  ~ footing concrete   4.12 CY
    pad footings ~2
  ~ pad footing concrete 0.67 CY
    posts ~2
    beams 1            16.00 LF
EOF
same "$T/block.txt" "$T/want.txt" "the level's lines from its footings to its floors are not the page's"
# The pads' concrete is a line of its own: it is not added into the strip footings'.
lacks "$T/takeoff.txt" "4.79 CY"

echo
echo "== 2. A level with no pad, post or beam prints none of the four: the sample whole house's takeoff is what it was, to the byte =="
"$P" sixteen "$T/sixteen.json" >/dev/null
"$P" takeoff "$T/sixteen.json" > "$T/sixteen.takeoff.txt"
lacks "$T/sixteen.takeoff.txt" "pad footing"
lacks "$T/sixteen.takeoff.txt" "posts "
lacks "$T/sixteen.takeoff.txt" "beams "
# The checksums of before call 319, taken with the programs of before: the job file, and its takeoff.
# Since call 464 each level also says its walls' faces, two lines and nothing else moved (the takeoff was fa0f72e1e866d6c3):
# the two floors 138 x 10 and 138 x 9 ft outside, less openings, 1,216.00 and 1,075.50 SF; foundation 138.67 x 4 = 554.67 SF.
sha() { sha256sum "$1" | cut -c1-16; }
# Since call 464 (a wall's finish is measured on its face) the job gains its walls' face figures and the starter's rows name them: it was 945f47204b9a39b0 before.
[ "$(sha "$T/sixteen.json")" = ea720735ebadb007 ] || { echo "FAIL: the sample whole house's file is not ea720735ebadb007"; exit 1; }
echo "    the file: ea720735ebadb007, as it was"
# Since call 505 the outside walls are read at their outside face: each floor 138 LF and 74 of partition, 212 (it was 210); the foundation
# 138.67 (136); and the face goes with them, 2,046 and 1,834 SF (2,026 and 1,816) and 554.67 (544). Each says its face, and each room its clear size.
# Contract 465W3 moved 37 of its lines in their words and no figure (91c26b6c514e3321 before both; bece38cc2f496fb9 with 465W3 alone,
# bda381d4b5bfd373 with call 505 alone). Joined (call 511), read against the program before both: those 37 lines, and seven places of call 505's.
# Contract 518W ("placed"): one line's words, "Nothing is set down on this level." to "Nothing is placed", and no figure; it was e89403c6fc395bed.
# Contract 542D (a count is as sure as the least sure of what it counts): one line, "5 pieces of equipment" is "~5", three sizes Assumed; it was 052226126c66d58a.
# Piece 2 of 488F (call 531) moved the sample once more; this sum is of the two together, worked on the joined tree.
# It was 052226126c66d58a before contracts 542D and 543K (call 547): a count typed with no word of how sure reads so, and the two
# baths say their floor. 58d1972fd9185a8a since.
[ "$(sha "$T/sixteen.takeoff.txt")" = 58d1972fd9185a8a ] || { echo "FAIL: the sample whole house's takeoff is not what it was (58d1972fd9185a8a)"; exit 1; }
echo "    its takeoff: 58d1972fd9185a8a, as it was"

echo
echo "== 3. One pad existing to remain, the other and the beam to demolish, one post existing: said three ways, nothing twice"
echo "   (by hand: pads to build none, existing 0.33 CY, to demolish 0.33 CY, as they stand 0.67 CY; posts 1 to build, 1 existing;"
echo "   the beam 16.00 LF to demolish) =="
cp "$J" "$T/marked.json"
"$P" mark "$T/marked.json" "$D1" "$P1" existing --keep "${K[@]}" >/dev/null
"$P" mark "$T/marked.json" "$D2" "$BEAM" demolish --keep "${K[@]}" >/dev/null
"$P" takeoff "$T/marked.json" > "$T/marked.txt"
block "$T/marked.txt" > "$T/block.txt"
cat > "$T/want.txt" <<'EOF'
    footings 4         80.00 LF
  ~ footing concrete   4.12 CY
    pad footings ~2 as they stand
      pad footings: to build none; existing to remain 1 EA; to demolish 1 EA
  ~ pad footing concrete 0.67 CY as it stands
      to build            none
      existing to remain  0.33 CY
      to demolish         0.33 CY
    posts ~2 as they stand
      posts: to build 1 EA; existing to remain 1 EA; to demolish none
    beams 1            16.00 LF as it stands
      to build            none
      existing to remain  none
      to demolish         1 beam  16.00 LF
EOF
same "$T/block.txt" "$T/want.txt" "the marked lines are not the page's"

echo
echo "== 4. Pad 2's thickness entered as not known (in the job file, as a person's own table): the pads' concrete is no total, and"
echo "   says it leaves pad 2 out, by name; never 0 CY, never 0.33 CY without a word =="
python3 - "$J" "$T/unknown.json" "$D2" <<'PY'
import json, sys
src, dst, pad = sys.argv[1:4]
d = json.load(open(src))
for n in d["data"]:
    if n["path"] == pad:
        h = n["attributes"]["pl::column"]["height"]
        h["value"], h["status"], h["source"] = None, "Unknown", "not dug yet (made up)"
json.dump(d, open(dst, "w"))
PY
"$P" takeoff "$T/unknown.json" > "$T/unknown.txt" 2>/dev/null
says "$T/unknown.txt" "  ? pad footing concrete no total, 1 of 2 missing: pad 2 ($D2)"
lacks "$T/unknown.txt" "pad footing concrete 0.00 CY"
lacks "$T/unknown.txt" "pad footing concrete 0.33 CY"
# The strip footings' lines are as they were.
says "$T/unknown.txt" "  ~ footing concrete   4.12 CY"

echo
echo "== 5. One arithmetic: the takeoff's 0.67 CY is the sum of the two volume figures show gives the pads, and a line \"Concrete\""
echo "   by volume on each pad comes to the same on the estimate (by hand: 0.3333 + 0.3333 = 0.67 CY; at \$180/CY, the estimate's"
echo "   quantity of a line being 0.3333 CY, 0.3333 x 180 = \$59.99 a pad, \$119.98 the two) =="
for d in "$D1" "$D2"; do
    "$P" line "$J" "$d" "Concrete" volume --cost-type material --division 3 >/dev/null
    "$P" set "$J" "$d" unit_cost '$180/CY' --line "Concrete" "${K[@]}" >/dev/null
done
"$P" show "$J" > "$T/show.txt"
"$P" export estimate "$J" "$T/est.csv" >/dev/null
"$P" takeoff "$J" > "$T/takeoff2.txt"
says "$T/takeoff2.txt" "  ~ pad footing concrete 0.67 CY"
python3 - "$T/show.txt" "$T/est.csv" "$D1" "$D2" <<'PY'
import csv, re, sys
show, est, d1, d2 = sys.argv[1:5]
text = open(show).read()
vols = []
for d in (d1, d2):
    m = re.search(r"%s pad \d volume: ([0-9.]+) CY" % re.escape(d), text)
    if not m:
        print("FAIL: show gives no volume for %s" % d); sys.exit(1)
    vols.append(float(m.group(1)))
rows = [r for r in csv.DictReader(open(est)) if r["Line"] == "Concrete"]
q, dollars = sum(float(r["Quantity"]) for r in rows), sum(float(r["Amount"]) for r in rows)
print("    show: %s + %s = %.4f CY; the estimate: %d lines, %.4f CY, $%.2f" % (vols[0], vols[1], sum(vols), len(rows), q, dollars))
ok = len(rows) == 2 and abs(sum(vols) - 0.6667) < 1e-3 and abs(q - sum(vols)) < 1e-3 and "%.2f" % sum(vols) == "0.67" and abs(dollars - 119.98) < 0.005
if not ok:
    print("FAIL: the takeoff, show and the estimate do not come to the same 0.67 CY"); sys.exit(1)
PY

echo
echo "== 6. Trim lines named with their sizes written with spaces: corner boards \"5/4 x 6\" are 1 in by 5 1/2 in, exterior casing"
echo "   \"5/4 x 4\" 1 in by 3 1/2 in, \"1 x 8\" 3/4 in by 7 1/4 in, each said to be the line's own; \"Corner boards, cedar\" and"
echo "   \"24 x 36 window casing\" name no size and are drawn 3 1/2 in by 3/4 in, as they were =="
TJ="$T/trim.json"
"$P" new "$TJ" "Trim sizes (not a real job)" >/dev/null
TS="$(made "$("$P" level "$TJ" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
TW="$(made "$("$P" type "$TJ" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
read -r TSOUTH TEAST TNORTH TWEST <<<"$("$P" wall "$TJ" "$TS" "$TW" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
WINT="$(made "$("$P" type "$TJ" window "window 3 ft" --width "3 ft" --height "5 ft" "${K[@]}")")"
DOORT="$(made "$("$P" type "$TJ" door "door 3 ft" --width "3 ft" --height "6 ft 8 in" "${K[@]}")")"
W1="$(made "$("$P" window "$TJ" "$TSOUTH" "$WINT" --offset "18 ft" --sill "2.5 ft" "${K[@]}")")"
DR="$(made "$("$P" door "$TJ" "$TSOUTH" "$DOORT" --offset "6 ft" --sill "0 ft" "${K[@]}")")"
W2="$(made "$("$P" window "$TJ" "$TNORTH" "$WINT" --offset "12 ft" --sill "2.5 ft" "${K[@]}")")"
"$P" line "$TJ" "$TSOUTH" "Corner boards, 5/4 x 6 cedar" corner_board_length --cost-type material --division 6 >/dev/null
"$P" line "$TJ" "$TEAST" "Corner boards, cedar" corner_board_length --cost-type material --division 6 >/dev/null
"$P" line "$TJ" "$W1" "Exterior casing, 5/4 x 4 cedar" casing_length --cost-type material --division 6 >/dev/null
"$P" line "$TJ" "$DR" "Exterior casing, 1 x 8" casing_length --cost-type material --division 6 >/dev/null
"$P" line "$TJ" "$W2" "24 x 36 window casing" casing_length --cost-type material --division 6 >/dev/null
"$P" trim "$TJ" --pieces > "$T/pieces.txt"
grep -F '"Corner boards, 5/4 x 6 cedar"' "$T/pieces.txt" > "$T/p1.txt" || true
grep -F '"Corner boards, cedar"' "$T/pieces.txt" > "$T/p2.txt" || true
grep -F '"Exterior casing, 5/4 x 4 cedar"' "$T/pieces.txt" > "$T/p3.txt" || true
grep -F '"Exterior casing, 1 x 8"' "$T/pieces.txt" > "$T/p4.txt" || true
grep -F '"24 x 36 window casing"' "$T/pieces.txt" > "$T/p5.txt" || true
each() {
    # each "<file>" "<how many>" "<what every one says>" ["<what none says>"]
    local n
    n="$(wc -l < "$1")"
    [ "$n" = "$2" ] || { echo "FAIL: $2 pieces were looked for and $n were found"; cat "$T/pieces.txt"; exit 1; }
    [ "$(grep -cF -- "$3" "$1")" = "$2" ] || { echo "FAIL: not every piece says: $3"; cat "$1"; exit 1; }
    if [ -n "${4:-}" ] && grep -qF -- "$4" "$1"; then echo "FAIL: a piece says: $4"; cat "$1"; exit 1; fi
    printf '    %s pieces: %s\n' "$2" "$3"
}
each "$T/p1.txt" 2 "5 1/2 in wide, 1 in thick (from the line's own words \"5/4x6\": 1 in by 5 1/2 in" "names no size"
each "$T/p3.txt" 4 "3 1/2 in wide, 1 in thick (from the line's own words \"5/4x4\": 1 in by 3 1/2 in" "names no size"
each "$T/p4.txt" 3 "7 1/4 in wide, 3/4 in thick (from the line's own words \"1x8\": 3/4 in by 7 1/4 in" "names no size"
each "$T/p2.txt" 2 "drawn at 3 1/2 in by 3/4 in: the line names no size"
each "$T/p5.txt" 4 "drawn at 3 1/2 in by 3/4 in: the line names no size"

echo
echo "== 7. No quantity and no price moves with the size: the lines price what they did (by hand: corner boards 2 x 9 = 18.00 LF"
echo "   at \$4.00/LF = \$72.00; the window's casing 3 + 3 + 5 + 5 = 16.00 LF at \$3.00/LF = \$48.00; the door's 3 + 2 x 6.6667 ="
echo "   16.33 LF at \$3.00/LF = \$49.00), and the sample whole house's estimate is what it was =="
"$P" set "$TJ" "$TSOUTH" unit_cost '$4.00/LF' --line "Corner boards, 5/4 x 6 cedar" "${K[@]}" >/dev/null
"$P" set "$TJ" "$W1" unit_cost '$3.00/LF' --line "Exterior casing, 5/4 x 4 cedar" "${K[@]}" >/dev/null
"$P" set "$TJ" "$DR" unit_cost '$3.00/LF' --line "Exterior casing, 1 x 8" "${K[@]}" >/dev/null
"$P" export estimate "$TJ" "$T/trim.csv" >/dev/null
python3 - "$T/trim.csv" <<'PY'
import csv, sys
rows = {r["Line"]: r for r in csv.DictReader(open(sys.argv[1]))}
ok = True
for line, q, d in [("Corner boards, 5/4 x 6 cedar", 18.0, 72.0), ("Exterior casing, 5/4 x 4 cedar", 16.0, 48.0), ("Exterior casing, 1 x 8", 16.3333, 49.0)]:
    r = rows.get(line)
    got = (float(r["Quantity"]), float(r["Amount"])) if r else None
    print("    %-32s by hand %8.2f LF %8.2f   said %s" % (line, q, d, "%.2f LF %.2f" % got if got else "nothing"))
    ok = ok and got is not None and abs(got[0] - q) < 1e-3 and abs(got[1] - d) < 0.005
if not ok:
    print("FAIL: a trim line's quantity or dollars is not the hand figure"); sys.exit(1)
PY
"$P" estimate "$T/sixteen.json" > "$T/sixteen.estimate.txt"
# The estimate was a725434ae45676b0 before contract 482E joined it: 482E adds its marks and the line saying what rests on them.
[ "$(sha "$T/sixteen.estimate.txt")" = e40f1f5c4e8e8aff ] || { echo "FAIL: the sample whole house's estimate is not what it was"; exit 1; }
echo "    the sample whole house's estimate: as it was, to the byte"

echo
echo "== What the judge found (call 326). Each line is a corner-board line on the south wall of the 24 ft by 16 ft box of point 6: its"
echo "   two boards, and what the line prices (by hand: 2 x 9 = 18.00 LF at \$4.00/LF = \$72.00, whatever its words) =="
# board "<the line's words>": the line's pieces, one a row, in $T/board.txt; and its quantity and dollars checked against the hand figure.
BASE="$T/board-base.json"
"$P" new "$BASE" "Board words (not a real job)" >/dev/null
BS="$(made "$("$P" level "$BASE" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
BW="$(made "$("$P" type "$BASE" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
BSOUTH="$("$P" wall "$BASE" "$BS" "$BW" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | head -1)"
board() {
    cp "$BASE" "$T/board.json"
    "$P" line "$T/board.json" "$BSOUTH" "$1" corner_board_length --cost-type material --division 6 >/dev/null
    "$P" set "$T/board.json" "$BSOUTH" unit_cost '$4.00/LF' --line "$1" "${K[@]}" >/dev/null
    "$P" trim "$T/board.json" --pieces | grep -F "priced by \"$1\"" > "$T/board.txt" || true
    "$P" export estimate "$T/board.json" "$T/board.csv" >/dev/null
    python3 - "$T/board.csv" "$1" <<'PY2'
import csv, sys
rows = [r for r in csv.DictReader(open(sys.argv[1])) if r["Line"] == sys.argv[2]]
got = (sum(float(r["Quantity"]) for r in rows), sum(float(r["Amount"]) for r in rows))
if len(rows) != 1 or abs(got[0] - 18.0) > 1e-3 or abs(got[1] - 72.0) > 0.005:
    print("FAIL: %r prices %r, not 18.00 LF and $72.00" % (sys.argv[2], got)); sys.exit(1)
PY2
    printf '  "%s": 18.00 LF, $72.00\n' "$1"
}

echo
echo "== 8. A size with feet after it is a sheet's, not lumber's: drawn 3 1/2 in by 3/4 in, the line names no size =="
for words in "Corner boards, 2 x 4 ft panel" "Corner boards, 2 x 4' panel" "Corner boards, 2x4 ft panel"; do
    board "$words"
    each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: the line names no size" "own words \"2x4\""
done

echo
echo "== 9. Two sizes in the words: the first is drawn, 3/4 in by 3 1/2 in from \"1x4\", and the piece says the line also names 5/4x6 =="
board "Corner boards, 1 x 4 over 5/4 x 6"
each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (from the line's own words \"1x4\": 3/4 in by 3 1/2 in (the softwood standard's actual size); the line also names 5/4x6)"

echo
echo "== 10. A size the trade writes that is not one drawn: 3 1/2 in by 3/4 in, saying so in place of \"the line names no size\";"
echo "   \"24 x 36 window casing\" and \"6 x 5/4\" still name no size =="
board "Corner boards, 1 x 2 cedar"
each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: 1x2 is not a size this draws" "names no size"
board "Corner boards, 6/4 x 6"
each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: 6/4x6 is not a size this draws" "names no size"
board "24 x 36 window casing"
each "$T/board.txt" 2 "drawn at 3 1/2 in by 3/4 in: the line names no size" "is not a size this draws"
board "Corner boards, 6 x 5/4"
each "$T/board.txt" 2 "drawn at 3 1/2 in by 3/4 in: the line names no size" "is not a size this draws"

echo
echo "== What the second judge found (call 330), each on the corner-board line of point 8's box =="
echo
echo "== 11. Every size the words name is said: the first drawn is drawn, each other after \"; the line also names\" =="
board "Corner boards, 1x6 over 1x2"
each "$T/board.txt" 2 "5 1/2 in wide, 3/4 in thick (from the line's own words \"1x6\": 3/4 in by 5 1/2 in (the softwood standard's actual size); the line also names 1x2)"
board "Corner boards, 1x2 over 1x6"
each "$T/board.txt" 2 "5 1/2 in wide, 3/4 in thick (from the line's own words \"1x6\": 3/4 in by 5 1/2 in (the softwood standard's actual size); the line also names 1x2)"
board "Corner boards, 1x6 1x2 1x8"
each "$T/board.txt" 2 "(the softwood standard's actual size); the line also names 1x2 and 1x8)"
board "Corner boards, 1x2 over 3x6"
each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: 1x2 is not a size this draws, and a drawing size is in no quantity or price; the line also names 3x6)"

echo
echo "== 12. A figure with more written on it is not a lumber size: 3 1/2 in by 3/4 in, the line names no size; \"Use 1 x 6. Paint.\" is 1x6 =="
for words in "Corner boards, 1 x 6.5" "Corner boards, 1 x 6 1/2" "Corner boards, 1 x 6-1/2" "Corner boards, 1 x 6/4" "Corner boards, 1 x 5/4" "Corner boards, 3/4 x 6 3/4" "Corner boards, 1.2 x 4" "Corner boards, 0.2 x 6"; do
    board "$words"
    each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: the line names no size, and a drawing size is in no quantity or price)"
done
board "Corner boards, Use 1 x 6. Paint."
each "$T/board.txt" 2 "5 1/2 in wide, 3/4 in thick (from the line's own words \"1x6\": 3/4 in by 5 1/2 in (the softwood standard's actual size))"

echo
echo "== 13. The marks a phone types: the prime and the curled single mark are feet, the double prime and the curled double mark inches =="
for words in "Corner boards, 2 x 4 ′" "Corner boards, 2 x 4’ panel"; do
    board "$words"
    each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: the line names no size" "own words"
done
for words in "Corner boards, 1 x 6 ″" "Corner boards, 1 x 6”"; do
    board "$words"
    each "$T/board.txt" 2 "5 1/2 in wide, 3/4 in thick (from the line's own words \"1x6\": 3/4 in by 5 1/2 in"
done

echo
echo "== 14. \"1 by 6\" is 1x6; \"by\" is read only between two figures =="
board "Corner boards, 1 by 6"
each "$T/board.txt" 2 "5 1/2 in wide, 3/4 in thick (from the line's own words \"1x6\": 3/4 in by 5 1/2 in"
board "Corner boards, 5/4 by 6"
each "$T/board.txt" 2 "5 1/2 in wide, 1 in thick (from the line's own words \"5/4x6\": 1 in by 5 1/2 in"
for words in "Corner boards, 2 by 4 ft panel" "Corner boards, stand by 6 boards" "Corner boards, paint by 2 coats"; do
    board "$words"
    each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: the line names no size" "own words"
done

echo
echo "== What the third judge found (call 333), each on the corner-board line of point 8's box =="
echo
echo "== 15. Of three figures in a row the first two are the size =="
for words in "Corner boards, 2 x 2 x 8" "Corner boards, 2 by 2 by 8"; do
    board "$words"
    each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: 2x2 is not a size this draws, and a drawing size is in no quantity or price)" "2x8"
done
board "Corner boards, 1 x 2 x 8"
each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: 1x2 is not a size this draws, and a drawing size is in no quantity or price)" "2x8"
board "Corner boards, 2 x 4 x 8"
each "$T/board.txt" 2 "3 1/2 in wide, 1 1/2 in thick (from the line's own words \"2x4\": 1 1/2 in by 3 1/2 in (the softwood standard's actual size))" "4x8"
board "Corner boards, 1 x 6 x 8"
each "$T/board.txt" 2 "5 1/2 in wide, 3/4 in thick (from the line's own words \"1x6\": 3/4 in by 5 1/2 in (the softwood standard's actual size))"
board "Corner boards, 1x6 over 1x8"
each "$T/board.txt" 2 "(the softwood standard's actual size); the line also names 1x8)"

echo
echo "== 16. More written on a figure, the other ways it is written: no size; a comma and a space, a hyphen and a whole number, a slash and a word are not =="
for words in "Corner boards, 1 x 6,5" "Corner boards, 1 x 6 - 1/2" "Corner boards, 1 x 6 -1/2" "Corner boards, 1 x 6 1 / 2" "Corner boards, 1 x 6 / 4"; do
    board "$words"
    each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: the line names no size, and a drawing size is in no quantity or price)"
done
for words in "Corner boards, 1x6, 5.5 in" "Corner boards, 1x6 - 2 pieces" "Corner boards, 1x6 / painted"; do
    board "$words"
    each "$T/board.txt" 2 "5 1/2 in wide, 3/4 in thick (from the line's own words \"1x6\": 3/4 in by 5 1/2 in (the softwood standard's actual size))"
done

echo
echo "== 17. A whole number written before the first figure: no size; \"5/4 x 6\" is still 1 in by 5 1/2 in =="
for words in "Corner boards, 1-1/4 x 6" "Corner boards, 1 1/4 x 6"; do
    board "$words"
    each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: the line names no size, and a drawing size is in no quantity or price)" "1/4x6"
done
board "Corner boards, 5/4 x 6"
each "$T/board.txt" 2 "5 1/2 in wide, 1 in thick (from the line's own words \"5/4x6\": 1 in by 5 1/2 in (the softwood standard's actual size))"

echo
echo "== What the fourth judge found (call 337) =="
echo
echo "== 18. A number before a thickness by the quarter is a count: the size is read; before a fraction less than one it is a mixed number =="
for words in "Corner boards, 2 5/4x6 boards" "Corner boards, 12 5/4x6" "Corner boards, 3-5/4 x 6"; do
    board "$words"
    each "$T/board.txt" 2 "5 1/2 in wide, 1 in thick (from the line's own words \"5/4x6\": 1 in by 5 1/2 in (the softwood standard's actual size))"
done
board "Corner boards, 2-1/2 x 6"
each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: the line names no size, and a drawing size is in no quantity or price)" "1/2x6"

echo
echo "== 19. A hyphen with a space on each side: \"1 - 1/4 x 6\" is no size; \"2 - 1x6\" is still 1x6 and \"2 - 5/4x6\" is 5/4x6 =="
board "Corner boards, 1 - 1/4 x 6"
each "$T/board.txt" 2 "3 1/2 in wide, 3/4 in thick (drawn at 3 1/2 in by 3/4 in: the line names no size, and a drawing size is in no quantity or price)" "1/4x6"
board "Corner boards, 2 - 1x6"
each "$T/board.txt" 2 "5 1/2 in wide, 3/4 in thick (from the line's own words \"1x6\": 3/4 in by 5 1/2 in (the softwood standard's actual size))"
board "Corner boards, 2 - 5/4x6"
each "$T/board.txt" 2 "5 1/2 in wide, 1 in thick (from the line's own words \"5/4x6\": 1 in by 5 1/2 in (the softwood standard's actual size))"

echo
echo "demos/structure-takeoff.sh: every step passed"
