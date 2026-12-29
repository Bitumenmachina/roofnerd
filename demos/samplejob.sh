#!/usr/bin/env bash
# The sample whole house made the way a job is made (DECISIONS.md call 399, contract 399D; the house, the steps and the
# figures are in demos/samplejob.md, written before it was built). Every name and price is made up.
# Run from the root:  demos/samplejob.sh      BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL. On the program as it was,
# s1 fails (`sixteen <file> --assembled` is refused) and the rest is not run.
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
# The first line of a text, cut short (never `head` under pipefail: call 382).
one() { local x="${1%%$'\n'*}"; echo "${x:0:170}"; }
# One cost line of one thing as the estimate sheet has it, and the lines under it up to the next line: `block <estimate> <path> <line>`.
block() { awk -v t="($2)" -v l="  $3 " '/^[^ ]/ {on=index($0, t) > 0; if (got) exit; next} on && got && /^  [^ ]/ {exit} on && index($0, l) == 1 {got=1} got {print}' <<<"$1"; }
amount_of() { block "$@" | sed -n 1p | grep -oE '\$[0-9,]+\.[0-9]{2}' | tail -n 1; }
hours_of() { block "$@" | sed -n 1p | grep -oE '[0-9,]+(\.[0-9]+)? hr' | sed -n 1p; }
# One row of the price list and the lines under it: `entry <list> <name>`.
entry() { awk -v n="$2  [" 'index($0, n) == 1 {got=1; print; next} got && /^[^ ]/ {exit} got && /^$/ {exit} got {print}' <<<"$1"; }
# A row of the recap: `recap <estimate> <row>`, its first dollar figure.
recap() { awk '/^THE RECAP/ {on=1; next} on' <<<"$1" | grep -E "^  $2 " | sed -n 1p; }
dollars() { grep -oE '\$[0-9,]+\.[0-9]{2}' <<<"$1" | sed -n 1p | tr -d '$,'; }
# A CSV file's rows, one a line, cells parted by "|".
rows() { python3 -I -c 'import csv,sys; [print("|".join(r)) for r in csv.reader(open(sys.argv[1]))]' "$1"; }
# Type a price into a sheet's cell, by the name in its first column: `typed <in> <out> <column> name=price ...`; a
# workbook (.xlsx) is typed into as a yard would, in its own cells (openpyxl).
typed() { python3 -I - "$@" <<'PY'
import csv, sys
src, dst, column, *pairs = sys.argv[1:]
want = dict(p.split("=", 1) for p in pairs)
if src.endswith(".xlsx"):
    import openpyxl
    wb = openpyxl.load_workbook(src); ws = wb.worksheets[0]
    rows = list(ws.iter_rows())
    head = next(i for i, r in enumerate(rows) if any(c.value == column for c in r) and r[0].value in ("What to quote", "Material"))
    at = [c.value for c in rows[head]].index(column)
    for r in rows[head + 1:]:
        if r[0].value in want:
            ws.cell(row=r[0].row, column=at + 1, value=float(want[r[0].value]))
    wb.save(dst)
else:
    rows = list(csv.reader(open(src)))
    head = next(i for i, r in enumerate(rows) if column in r and r and r[0] in ("What to quote", "Material"))
    at = rows[head].index(column)
    for r in rows[head + 1:]:
        if r and r[0] in want:
            r.extend([""] * (at + 1 - len(r)))
            r[at] = want[r[0]]
    csv.writer(open(dst, "w", newline=""), lineterminator="\n").writerows(rows)
PY
}

