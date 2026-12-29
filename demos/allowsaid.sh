#!/usr/bin/env bash
# An allowance never puts a wrong figure in a price unsaid (DECISIONS.md call 480): the jobs, the points and the figures
# by hand are in demos/allowsaid.md, written before it was built. Drawn from an empty job at the command line; every
# price is made up.
# Run from the root:  demos/allowsaid.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4 $2" || check "$1" no "$4 $2, by hand $3"; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3 (it says: $(tr '\n' '|' <<<"$2" | cut -c1-260))"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
row() { awk -v n="  $2 " '/^THE RECAP/ {on=1} on && index($0, n) == 1 {sub(n, ""); print $1; exit}' <<<"$1"; }
K=(--status Known --source made-up)
# The job cost (and with $4 the price), as the estimate has them.
costs() { EST="$("$P" estimate "$J" 2>&1)"; is "$1" "$(row "$EST" "Job cost")" "$2" "$3: the job cost is"; [ -z "${4:-}" ] || is "$1" "$(row "$EST" "PRICE")" "$4" "$3: the price is"; }
price_line() { "$P" set "$J" "$1" unit_cost "$3" --line "$2" "${K[@]}" 2>&1; }
line() { local n=(); [[ "$3" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); "$P" line "$J" "$1" "$2" "$3" "${n[@]}" --cost-type "${4:-material}" --division "${5:-7}" 2>&1; }
allow() { "$P" set "$J" "$1" allowance "$2" "${K[@]}" 2>&1; }
begin() { J="$T/$1.json"; "$P" new "$J" "Made-up" >/dev/null; LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"; TYPE="$(first "$("$P" type "$J" wall "Out 6" --thickness "6 in" "${K[@]}")")"; "$P" set "$J" job-0001 overhead 10 "${K[@]}" >/dev/null; "$P" set "$J" job-0001 profit 10 "${K[@]}" >/dev/null; }
wall() { first "$("$P" wall "$J" "$LEVEL" "$TYPE" --points "$1" --height "9 ft" "${K[@]}")"; }
# Wall 1 at $24.00 and wall 2 by its Cladding: 4,320.00 + 540.00.
walls() { begin "$1"; W1="$(wall "0,0 20,0")"; W2="$(wall "0,30 10,30")"; allow "$W1" 24 >/dev/null; line "$W2" Cladding net_area >/dev/null; price_line "$W2" Cladding 6 >/dev/null; }
# The box: floor 1 on the walls' center lines, 864 SF, and Den inside them, 834.25 SF.
box() { begin "$1"; "$P" wall "$J" "$LEVEL" "$TYPE" --points "0,0 36,0 36,24 0,24 0,0" --height "9 ft" "${K[@]}" >/dev/null
  FT="$(first "$("$P" type "$J" floor "Wood floor 12" --thickness "12 in" "${K[@]}")")"; FLOOR="$("$P" floor "$J" "$LEVEL" "$FT" --points "0,0 36,0 36,24 0,24" "${K[@]}" | grep -oE 'floor-[0-9]{4}' | head -1)"
  DEN="$("$P" room "$J" "$LEVEL" Den --at 6,8 "${K[@]}" | grep -oE 'room-[0-9]{4}' | head -1)"; }
oak_floor() { line "$FLOOR" Oak plan_area material 9 >/dev/null; price_line "$FLOOR" Oak 9; }
oak_den() { line "$DEN" Oak floor_area material 9 >/dev/null; price_line "$DEN" Oak 9; }
roof_at() { "$P" roof "$J" "$1" --points "$2" --pitch 6:12 --eave-height "${3:-9 ft}" ${4:-} "${K[@]}" 2>&1; }
roof() { begin "$1"; OUT="$(roof_at "Main roof" "0,0 40,0 40,24 0,24")"; ROOF="$(first "$OUT")"; mapfile -t PLANES < <("$P" show "$J" | grep -oE 'plane-[0-9]{4}' | sort -u); }
planes() { for p in "${PLANES[@]}"; do allow "$p" "$1" >/dev/null; done; }
# The text of every cell of a workbook, a tab after the last.
cells() { python3 -c 'import sys,zipfile,re,html
z=zipfile.ZipFile(sys.argv[1])
for n in z.namelist():
    if n.endswith(".xml"): print(html.unescape(re.sub(r"<[^>]+>", "\n", z.read(n).decode("utf-8","replace"))))' "$1"; }

echo "== a1. The same floor on the floor and on the room over it"
box a1; oak_floor >/dev/null; costs a1 '$7,776.00' "Oak on the floor"
hasnt a1 "$EST" "counted twice"
S="$(oak_den)"; costs a1 '$15,284.25' "and on Den"
SAID='counted twice: Oak on floor 1 ($7,776.00) and Oak on Den ($7,508.25) are over the same floor: both are in the price; take one of the two off'
has a1 "$S" "$SAID"; has a1 "$EST" "$SAID"; has a1 "$("$P" price "$J")" "$SAID"
cp "$J" "$T/a1.twice"
S="$(allow "$FLOOR" 12)"; costs a1 '$17,876.25' "the floor at its allowance, Den by its line"
SAID='may be counted twice: floor 1'"'"'s allowance ($10,368.00) and Den'"'"'s lines ($7,508.25) are over the same floor: both are in the price; if they are the same work, take one of the two off'
has a1 "$S" "$SAID"; has a1 "$EST" "$SAID"
cp "$J" "$T/a1.mixed"
S="$(allow "$DEN" 30)"; costs a1 '$35,395.50' "both at allowances"
SAID='floor 1'"'"'s allowance ($10,368.00) and Den'"'"'s ($25,027.50) are over the same floor: both are in the price; if they are the same work, take one of the two off'
has a1 "$S" "$SAID"; has a1 "$EST" "$SAID"
S="$("$P" set "$J" "$FLOOR" carry lines 2>&1)"; costs a1 '$32,803.50' "the floor by its line, Den at its allowance"
SAID='may be counted twice: Oak on floor 1 ($7,776.00) and Den'"'"'s allowance ($25,027.50) are over the same floor'
has a1 "$S" "$SAID"; has a1 "$EST" "$SAID"
# Framing under a finish is two things, each by its lines, and is not said.
box a1b; line "$FLOOR" Joists plan_area material 6 >/dev/null; price_line "$FLOOR" Joists 5 >/dev/null; S="$(oak_den)"
hasnt a1 "$S$("$P" estimate "$J")" "twice"

echo "== a2. An allowance on what comes down, or is there already"
walls a2; costs a2 '$4,860.00' "both new"
S="$("$P" mark "$J" "$W1" demolish "${K[@]}" 2>&1)"; costs a2 '$540.00' "wall 1 to demolish" '$653.40'
has a2 "$S" "wall 1's allowance of \$4,320.00 is in no total: wall 1 is to demolish, and an allowance is for new work"
has a2 "$S" 'the job cost was $4,860.00 and is now $540.00'
has a2 "$EST" "left out of the job cost, and of everything taken on it: 1 allowance"
has a2 "$EST" "wall 1's allowance of \$4,320.00 is in no total"
S="$("$P" proposal "$J" 2>&1)"; hasnt a2 "$S" "4,320"; hasnt a2 "$S" "Allowance"; has a2 "$S" '$653.40'
"$P" export estimate "$J" "$T/a2.csv" >/dev/null 2>&1; has a2 "$(cat "$T/a2.csv")" "wall 1's allowance of \$4,320.00 is in no total"
"$P" mark "$J" "$W1" new "${K[@]}" >/dev/null 2>&1; costs a2 '$4,860.00' "new again" '$5,880.60'
S="$("$P" mark "$J" "$W1" existing "${K[@]}" 2>&1)"; costs a2 '$540.00' "existing to remain" '$653.40'
has a2 "$S" "wall 1's allowance of \$4,320.00 is in no total: wall 1 is existing to remain, and an allowance is for new work"
"$P" mark "$J" "$W1" new "${K[@]}" >/dev/null 2>&1; line "$W1" Trim net_area >/dev/null; price_line "$W1" Trim 2 >/dev/null
S="$("$P" mark "$J" "$W1" demolish --keep "${K[@]}" 2>&1)"; costs a2 '$540.00' "to demolish, its line kept"
has a2 "$S" "its 1 cost line kept, in no total"; hasnt a2 "$S" "kept and priced"
# Carried by its line, the line is work done to it, and is priced: 180 x 2.00.
"$P" set "$J" "$W1" carry lines >/dev/null 2>&1; costs a2 '$900.00' "carried by its line, 360.00 of work done to it"
# The only priced thing of a job: nothing is in the price, and what is not is said.
begin a2b; W1="$(wall "0,0 20,0")"; allow "$W1" 24 >/dev/null; "$P" mark "$J" "$W1" demolish "${K[@]}" >/dev/null 2>&1
has a2 "$("$P" estimate "$J")" "wall 1's allowance of \$4,320.00 is in no total"

echo "== a3. The same roof drawn twice"
roof a3; planes 10; costs a3 '$10,733.12' "one roof"
SAID="Main roof is already on this outline at this eave height: a second roof there would be counted twice"
has a3 "$(roof_at "Roof again" "0,0 40,0 40,24 0,24")" "$SAID"
has a3 "$(roof_at "Roof again" "40,24 0,24 0,0 40,0")" "$SAID"
has a3 "$(roof_at "Roof again" "0,0 0,24 40,24 40,0")" "$SAID"
costs a3 '$10,733.12' "still one"
has a3 "$(roof_at "Upper roof" "0,0 40,0 40,24 0,24" "18 ft")" "Main roof is already over 960 SF of this ground"
S="$(roof_at "Upper roof" "0,0 40,0 40,24 0,24" "18 ft" --over)"; UP="$(first "$S")"; has a3 "$S" "solved from its footprint"
has a3 "$("$P" set "$J" "$UP" eave_height "9 ft" "${K[@]}" 2>&1)" "$SAID"
S="$(roof_at "Porch" "0,0 40,0 40,12 0,12" "9 ft" --over)"; has a3 "$S" "solved from its footprint"

echo "== a4. Hip to gable and back"
roof a4; planes 10; costs a4 '$10,733.12' "the hip, four planes"
S="$("$P" set "$J" "$ROOF" edge:3 gable "${K[@]}" 2>&1)"; costs a4 '$10,733.14' "a gable at edge 3"
has a4 "$S" "'s allowance went with it: \$3,756.59 is out of the job cost."; has a4 "$S" "plane 3's allowance"
has a4 "$S" 'the job cost was $10,733.12 and is $10,733.14'
hasnt a4 "$S" "is new, and nothing is priced on it"
S="$("$P" set "$J" "$ROOF" edge:3 6:12 "${K[@]}" 2>&1)"; costs a4 '$6,976.53' "the hip again"
has a4 "$S" "is new, and nothing is priced on it"
has a4 "$S" 'the job cost was $10,733.14 and is $6,976.53'

echo "== a5. The planes at an allowance and a roof line by a number"
roof a5; planes 10; line "$ROOF" Roofing 10.73 subcontract 7 >/dev/null; S="$(price_line "$ROOF" Roofing 450)"
costs a5 '$15,561.62' "both"
SAID='may be counted twice: Main roof'"'"'s Roofing ($4,828.50) and the allowances of plane 1, plane 2 and 2 more ($10,733.12) are on the same roof: both are in the price; if they are the same work, take one of the two off'
has a5 "$S" "$SAID"; has a5 "$EST" "$SAID"; has a5 "$("$P" price "$J")" "$SAID"
cp "$J" "$T/a5.json"
# Whatever the line is measured by: a gutter by the length of the eaves, 128 LF x 9.00.
roof a5b; planes 10; line "$ROOF" Gutter eave_length subcontract 7 >/dev/null; S="$(price_line "$ROOF" Gutter 9)"; has a5 "$S" "may be counted twice: Main roof's Gutter (\$1,152.00) and the allowances of plane 1, plane 2 and 2 more"
# The planes by their own lines, and the gutter: two works, and nothing is said.
roof a5c; for p in "${PLANES[@]}"; do line "$p" Shingles surface_area >/dev/null; price_line "$p" Shingles 4 >/dev/null; done; line "$ROOF" Gutter eave_length subcontract 7 >/dev/null; S="$(price_line "$ROOF" Gutter 9)"; hasnt a5 "$S$("$P" estimate "$J")" "twice"

echo "== a6. Said wherever the price goes out"
for from in a1.twice a1.mixed a5.json; do
  J="$T/$from"; for ext in csv xlsx; do rm -f "$T/out.$ext" "$T/pm.$ext"; "$P" export estimate "$J" "$T/out.$ext" >/dev/null 2>&1; "$P" export pm "$J" "$T/pm.$ext" >/dev/null 2>&1; done
  for f in out pm; do has "a6 $from $f.csv" "$(cat "$T/$f.csv" 2>&1)" "counted twice: "; has "a6 $from $f.xlsx" "$(cells "$T/$f.xlsx" 2>&1)" "counted twice: "; done
  "$P" proposal "$J" >"$T/page.txt" 2>"$T/told.txt"; has "a6 $from proposal" "$(cat "$T/told.txt")" "something twice: "; hasnt "a6 $from proposal, the page" "$(cat "$T/page.txt")" "twice"
  S="$("$P" export owner "$J" "$T/$from.pdf" 2>&1)"; has "a6 $from export owner" "$S" "something twice: "
  S="$("$P" export page "$J" "$T/$from.html" --for owner 2>&1)"; has "a6 $from export page" "$S" "something twice: "; hasnt "a6 $from export page, the page" "$(cat "$T/$from.html" 2>&1)" "counted twice"
done
# A price with nothing in it twice says nothing.
J="$T/a4.json"; S="$("$P" proposal "$J" 2>&1)$("$P" export page "$J" "$T/a4.html" --for owner 2>&1)"; hasnt a6 "$S" "twice"

echo "== a7. The estimate brought back as a prior estimate"
for ext in xlsx csv; do
  J="$T/a7$ext.json"; cp "$T/a1.mixed" "$J"; costs "a7 $ext" '$17,876.25' "the floor at its allowance, Den by its line"
  "$P" export estimate "$J" "$T/a7.$ext" >/dev/null 2>&1
  "$P" import prior "$J" "$T/a7.$ext" --status Assumed --source "made-up" >/dev/null 2>&1
  S="$("$P" compare "$J" 2>&1)"
  has "a7 $ext" "$S" 'add to $17,876.25'; has "a7 $ext" "$S" "IN THIS JOB AND NOT IN THE PRIOR ESTIMATE: 0"; has "a7 $ext" "$S" "IN THE PRIOR ESTIMATE AND NOT IN THIS JOB: 0"
  has "a7 $ext" "$S" 'amount ~+$0.00'; LESS="$(grep "less the prior" <<<"$S" | grep -oE '[-+]\$?[0-9][0-9,.]*' | grep -vE '^[-+]\$?0\.00$' | tr '\n' ' ')"; is "a7 $ext" "${LESS:-none}" none "what differs is"
done
S="$(python3 tools/workbook.py "$T/a7.xlsx" --set Estimate "floor 1" Allowance 13 2>&1)"; has a7 "$S" "its amount 10368.00 is now 11232.00"; has a7 "$S" "Recap!Job cost = 18740.25"
# An allowance taken off after the prior was written is named on the prior's side.
"$P" set "$J" "$FLOOR" allowance off >/dev/null 2>&1; S="$("$P" compare "$J" 2>&1)"; has a7 "$S" "Allowance, floor 1"; has a7 "$S" "IN THE PRIOR ESTIMATE AND NOT IN THIS JOB: 1"

echo "== a8. The yards side by side under an allowance"
walls a8; "$P" material "$J" "Fiber siding" SF >/dev/null; "$P" set "$J" "Fiber siding" price 6 "${K[@]}" >/dev/null
"$P" set "$J" "Fiber siding" quote 5 --supplier "Yard A" "${K[@]}" >/dev/null; "$P" set "$J" "Fiber siding" quote 5.50 --supplier "Yard B" "${K[@]}" >/dev/null
line "$W1" Siding net_area >/dev/null; "$P" set "$J" "$W1" made_of "Fiber siding" --line Siding >/dev/null
costs a8 '$4,860.00' "the allowance and Cladding"
NOT="$(sed -n '/^SUPPLIERS, SIDE BY SIDE: NOT IN THE PRICE/,$p' <<<"$EST")"
for x in "wall 1: Siding" "Yard A" "Yard B" '$1,080.00' '$900.00' '$990.00'; do has a8 "$NOT" "$x"; done
rm -f "$T/a8.xlsx"; "$P" export estimate "$J" "$T/a8.xlsx" >/dev/null 2>&1; S="$(cells "$T/a8.xlsx")"; has a8 "$S" "Not in the price"; has a8 "$S" "wall 1: Siding"
python3 tools/workbook.py "$T/a8.xlsx" >/dev/null 2>&1 && check a8 yes "the workbook's formulas come to its figures" || check a8 no "the workbook's formulas do not come to its figures"
"$P" set "$J" "$W1" carry lines >/dev/null; costs a8 '$1,620.00' "carried by Siding"; hasnt a8 "$EST" "NOT IN THE PRICE"

echo "== a9. Which carries, on the thing and on the price"
S="$("$P" show "$J" "$W1" 2>&1)"; has a9 "$S" 'in the price at'; has a9 "$(grep 'in the price at' <<<"$S")" "its lines"; has a9 "$(grep 'in the price at' <<<"$S")" '1,080.00'
allow "$W2" 10 >/dev/null; costs a9 '$1,980.00' "wall 1 by its line, wall 2 at 10.00 x 90"
S="$("$P" price "$J")"; has a9 "$(grep '^  allowances ' <<<"$S")" '$900.00 over 1 element'; has a9 "$S" 'not carried: $4,320.00 on wall 1'
is a9 "$(row "$EST" Allowances)" '$900.00' "the estimate's allowances are"
"$P" set "$J" "$W1" carry allowance >/dev/null; S="$("$P" show "$J" "$W1" 2>&1 | grep 'in the price at')"; has a9 "$S" "its allowance"; has a9 "$S" '4,320.00'

echo "== a10. An allowance on a light fixture, each"
begin a10; PEND=()
for x in 4 8 12; do PEND+=("$(first "$("$P" place "$J" "$LEVEL" fixture "Pendant light" --at "$x,4" --offset "7 ft" --size "1,1,1" "${K[@]}")")"); done
for p in "${PEND[@]}"; do S="$("$P" set "$J" "$p" allowance 450 --status Assumed --source made-up 2>&1)"; done
has a10 "$S" "Pendant light 3's allowance of ~\$450.00 stands"
costs a10 '~$1,350.00' "three pendants" '~$1,633.50'
is a10 "$(row "$EST" Allowances)" '~$1,350.00' "the allowances are"; hasnt a10 "$EST" "nothing is priced on"
S="$("$P" proposal "$J" 2>/dev/null)"; has a10 "$S" "Pendant light"; has a10 "$(grep "Pendant light" <<<"$S")" '$1,350.00'
is a10 "$(grep -c "Pendant light" <<<"$S")" 1 "rows for the pendants on the owner's page:"
has a10 "$("$P" set "$J" "${PEND[0]}" allowance '450/SF' "${K[@]}" 2>&1)" "EA"
C="$(first "$("$P" place "$J" "$LEVEL" furnishing "Base cabinet" --at "16,4" --offset "0 ft" --size "3,2,3" "${K[@]}")")"; allow "$C" 800 >/dev/null; costs a10 '~$2,150.00' "and a cabinet"
"$P" set "$J" "$C" allowance off >/dev/null; costs a10 '~$1,350.00' "taken off it again"

echo "== a11. The smaller ones"
# The certainty mark the estimate has: 180 SF x 6.00 assumed.
walls a11; line "$W1" Trim net_area >/dev/null; "$P" set "$J" "$W1" unit_cost 6 --line Trim --status Assumed --source made-up >/dev/null
has a11 "$("$P" estimate "$J")" 'every line priced, ~$1,080.00, ~$3,240.00 under it'
S="$("$P" set "$J" "$W1" carry lines 2>&1)"; has a11 "$("$P" estimate "$J")" 'wall 1 is carried by its lines, ~$1,080.00: ~$3,240.00 under its allowance of $4,320.00'
# What prices a plane whose allowance is taken off: the roof's own line by the area.
roof a11r; allow "${PLANES[0]}" 10 >/dev/null; line "$ROOF" Shingles surface_area >/dev/null; price_line "$ROOF" Shingles 4 >/dev/null
S="$("$P" set "$J" "${PLANES[0]}" allowance off 2>&1)"; hasnt a11 "$S" "nothing prices it now"; has a11 "$S" "Main roof's lines price it"
allow "${PLANES[0]}" 10 >/dev/null; "$P" remove-line "$J" "$ROOF" Shingles >/dev/null; S="$("$P" set "$J" "${PLANES[0]}" allowance off 2>&1)"; has a11 "$S" "nothing prices it now"
# A roof at an allowance of nothing over a priced plane.
allow "$ROOF" 0 >/dev/null; S="$(allow "${PLANES[0]}" 10)"; hasnt a11 "$S$("$P" estimate "$J")" "twice"
# An assembly changed for another on a wall its lines carry: Trim and Felt, 360.00, for Trim and Brick, 180 x 10.
# (Each wall stands alone: what its assembly's lines take is of its outside face, the same length and Assumed. Call 511, ruling 1.)
walls a11c; ONE="Felt wall"; TWO="Brick wall"
python3 - "$T/asm.csv" <<'PY'
import csv, sys
head = """Assembly|Goes on|Cost code|Code title|Code scheme|Code: how sure|Code: where from|Line|Cost type|Quantity|Stretch-out|Stretch-out: how sure|Stretch-out: where from|Waste %|Waste: how sure|Waste: where from|Ordered by|Ordered at|Whole ones only|Ordered at: how sure|Ordered at: where from|Unit cost|Unit cost: how sure|Unit cost: where from|Made of the element's material|Off|Division|Made of""".split("|")
out = csv.DictWriter(open(sys.argv[1], "w", newline=""), head, restval=""); out.writeheader()
for assembly, line, price, division in [("Felt wall", "Trim", 1, 7), ("Felt wall", "Felt", 1, 7), ("Brick wall", "Trim", 1, 7), ("Brick wall", "Brick", 10, 4)]:
    out.writerow({"Assembly": assembly, "Goes on": "Wall", "Code: how sure": "Unknown", "Code: where from": "not coded", "Line": line, "Cost type": "Material", "Quantity": "net_area", "Unit cost": f"${price}/SF", "Unit cost: how sure": "Known", "Unit cost: where from": "made-up", "Division": division})
PY
"$P" import assemblies "$J" "$T/asm.csv" >/dev/null || check setup no "the two assemblies did not come in"
"$P" apply "$J" "$W1" "$ONE" --source made-up >/dev/null 2>&1; "$P" set "$J" "$W1" carry lines >/dev/null 2>&1; costs a11 '~$900.00' "the felt wall by its lines, 360.00"
S="$("$P" apply "$J" "$W1" "$TWO" --source made-up --change 2>&1)"; costs a11 '~$2,520.00' "the brick wall by its lines, 1,980.00"
has a11 "$S" '1 cost line came off: $180.00 is out of the job cost'; has a11 "$S" '1 cost line came in: ~$1,800.00 is in the job cost'
has a11 "$S" 'the job cost was $900.00 and is now $2,520.00'
# The only priced thing, carried by lines, and its line taken off.
begin a11o; W1="$(wall "0,0 20,0")"; allow "$W1" 24 >/dev/null; line "$W1" Trim net_area >/dev/null; price_line "$W1" Trim 2 >/dev/null; "$P" set "$J" "$W1" carry lines >/dev/null; "$P" remove-line "$J" "$W1" Trim >/dev/null
has a11 "$("$P" estimate "$J")" 'nothing of it is in the price; its allowance of $4,320.00 is not carried'
# A labor line with no rate: what the refusal says to type is taken.
S="$("$P" line "$J" "$W1" Hang net_area --cost-type labor --division 9 2>&1)"; hasnt a11 "$S" "order factor"; has a11 "$S" 'order "40 SF/hr" --line'
"$P" line "$J" "$W1" Hang net_area --division 9 >/dev/null 2>&1; "$P" set "$J" "$W1" order "40 SF/hr" --line Hang "${K[@]}" >/dev/null 2>&1; S="$("$P" cost-type "$J" "$W1" labor --line Hang 2>&1)" && check a11 yes "and what it says to type is taken" || check a11 no "what it says to type is refused: $S"
price_line "$W1" Hang 60 >/dev/null; "$P" set "$J" "$W1" carry allowance >/dev/null 2>&1
S="$("$P" labor "$J" "$W1" off --line Hang 2>&1)"; hasnt a11 "$S" "no line under it"; has a11 "$S" "its 1 line is switched off"

echo
if [ "$FAILS" -gt 0 ]; then echo "allowsaid: $FAILS points FAIL"; exit 1; fi
echo "allowsaid: every point holds"