# ---- s1. The house, priced from the starter; every Material line made of a material of the price list ----
echo "== s1"
J="$T/job.json"
OUT="$("$P" sixteen "$J" --assembled 2>&1)"; RC=$?
if [ $RC != 0 ] || [ ! -s "$J" ]; then fail s1 "sixteen --assembled: exit $RC; $(one "$OUT" | sed "s|$T/||")"; echo; echo "samplejob: s1 fails, and the rest is not run"; exit 1; fi
cp "$J" "$T/fresh.json"
LIST="$("$P" price "$J" list 2>&1)"
# Every Material line's material, from the saved job: none priced by itself, and each a row of the price list.
MADE="$(python3 -I - "$J" <<'PY'
import json, sys
j = json.load(open(sys.argv[1]))
lines = [l for e in j["data"] for l in e.get("attributes", {}).get("pl::cost", {}).get("lines", []) if str(l.get("class", "")).lower() == "material"]
alone = [l["description"] for l in lines if not l.get("made_of")]
print(len(lines), len(alone), "|".join(sorted({l["made_of"] for l in lines if l.get("made_of")})))
print("ALONE:" + "|".join(sorted(set(alone))))
PY
)"
read -r NLINES NALONE NAMES <<<"$(sed -n 1p <<<"$MADE")"
MISSING=""; IFS='|' read -ra EACH <<<"$NAMES"
for m in "${EACH[@]}"; do [ -n "$(entry "$LIST" "$m")" ] || MISSING="$MISSING|$m"; done
check s1 "$([ "$NLINES" -gt 0 ] && [ "$NALONE" = 0 ] && [ -z "$MISSING" ] && [ "${#EACH[@]}" -gt 20 ] && echo yes || echo no)" "$NLINES Material lines, $NALONE priced by themselves (by hand 0; $(sed -n 2p <<<"$MADE" | cut -c1-120)); ${#EACH[@]} materials they are made of, missing from the price list: \"${MISSING#|}\" (by hand none)"

# ---- s2. The recap's Labor has hours and dollars ----
echo "== s2"
EST="$("$P" estimate "$J" 2>&1)"
LABOR="$(recap "$EST" "Labor")"
check s2 "$([ -n "$(dollars "$LABOR")" ] && grep -qE '[0-9.]+ hr' <<<"$LABOR" && [ "$(has "$LABOR" "none")" = no ] && echo yes || echo no)" "the recap: $(tr -s ' ' <<<"$LABOR")"

# ---- s3. The two walls worked by hand ----
echo "== s3"
E=wall-0011; Q=wall-0016
got=""; want=""
for pair in "Studs, 2x6 at 16 in=\$267.15" "Plates, 2x6=\$81.60" "Headers, two 2x10=\$59.25" "Rough sills, 2x6=\$6.02" "Wall sheathing=\$200.12" "Weather barrier=\$54.11" "Batt insulation=\$240.35" "Lap siding=\$811.06" "Stone veneer wainscot, 3 ft=\$2,707.50" "Gypsum board, inside face=\$116.78" "Paint, inside face, two coats=\$55.03" "Frame and sheathe the wall=\$413.25" "Hang the siding=\$305.10"; do
  got="$got $(amount_of "$EST" "$E" "${pair%%=*}")"; want="$want ${pair#*=}"
done
CB="$(block "$EST" "$E" "Corner boards" | sed -n 1p | tr -s ' ')"
CBLF="$(grep -oE '[0-9]+\.[0-9]{2} LF' <<<"$CB" | sed -n 1p | cut -d' ' -f1)"
CBAMT="$(amount_of "$EST" "$E" "Corner boards")"
CBWANT="$(python3 -I -c "import sys; print('\$%.2f' % round(float(sys.argv[1]) * 2.85 + 1e-9, 2))" "${CBLF:-0}")"
check s3a "$([ "$got" = "$want" ] && [ -n "$CBLF" ] && [ "$CBAMT" = "$CBWANT" ] && echo yes || echo no)" "the east wall ($E):$got (by hand$want); corner boards $CBLF LF, $CBAMT (by hand x \$2.85 = $CBWANT)"
H1="$(hours_of "$EST" "$E" "Frame and sheathe the wall") $(hours_of "$EST" "$E" "Hang the siding")"
check s3b "$([ "$H1" = "7.125 hr 5.65 hr" ] && echo yes || echo no)" "the east wall's labor: $H1 (by hand 285 / 40 = 7.125 hr, its outside face since call 511, 169.5 / 30 = 5.65 hr)"
got=""; want=""
for pair in "Studs, 2x4 at 16 in=\$45.65" "Plates, 2x4=\$26.70" "Gypsum board, both sides=\$99.39" "Interior paint, both sides=\$46.83" "Frame the partition=\$104.40"; do
  got="$got $(amount_of "$EST" "$Q" "${pair%%=*}")"; want="$want ${pair#*=}"
done
ZERO="$(amount_of "$EST" "$Q" "Headers, two 2x10")"; SILL="$(block "$EST" "$Q" "Rough sills, 2x4")"
check s3c "$([ "$got" = "$want" ] && [ "$(hours_of "$EST" "$Q" "Frame the partition")" = "1.8 hr" ] && [ -z "$SILL" ] && echo yes || echo no)" "the partition at 24 ($Q):$got (by hand$want); its framing $(hours_of "$EST" "$Q" "Frame the partition") (by hand 108 / 60 = 1.8 hr); its header line \"$ZERO\" (by hand nothing), its rough sill line $([ -z "$SILL" ] && echo "taken off" || echo "still on")"

# ---- s4. The yard's sheet: what a yard sells, in the units it sells them by, no row of 0 ----
echo "== s4"
"$P" export supplier "$J" "$T/quote.csv" >/dev/null 2>&1
"$P" export supplier "$J" "$T/quote.xlsx" >/dev/null 2>&1
SHEET="$(rows "$T/quote.csv")"
HEAD="What to quote|Quantity|Unit|How sure|Note|Unit price"
BODY="$(awk -v h="$HEAD" 'got && /./ {print} $0 == h {got=1}' <<<"$SHEET" | grep -vE '^Not in this list|^\|')"
N="$(grep -c . <<<"$BODY")"
ZEROS="$(awk -F'|' '$2 == "0" || $2 == "0.00" || $2 == "" {print $1}' <<<"$BODY" | tr '\n' ';')"
UNITS="$(cut -d'|' -f3 <<<"$BODY" | sort -u | tr '\n' ' ')"
ODD="$(cut -d'|' -f3 <<<"$BODY" | grep -vxE 'sheet|piece|EA|LF|SF|CY|lb|SQ|roll|bundle|gal|bag|pail' | sort -u | tr '\n' ' ')"
row() { grep -E "^$1\|" <<<"$BODY" | cut -d'|' -f1-3; }
check s4 "$([ "$N" -gt 20 ] && [ -z "$ZEROS" ] && [ -z "$ODD" ] && [ "$(row "Wall sheathing")" = "Wall sheathing|87|sheet" ] && [ "$(row "Plate, 2x6")" = "Plate, 2x6|66|EA" ] && echo yes || echo no)" "$N rows; units $UNITS; rows of 0: \"$ZEROS\" (by hand none); $(row "Wall sheathing") (by hand 2,622 SF x 1.05 / 32 = 86.0346, 87 sheets; 81.9376 and 82 before contract 452B2); $(row "Plate, 2x6") (by hand 66 pieces: the wet walls are 2x6, call 402)"

# ---- s5. Five prices typed on that sheet come back and price the job ----
echo "== s5"
FIVE=("Wall sheathing=20.90" "Plate, 2x6=13.10" "Downspout=70.00" "Door hardware=139.00" "Window unit=1050.00")
BEFORE="$(dollars "$(recap "$EST" "Material")")"
for back in back.csv back.xlsx; do
  typed "$T/quote.${back#back.}" "$T/$back" "Unit price" "${FIVE[@]}"
  JB="$T/s5-$back.json"; cp "$T/fresh.json" "$JB"
  OUT="$("$P" import prices "$JB" "$T/$back" --status Known --source "a yard's prices on our sheet (made up)" 2>&1)"; RC=$?
  echo "$OUT" > "$T/s5-$back.txt"
  AFTER="$(dollars "$(recap "$("$P" estimate "$JB" 2>&1)" "Material")")"
  MOVED="$(python3 -I -c "import sys; print('%.2f' % (float(sys.argv[2]) - float(sys.argv[1])))" "$BEFORE" "$AFTER")"
  check "s5 ($back)" "$([ $RC = 0 ] && [ "$(all "$OUT" "  set: 5" "  not used: 0")" = yes ] && [ "$MOVED" = "-616.02" ] && echo yes || echo no)" "exit $RC; $(grep -E '^  (set|not used):' <<<"$OUT" | tr -s ' ' | tr '\n' ';'); the Material row \$$BEFORE to \$$AFTER, moved $MOVED (by hand -616.02: 66 plates, call 402; the sheathing 86.0346 sheets at -\$0.50, line by line -\$43.02; -613.94 and -\$40.94 before its 5 % waste, contract 452B2)"
done

# ---- s6. Three yards side by side on a framing material ----
echo "== s6"
STUD="$(entry "$LIST" "Stud, 2x6")"
check s6 "$([ "$(all "$STUD" "Cedar Flats Lumber (made up)" "Harlow Building Supply (made up)" "North Fork Millwork (made up)" "\$6.85/EA" "\$7.10/EA" "\$7.25/EA")" = yes ] && echo yes || echo no)" "Stud, 2x6 in the price list: $(tr -s ' ' <<<"$STUD" | tr '\n' '|' | cut -c1-260)"

# ---- s7. How sure an amount is, marked ----
echo "== s7"
FRAME="$(block "$EST" "$Q" "Frame the partition" | sed -n 1p | tr -s ' ')"
KNOWN="$(block "$EST" "$E" "Headers, two 2x10" | sed -n 1p | tr -s ' ')"
WASTED="$(block "$EST" "$E" "Wall sheathing" | sed -n 1p | tr -s ' ')"
KEPT="$(block "$EST" "$(grep -oE '^[^ ].*\((fitting-[0-9]+)\)' <<<"$EST" | grep -oE 'fitting-[0-9]+' | sed -n 1p)" "Fitting, installed" | sed -n 1p | tr -s ' ')"
# Known: a yard's quote on a figure off the drawing (the header stock, 15 LF; the sheathing until contract 452B2 gave it a waste, Assumed:
# its price is the yard's, unmarked, and its amount is marked). The kept lines are the estimator's own, Assumed, and marked (call 402).
check s7 "$([ "$(has "$FRAME" '~$104.40')" = yes ] && [ "$(has "$KNOWN" ' $59.25')" = yes ] && [ "$(has "$KNOWN" '~')" = no ] && [ "$(has "$WASTED" ' $21.40/sheet ~$200.12')" = yes ] && [ "$(has "$KEPT" '~$38.00')" = yes ] && echo yes || echo no)" "Assumed: \"$FRAME\"; Known (a yard's): \"$KNOWN\"; a yard's price on a quantity with waste, Assumed: \"$WASTED\"; a kept line, Assumed: \"$KEPT\""

# ---- s9. The roof framed, the floor not framed twice, the recap as worked by hand (call 402) ----
echo "== s9"
RAF="$(awk '/\[roof plane\]/ {on=1; next} /^[^ ]/ {on=0} on && /^  Rafters, 2x8 at 24 in /' <<<"$EST" | tr -s ' ' | cut -d' ' -f7,10 | sort | tr '\n' ';')"
FR="$(awk '/\[roof plane\]/ {on=1; next} /^[^ ]/ {on=0} on && /^  Frame the roof /' <<<"$EST" | while read -r l; do echo "$(grep -oE '[0-9,]+(\.[0-9]+)? hr' <<<"$l") $(grep -oE '\$[0-9,]+\.[0-9]{2}' <<<"$l" | tail -n 1)"; done | sort | paste -sd';')"
ONROOF="$(awk '/\[roof\]/ {on=1; next} /^[^ ]/ {on=0} on && /^  [^ ]/' <<<"$EST" | grep -c .)"
TWICE="$(grep -c 'counted twice' <<<"$EST")"
FF="$(grep -cE '^  Floor framing ' <<<"$EST")"
# Since call 464 (finishes on the faces), before -> after: Material 125,222.09 -> 125,257.25 (+35.16), Bought whole 582.83 -> 574.51,
# Labor 42,195.62 -> 41,881.53 (759.7489 -> 754.0668 hr), Job cost 354,031.94 -> 353,959.81 (material +35.16, labor -314.09,
# subcontract +206.80), overhead 35,403.19 -> 35,395.98, profit 31,154.81 -> 31,148.46, price 420,589.94 -> 420,504.25.
# Since contract 452B2 (the starter's waste): Material +1,034.02, each line by hand in samplejob.md, round 10.
# Since call 511's first ruling (contract 488F2a): the outside walls' framing and batts on their outside faces, by hand in
# samplejob.md, round 11: Material +36.11, Labor +67.28 (+1.2035 hr), Job cost +103.39, price +122.83.
RW=""; for r in "Material=126,499.31" "Bought whole=484.95" "Labor=41,993.79" "Job cost=355,347.19" "Overhead at 10%=35,534.72" "Profit at 8%=31,270.55" "PRICE=422,152.46"; do RW="$RW $(dollars "$(recap "$EST" "${r%%=*}")")/$(tr -d , <<<"${r#*=}")"; done
RWOK="$(awk '{for (i = 1; i <= NF; i++) {split($i, x, "/"); if (x[1] != x[2]) {print "no"; exit}} print "yes"}' <<<"$RW")"
check s9 "$([ "$RAF" = "14.00 \$257.60;14.00 \$257.60;20.00 \$368.00;20.00 \$368.00;" ] && [ "$FR" = '12.9373 hr $750.36;12.9373 hr $750.36;7.1874 hr $416.87;7.1874 hr $416.87' ] && [ "$ONROOF" = 0 ] && [ "$TWICE" = 0 ] && [ "$FF" = 0 ] && grep -q '756.0469 hr' <<<"$(recap "$EST" "Labor")" && [ "$RWOK" = yes ] && echo yes || echo no)" "the planes' rafters \"$RAF\" (by hand 14, 14, 20, 20 EA; \$257.60, \$257.60, \$368.00, \$368.00); Frame the roof \"$FR\" (by hand 12.9373 hr \$750.36 twice, 7.1874 hr \$416.87 twice); lines on the roof itself $ONROOF, \"counted twice\" $TWICE times (by hand 0 and 0); Floor framing lines $FF (by hand 0); the recap, program/by hand:$RW; Labor $(recap "$EST" "Labor" | grep -oE '[0-9.]+ hr') (by hand 756.0469 hr: 755.2703 and, since contract 488F2, the second floor's 34.25 SF / 45 = 0.7611 and the doors' height 0.0155)"

# ---- s10. The kept lines are there, as sixteen has them, and Assumed (call 402) ----
echo "== s10"
"$P" sixteen "$T/plain.json" >/dev/null 2>&1
PLAIN="$("$P" estimate "$T/plain.json" 2>&1)"
kept_lines() { awk '/^[^ ]/ {t=$0; next} /^  (Fitting, installed|Set and connected|Superintendent, days on site|Site clearing and grading|Driveway and walks|Sauna, prefabricated|Residential elevator, two stops) / {print t "|" $0}' <<<"$1" | grep -E 'fitting-|register|return grille|job-0001' | grep -vE '^(lavatory|water closet|tub|kitchen sink)' | tr -s ' ' | tr -d '~'; }
A_K="$(kept_lines "$EST")"; P_K="$(kept_lines "$PLAIN")"
MARKED="$(awk '/^[^ ]/ {t=$0; next} /^  (Fitting, installed|Set and connected|Superintendent, days on site|Site clearing and grading|Driveway and walks|Sauna, prefabricated|Residential elevator, two stops) / {print t "|" $0}' <<<"$EST" | grep -E 'fitting-|register|return grille|job-0001' | grep -c '~\$')"
check s10 "$([ -n "$A_K" ] && [ "$A_K" = "$P_K" ] && [ "$MARKED" = "$(grep -c . <<<"$A_K")" ] && echo yes || echo no)" "$(grep -c . <<<"$A_K") kept lines, the same quantity, price and amount as sixteen's: $([ "$A_K" = "$P_K" ] && echo yes || echo no); marked Assumed: $MARKED"

# ---- s11. The wet walls are 2x6; paint by the gallon, three materials by the roll (call 402, contract 402L) ----
echo "== s11"
WETS=""; WOK=yes
for w in wall-0017 wall-0052; do
  S6="$(amount_of "$EST" "$w" "Studs, 2x6 at 16 in")"; P6="$(amount_of "$EST" "$w" "Plates, 2x6")"
  LEFT="$(awk -v t="($w)" '/^[^ ]/ {on=index($0, t) > 0; next} on && /^  (Studs, 2x4|Plates, 2x4|Rough sills)/' <<<"$EST" | grep -c .)"
  [ "$S6" = '$68.50' ] && [ "$P6" = '$40.80' ] && [ "$LEFT" = 0 ] || WOK=no
  WETS="$WETS $w: studs $S6, plates $P6, 2x4 or sill lines $LEFT;"
done
BYS=""; for m in "Paint=\$46.00/gal" "Weather barrier=\$175.00/roll" "Underlayment=\$95.00/roll" "Vapor barrier=\$340.00/roll"; do
  [ "$(has "$(entry "$LIST" "${m%%=*}")" "${m#*=}")" = yes ] || WOK=no
  BYS="$BYS $(entry "$LIST" "${m%%=*}" | sed -n 1,2p | tr -s ' ' | tr '\n' ' ' | cut -c1-110);"
done
# The job's weather barrier on the yard's sheet is the eight walls' shares added, not a whole roll a wall (call 408):
# by hand each wall's outside face (call 464), 0.3722 + 0.2811 + 0.4167 + 0.2811 + 0.3244 + 0.2494 + 0.3717 + 0.2494 = 2.546 rolls; with the
# starter's 10 % waste (contract 452B2) 2.8006. Bought whole, once, on that total (call 411): 3 rolls, the Note naming the waste and the 2.8006.
WBROW="$(row "Weather barrier")"; WBNOTE="$(grep -E "^Weather barrier\|" <<<"$BODY" | cut -d'|' -f5)"
[ "$WBROW" = "Weather barrier|3|roll" ] && [ "$WBNOTE" = "900 SF roll; includes 10 % waste; 2.8006 roll worked out" ] || WOK=no
check s11 "$WOK" "the yard's sheet: $WBROW, \"$WBNOTE\" (by hand 2.546 x 1.10 = 2.8006 rolls, the shares added, bought as 3); the wet walls (by hand studs \$68.50, plates \$40.80, no 2x4 or sill line):$WETS the four materials (by hand \$46.00/gal, \$175.00/roll, \$95.00/roll, \$340.00/roll):$BYS"

# ---- s12. The finish trades' labor, and ceilings as their own rows (call 410 point 5 (b), contract 410B; round 7) ----
echo "== s12"
OK=yes
# Each "line=hours=amount" on one thing; an empty hours is a material line.
on_thing() { local w="$1"; shift; local said=""; for x in "$@"; do
  IFS='=' read -r l h a <<<"$x"
  gh="$(hours_of "$EST" "$w" "$l")"; ga="$(amount_of "$EST" "$w" "$l")"
  # Run in $( ): a line off its figure is said with "(off)", and read below.
  [ "$ga" = "$a" ] && { [ -z "$h" ] || [ "$gh" = "$h" ]; } || ga="$ga (off)"
  said="$said $l ${gh:+$gh }$ga;"
done; echo "$said"; }
S_E="$(on_thing wall-0011 "Gypsum board, inside face==\$116.78" "Insulate the wall=1.6867 hr=\$80.96" "Hang and finish the board=7.975 hr=\$446.60" "Paint the inside face=2.3925 hr=\$124.41")"
S_Q="$(on_thing wall-0016 "Hang and finish the board=6.7875 hr=\$380.10" "Paint the partition=2.0363 hr=\$105.89")"
S_L="$(on_thing room-0039 "Ceiling board==\$300.06" "Ceiling paint, two coats==\$141.39" "Hang and finish the ceiling=24.5888 hr=\$1,376.97" "Paint the ceiling=7.684 hr=\$399.57" "Lay the flooring=24.5888 hr=\$1,376.97")"
S_B="$(on_thing room-0041 "Ceiling board==\$26.13" "Ceiling paint, two coats==\$12.31" "Hang and finish the ceiling=2.1416 hr=\$119.93" "Paint the ceiling=0.6692 hr=\$34.80" "Lay the flooring=4.4616 hr=\$249.85")"
S_K="$(on_thing room-0040 "Set the cabinets and tops=16 hr=\$896.00")"
grep -qF "(off)" <<<"$S_E$S_Q$S_L$S_B$S_K" && OK=no
# The living room's board in whole sheets; every new labor line marked Assumed (~) on its amount.
SHEETS="$(block "$EST" room-0039 "Ceiling board" | sed -n 1p | grep -oE '[0-9.]+ sheets?' | sed -n 1p)"
[ "$SHEETS" = "21.1310 sheets" ] || OK=no
UNMARKED="$(grep -E '^  (Insulate the wall|Hang and finish the board|Paint the inside face|Paint the partition|Hang and finish the ceiling|Paint the ceiling|Lay the flooring|Set the cabinets and tops) ' <<<"$EST" | grep -vc '~\$')"
NEWLAB="$(grep -cE '^  (Insulate the wall|Hang and finish the board|Paint the inside face|Paint the partition|Hang and finish the ceiling|Paint the ceiling|Lay the flooring|Set the cabinets and tops) ' <<<"$EST")"
[ "$UNMARKED" = 0 ] && [ "$NEWLAB" = 71 ] || OK=no
OLD="$(grep -cE '^  (Ceiling, gypsum board and paint|Gypsum board, hung and finished) ' <<<"$EST")"
[ "$OLD" = 0 ] || OK=no
GB="$(row "Gypsum board")"; PT="$(row "Paint")"; CR="$(grep -c '^Ceiling, gypsum board and paint|' <<<"$BODY")"
[ "$GB" = "Gypsum board|222|sheet" ] && [ "$PT" = "Paint|33|gal" ] && [ "$CR" = 0 ] || OK=no
check s12 "$OK" "the east wall (wall-0011):$S_E (by hand 239.25 x 1.10 / 32 = 8.2242 sheets \$116.78; 1.6867 hr \$80.96; 7.975 hr \$446.60; 2.3925 hr \$124.41); the partition at 24 (wall-0016):$S_Q (by hand 6.7875 hr \$380.10; 2.0363 hr \$105.89); the living room (room-0039):$S_L board $SHEETS (by hand 614.7188 x 1.10 / 32 = 21.1310 sheets \$300.06; \$141.39; 24.5888 hr \$1,376.97; 7.684 hr \$399.57; 24.5888 hr \$1,376.97); the bath (room-0041):$S_B (by hand 1.8404 sheets \$26.13; \$12.31; 2.1416 hr \$119.93; 0.6692 hr \$34.80; 4.4616 hr \$249.85); the kitchen (room-0040):$S_K (by hand 16 hr \$896.00); new labor lines $NEWLAB, not marked Assumed $UNMARKED (by hand 71 and 0); old ceiling or board lines $OLD (by hand 0); the yard's sheet: $GB, $PT, ceiling rows $CR (by hand 222 sheets; 33 gal: 32.2692 bought whole, calls 411 and 464; 0)"

# ---- s13. The roof's members, waste, and what a finisher buys beside the board (call 410 point 5 (c), contract 410C; round 8) ----
echo "== s13"
OK=yes
S_R="$(on_thing ridge-0085 "Ridge board, 2x10==\$30.00" "Ridge cap and vent==\$174.00")"
S_H="$(on_thing hip-0081 "Hip rafter, 2x10==\$56.25" "Hip cap==\$288.00")"
STEEL="$(grep -cE '^  Steel ridge beam ' <<<"$EST")"; HIPS="$(grep -cE '^  Hip rafter, 2x10 ' <<<"$EST")"
[ "$STEEL" = 0 ] && [ "$HIPS" = 4 ] || OK=no
S_W="$(on_thing room-0039 "Hardwood flooring==\$5,034.55" "Underlayment paper==\$71.31")$(on_thing room-0041 "Tile flooring==\$376.92" "Thinset mortar==\$15.12" "Grout==\$6.66")$(on_thing floor-0009 "Concrete, 4 in slab==\$2,468.81")"
WQ="$(block "$EST" room-0039 "Hardwood flooring" | sed -n 1p | grep -oE '[0-9,]+\.[0-9]+ SF' | sed -n 1p) $(block "$EST" room-0041 "Tile flooring" | sed -n 1p | grep -oE '[0-9,]+\.[0-9]+ SF' | sed -n 1p) $(block "$EST" floor-0009 "Concrete, 4 in slab" | sed -n 1p | grep -oE '[0-9,]+\.[0-9]+ CY' | sed -n 1p)"
[ "$WQ" = "645.4547 SF 58.8930 SF 14.9625 CY" ] || OK=no
S_E="$(on_thing wall-0011 "Joint compound==\$10.87" "Joint tape==\$1.70" "Board screws==\$3.88" "Primer, one coat==\$21.88")"
S_Q="$(on_thing wall-0016 "Joint compound, both sides==\$9.25" "Joint tape, both sides==\$1.45" "Board screws, both sides==\$3.30" "Primer, both sides, one coat==\$18.62")"
S_C="$(on_thing room-0039 "Joint compound==\$27.93" "Joint tape==\$4.37" "Board screws==\$9.96" "Primer, one coat==\$56.20")"
grep -qF "(off)" <<<"$S_R$S_H$S_W$S_E$S_Q$S_C" && OK=no
# What each orders, from the wall's own figures (`show`, to four places: the estimate sheet prints a figure within half a
# thousandth of two places at two, 0.6696 lb as 0.67).
SHOWN="$("$P" show "$J" wall-0011)"
EQ="$(for l in "Joint compound" "Joint tape" "Board screws" "Primer, one coat"; do grep -F "to order: $l " <<<"$SHOWN" | sed -n 1p | sed "s/.*to order: $l *//"; done | paste -sd';')"
[ "$EQ" = "0.4998 pail;0.3541 roll;0.646 lb;0.6836 gal" ] || EQ="$EQ (off)"
grep -qF "(off)" <<<"$EQ" && OK=no
# The yard's sheet, how much is in a roll, a pail and a bag first (call 542): what is sold whole bought whole on the job's total, its figure in the Note; the rest as worked out.
yard() { local r n; r="$(row "$1")"; n="$(grep -E "^$1\|" <<<"$BODY" | cut -d'|' -f5)"; case "${n%%;*}" in *" roll" | *" pail" | *" bag") echo "$r|$n" ;; *) echo "$r|${n%%;*}" ;; esac; }
YS="$(for m in "Joint compound" "Joint tape" "Board screws" "Primer" "Thinset mortar" "Grout" "Underlayment paper" "Ridge board, 2x10" "Hip rafter, 2x10" "Concrete, 4 in slab"; do yard "$m"; done | paste -sd';')"
YW='Joint compound|14|pail|4.5 gal pail; 13.4822 pail worked out;Joint tape|10|roll|250 ft roll; 9.5518 roll worked out;Board screws|17.43|lb|;Primer|19|gal|18.4403 gal worked out;Thinset mortar|2|bag|50 lb bag; 1.8826 bag worked out;Grout|1|bag|25 lb bag; 0.9041 bag worked out;Underlayment paper|4|roll|500 SF roll; 3.9117 roll worked out;Ridge board, 2x10|12|LF|12 ft;Hip rafter, 2x10|90|LF|over 20 ft: ask the yard;Concrete, 4 in slab|15|CY|includes 5 % waste'
[ "$YS" = "$YW" ] || OK=no
check s13 "$OK" "the ridge (ridge-0085):$S_R steel beam lines $STEEL (by hand \$30.00, \$174.00, none); a hip (hip-0081):$S_H hip rafter lines $HIPS (by hand \$56.25, \$288.00, 4); with waste:$S_W $WQ (by hand 645.4547 SF \$5,034.55, paper 1.2294 roll \$71.31; 58.8930 SF \$376.92, thinset \$15.12, grout \$6.66; 14.9625 CY \$2,468.81, exact on the line since contract 410D); the east wall:$S_E $EQ (by hand 239.25 x 0.002088889 = 0.4998 pail \$10.87; 239.25 x 0.00148 = 0.3541 roll \$1.70; 0.646 lb \$3.88; 0.6836 gal \$21.88); the partition at 24:$S_Q (by hand 0.4254 pail \$9.25; 0.3014 roll \$1.45; \$3.30; \$18.62); the living room's ceiling:$S_C (by hand 1.2841 pail \$27.93; 0.9098 roll \$4.37; \$9.96; \$56.20); the yard's sheet: $YS (by hand $YW)"

# ---- s14. The slab's yards exact on the line; each plane's sheathing with its waste (contract 410D points 5 and 6; round 9) ----
echo "== s14"
OK=yes
S_S="$(on_thing floor-0009 "Gravel base, 4 in==\$541.50" "Concrete, 4 in slab==\$2,468.81")"
SQ="$(block "$EST" floor-0009 "Gravel base, 4 in" | sed -n 1p | grep -oE '[0-9,]+\.[0-9]+ CY' | sed -n 1p) $(block "$EST" floor-0009 "Concrete, 4 in slab" | sed -n 1p | grep -oE '[0-9,]+\.[0-9]+ CY' | sed -n 1p)"
[ "$SQ" = "14.25 CY 14.9625 CY" ] || OK=no
S_P=""; for x in "plane-0073=15.5651=\$367.34" "plane-0074=8.6473=\$204.08" "plane-0075=15.5651=\$367.34" "plane-0076=8.6473=\$204.08"; do
  IFS='=' read -r pl sh am <<<"$x"
  B="$(block "$EST" "$pl" "Roof sheathing")"; L1="$(sed -n 1p <<<"$B")"
  GOTSH="$(grep -oE '[0-9.]+ sheets?' <<<"$L1" | sed -n 1p)"; GOTAM="$(amount_of "$EST" "$pl" "Roof sheathing")"
  { [ "$GOTSH" = "$sh sheets" ] && [ "$GOTAM" = "~$am" -o "$GOTAM" = "$am" ] && [ "$(has "$L1" "~$am")" = yes ] && [ "$(has "$B" "includes 10% waste")" = yes ]; } || GOTAM="$GOTAM (off)"
  S_P="$S_P $pl $GOTSH $GOTAM;"
done
grep -qF "(off)" <<<"$S_S$S_P" && OK=no
YS="$(for m in "Gravel base, 4 in" "Concrete, 4 in slab" "Roof sheathing"; do r="$(row "$m")"; n="$(grep -E "^$m\|" <<<"$BODY" | cut -d'|' -f5)"; echo "$r|$n"; done | paste -sd';')"
YW='Gravel base, 4 in|15|CY|14.25 CY worked out;Concrete, 4 in slab|15|CY|includes 5 % waste; 14.9625 CY worked out;Roof sheathing|49|sheet|4x8, 7/16 in; includes 10 % waste; 48.4248 sheet worked out'
[ "$YS" = "$YW" ] || OK=no
BW="$(awk '/^  Bought whole /{on=1; print; next} on && / worked out$/ {print; next} on {exit}' <<<"$EST")"
BWS="$(grep -E 'Gravel base, 4 in:|Concrete, 4 in slab:|Roof sheathing:' <<<"$BW" | tr -s ' ' | sed 's/^ //' | paste -sd';')"
[ "$BWS" = '~+$28.50 Gravel base, 4 in: 15 CY, 14.25 worked out;~+$6.19 Concrete, 4 in slab: 15 CY, 14.9625 worked out;~+$13.57 Roof sheathing: 49 sheets, 48.4248 worked out' ] && [ "$(has "$(sed -n 1p <<<"$BW")" "17 materials sold whole")" = yes ] || OK=no
DV="$(for d in "2 Site Construction" "3 Concrete" "6 Wood and Plastics"; do grep -E "^ +$d " <<<"$EST" | grep -oE '\$[0-9,]+\.[0-9]{2}' | sed -n 1p; done | paste -sd';')"
[ "$DV" = '$19,860.86;$16,121.00;$30,314.51' ] || OK=no
check s14 "$OK" "the slab (floor-0009):$S_S $SQ (by hand 40.5 x 28.5 = 1,154.25 SF / 81 = 14.25 CY x \$38 = \$541.50; x 1.05 = 14.9625 CY x \$165 = \$2,468.81); the planes' sheathing:$S_P (by hand x 1.10 / 32: 15.5651 sheet \$367.34, 8.6473 sheet \$204.08, Assumed, includes 10 % waste); the yard's sheet: $YS (by hand $YW); bought whole: $BWS (by hand \$28.50, \$6.19, \$13.57; 17 materials); divisions 2, 3, 6: $DV (by hand \$19,860.86, \$16,121.00, \$30,314.51)"

# ---- s8. Nothing else moved ----
echo "== s8"
"$P" sixteen "$T/s.json" >/dev/null 2>&1
"$P" house "$T/h.json" >/dev/null 2>&1
"$P" sample "$T/m.json" >/dev/null 2>&1
SUM="$(sha256sum "$T/s.json" | cut -c1-16)"; HSUM="$(sha256sum "$T/h.json" | cut -c1-16)"; MSUM="$(sha256sum "$T/m.json" | cut -c1-16)"
# house and sample as the program wrote them before call 399 (read off the program at 001509e0).
# Since call 511 the sample whole house is ea720735ebadb007 (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before) and the house efebf6f7f9608e04 (c464070a6da5a785 before contract 488F2, 12dabb71be394d59 before): the eave height of their roof.
check s8 "$([ "$SUM" = ea720735ebadb007 ] && [ "$HSUM" = efebf6f7f9608e04 ] && [ "$MSUM" = eb238df5e295339f ] && echo yes || echo no)" "(sha256 begins) sixteen with no flag $SUM, was ea720735ebadb007; house $HSUM, was efebf6f7f9608e04; sample $MSUM, was eb238df5e295339f"

# ---- s15. The ten lines worked by hand, and the five clashes the sample means to show (contract 488F2) ----
echo "== s15"
while IFS='|' read -r thing line quantity amount; do
  L="$(block "$EST" "$thing" "$line" | sed -n 1p | tr -s ' ')"
  check s15 "$([ "$(has "$L" "$quantity ")" = yes ] && [ "$(amount_of "$EST" "$thing" "$line")" = "$amount" ] && echo yes || echo no)" "$thing:$L (by hand $quantity, $amount)"
done <<'TEN'
floor-0009|Excavation and grading|1,154.25 SF|$2,135.36
floor-0009|Gravel base, 4 in|14.25 CY|$541.50
floor-0009|Concrete, 4 in slab|14.9625 CY|$2,468.81
floor-0009|Place and finish concrete|1,154.25 SF|$2,770.20
floor-0044|Subfloor|37.8738 sheets|$1,382.39
floor-0044|Floor joists, 2x10 at 16 in|32.00 EA|$793.60
wall-0010|Gypsum board, inside face|11.1719 sheets|$158.64
wall-0011|Gypsum board, inside face|8.2242 sheets|$116.78
duct-0119|Ductwork, installed|12.20 LF|$219.60
fitting-0259|Fitting, installed|1.00 EA|$38.00
TEN
HARD="$("$P" clashes "$J" | awk '/^Hard clashes/ {on=1; print; next} on && /^[^ ]/ {exit} on' | sed -E 's/ \[[^]]*\]//g; s/: overlap.*//; s/^[ ~]+//')"
WANTH="Hard clashes: 5 (2 Known, 3 to verify)
first-floor trunk, west, piece 2 of 3 and soil stack
riser to the attic, piece 2 of 2 and vent through the roof
Return grille, 20 × 20 (return grille, first floor) and cold main to the baths, piece 2 of 2
water service, piece 4 of 4 and waste from the kitchen sink, piece 2 of 3
waste from tub 2, piece 1 of 3 and first-floor lights, piece 2 of 4"
check s15 "$([ "$HARD" = "$WANTH" ] && echo yes || echo no)" "the clashes: $(paste -sd';' <<<"$HARD")"

echo
if [ $FAILS = 0 ]; then echo "samplejob: every point passes"; else echo "samplejob: $FAILS points fail"; exit 1; fi
