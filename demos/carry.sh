#!/usr/bin/env bash
# An allowance is carried in the price by the estimator's choice (DECISIONS.md call 462, part A): the walls, the steps
# and the figures are in demos/carry.md, written before they were built. Drawn from an empty job at the command line;
# every price is made up.
# Run from the root:  demos/carry.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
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
line() { "$P" line "$J" "$1" "$2" net_area --cost-type "$3" --division 7 2>&1; }
# A job with a level and an outside wall type, 10 and 10.
begin() { J="$T/$1.json"; "$P" new "$J" "Made-up" >/dev/null; LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"; TYPE="$(first "$("$P" type "$J" wall "Out 6" --thickness "6 in" "${K[@]}")")"; "$P" set "$J" job-0001 overhead 10 "${K[@]}" >/dev/null; "$P" set "$J" job-0001 profit 10 "${K[@]}" >/dev/null; }
wall() { first "$("$P" wall "$J" "$LEVEL" "$TYPE" --points "$1" --height "9 ft" "${K[@]}")"; }
# Siding, Wrap and Hang on a wall, each priced: 1,440.00 on 180 SF.
three() { line "$1" Siding material; price_line "$1" Siding 6; line "$1" Wrap material; price_line "$1" Wrap 0.50; line "$1" Hang subcontract; price_line "$1" Hang 1.50; }
amounts() { python3 -c 'import csv,sys
rows=list(csv.reader(open(sys.argv[1]))); h=next(i for i,r in enumerate(rows) if "Amount" in r and "Line" in r); c=rows[h].index("Amount"); t=0.0
for r in rows[h+1:]:
    if not any(r) : break
    t += float(r[c]) if len(r) > c and r[c] else 0
print("%.2f" % t)' "$1"; }

echo "== c1. A line at a time under an allowance"
begin c1; W1="$(wall "0,0 20,0")"
"$P" set "$J" "$W1" allowance 24 "${K[@]}" >/dev/null
costs c1 '$4,320.00' "the allowance alone" '$5,227.20'
S="$(line "$W1" Siding material)"; costs c1 '$4,320.00' "Siding added"
has c1 "$S" "wall 1's allowance of \$4,320.00 stands: 1 line still to price, none priced so far"
S="$(price_line "$W1" Siding 6)"; costs c1 '$4,320.00' "Siding priced"
has c1 "$S" "every line priced, \$1,080.00, \$3,240.00 under it"
has c1 "$S" "carry lines"
S="$(line "$W1" Wrap material)"; costs c1 '$4,320.00' "Wrap added"
has c1 "$S" "1 line still to price, \$1,080.00 priced so far"
S="$(price_line "$W1" Wrap 0.50)"; costs c1 '$4,320.00' "Wrap priced"
has c1 "$S" "every line priced, \$1,170.00, \$3,150.00 under it"
# In-house work is entered with its rate before its cost type (F12): 1 SF an hour, so 180 hr at $1.50.
"$P" line "$J" "$W1" Hang net_area --division 7 >/dev/null
"$P" set "$J" "$W1" order "1 SF/hr" --line Hang "${K[@]}" >/dev/null; "$P" cost-type "$J" "$W1" labor --line Hang >/dev/null
S="$(price_line "$W1" Hang 1.50)"; costs c1 '$4,320.00' "Hang priced"
has c1 "$S" "every line priced, \$1,440.00, \$2,880.00 under it"
S="$("$P" labor "$J" "$W1" off --line Hang 2>&1)"; costs c1 '$4,320.00' "labor off"
has c1 "$S" "every line priced, \$1,170.00, \$3,150.00 under it"
S="$("$P" labor "$J" "$W1" on --line Hang 2>&1)"; costs c1 '$4,320.00' "labor on"
has c1 "$S" "every line priced, \$1,440.00, \$2,880.00 under it"
S="$("$P" remove-line "$J" "$W1" Wrap 2>&1)"; costs c1 '$4,320.00' "Wrap taken off"
has c1 "$S" "\$90.00, in no total"
has c1 "$S" "every line priced, \$1,350.00, \$2,970.00 under it"
cp "$J" "$T/c1.keep"
"$P" remove-line "$J" "$W1" Siding >/dev/null; S="$("$P" remove-line "$J" "$W1" Hang 2>&1)"; costs c1 '$4,320.00' "every line taken off"
has c1 "$S" "wall 1's allowance of \$4,320.00 stands, with no line under it"
cp "$T/c1.keep" "$J"

echo "== c2. Which carries, by choice"
line "$W1" Wrap material >/dev/null; price_line "$W1" Wrap 0.50 >/dev/null
S="$("$P" set "$J" "$W1" carry lines 2>&1)"; costs c2 '$1,440.00' "carried by its lines" '$1,742.40'
has c2 "$S" "the job cost was \$4,320.00 and is now \$1,440.00"
has c2 "$EST" "wall 1 is carried by its lines, \$1,440.00: \$2,880.00 under its allowance of \$4,320.00"
S="$(line "$W1" Paint material)"; costs c2 '~$1,440.00' "a line added with no price"
has c2 "$S" "wall 1 is carried by its lines, ~\$1,440.00 so far, 1 line still to price"
S="$("$P" set "$J" "$W1" carry allowance 2>&1)"; costs c2 '$4,320.00' "back at its allowance"
has c2 "$S" "the job cost was \$1,440.00"
cp "$J" "$T/c2.was"
S="$("$P" set "$J" "$W1" carry lines 2>&1)" && R=taken || R=refused
is c2 "$R" refused "carried by lines with one still to price:"
has c2 "$S" '"Paint"'
cmp -s "$J" "$T/c2.was" && check c2 yes "the job is as it was" || check c2 no "the job was changed"

echo "== c3. A priced line with no cost type"
begin c3; W1="$(wall "0,0 20,0")"; W2="$(wall "0,10 10,10")"
"$P" set "$J" "$W1" allowance 24 "${K[@]}" >/dev/null
line "$W2" Siding material >/dev/null; price_line "$W2" Siding 6 >/dev/null
costs c3 '$4,860.00' "before it" '$5,880.60'
"$P" line "$J" "$W1" Stucco net_area --division 9 >/dev/null; S="$(price_line "$W1" Stucco 11)"
costs c3 '$4,860.00' "with it" '$5,880.60'
has c3 "$S" "1 line with no cost type"
S="$("$P" set "$J" "$W1" carry lines 2>&1)" && R=taken || R=refused
is c3 "$R" refused "carried by a line in no total:"
has c3 "$S" '"Stucco" has no cost type'
"$P" cost-type "$J" "$W1" material --line Stucco >/dev/null; "$P" set "$J" "$W1" carry lines >/dev/null 2>&1
costs c3 '$2,520.00' "given a cost type, and carried by its lines" '$3,049.20'

echo "== c4. Taken off"
begin c4; W1="$(wall "0,0 20,0")"; "$P" set "$J" "$W1" allowance 24 "${K[@]}" >/dev/null; three "$W1" >/dev/null; line "$W1" New material >/dev/null
costs c4 '$4,320.00' "with New to price"
S="$("$P" set "$J" "$W1" allowance unknown --status Unknown --source "taken off" 2>&1)"
has c4 "$S" "$W1 allowance off"
S="$("$P" set "$J" "$W1" allowance 0 "${K[@]}" 2>&1)"
has c4 "$S" "$W1 allowance off"
"$P" set "$J" "$W1" allowance 24 "${K[@]}" >/dev/null
S="$("$P" set "$J" "$W1" allowance off 2>&1)"; costs c4 '~$1,440.00' "taken off" '~$1,742.40'
has c4 "$S" "wall 1's allowance of \$4,320.00 is off"
has c4 "$S" "the job cost was \$4,320.00 and is now \$1,440.00 (1 line left out of it)"
has c4 "$EST" "$W1: \"New\""
S="$("$P" set "$J" "$W1" allowance off 2>&1)" && R=taken || R=refused
is c4 "$R" refused "taken off a thing that has none:"
has c4 "$S" "has no allowance"

echo "== c5. An allowance put on a thing that has lines"
begin c5; W1="$(wall "0,0 20,0")"; line "$W1" Siding material >/dev/null; price_line "$W1" Siding 6 >/dev/null
costs c5 '$1,080.00' "its line alone"
S="$("$P" set "$J" "$W1" allowance 24 "${K[@]}" 2>&1)"; costs c5 '$4,320.00' "with the allowance"
has c5 "$S" "wall 1's allowance of \$4,320.00 stands: every line priced, \$1,080.00, \$3,240.00 under it"
has c5 "$S" "the job cost was \$1,080.00 and is now \$4,320.00"

echo "== c6. A job saved before this"
J="$T/c6.json"; cp crates/world/tests/data/allowance-before-462.json "$J"
costs c6 '$3,240.00' "as it was saved" '$3,920.40'
W1=wall-0005; W2=wall-0006
S="$(price_line "$W2" "House wrap" 0.60)"; costs c6 '$3,240.00' "a line of wall 2 priced"
has c6 "$S" "wall 1 is carried by its lines, as this job was priced before"
hasnt c6 "$S" "wall 2 is carried by its lines"
S="$(price_line "$W2" "House wrap" 0.50)"
hasnt c6 "$S" "as this job was priced before"

echo "== c7. A name that begins with a letter of more than one byte"
begin c7; "$P" wall "$J" "$LEVEL" "$TYPE" --points "0,0 30,0 30,20 0,20 0,0" --height "9 ft" "${K[@]}" >/dev/null
R1="$("$P" room "$J" "$LEVEL" "Écurie" --at 6,8 "${K[@]}" | grep -oE 'room-[0-9]{4}' | head -1)"
"$P" set "$J" "$R1" allowance 50 "${K[@]}" >/dev/null
costs c7 '$28,762.50' "the allowance alone"
"$P" line "$J" "$R1" Tile floor_area --cost-type material --division 9 >/dev/null
cp "$J" "$T/c7.keep"
S="$(price_line "$R1" Tile 9)" && R=0 || R=$?; is c7 "$R" 0 "its line priced: the program ends with"
hasnt c7 "$S" panicked
has c7 "$S" "Écurie's allowance of \$28,762.50 stands: every line priced, \$5,177.25"
S="$("$P" set "$J" "$R1" carry lines 2>&1)" && R=0 || R=$?; is c7 "$R" 0 "carried by its line: the program ends with"
costs c7 '$5,177.25' "carried by its line"
cp "$T/c7.keep" "$J"; "$P" material "$J" Tile SF >/dev/null; "$P" set "$J" "$R1" made_of Tile --line Tile >/dev/null
printf 'Material,Unit,Price,How sure,Where from\nTile,SF,9.00,Known,made-up\n' > "$T/prices.csv"
S="$("$P" import prices "$J" "$T/prices.csv" 2>&1)" && R=0 || R=$?; is c7 "$R" 0 "priced by a price list: the program ends with"
hasnt c7 "$S" panicked

echo "== c8. The CSV brought back as a prior estimate"
begin c8; W1="$(wall "0,0 20,0")"; W2="$(wall "0,10 10,10")"
"$P" set "$J" "$W1" allowance 24 "${K[@]}" >/dev/null
line "$W1" Siding subcontract >/dev/null; price_line "$W1" Siding 3 >/dev/null
line "$W2" Paint material >/dev/null; price_line "$W2" Paint 3 >/dev/null
costs c8 '$4,590.00' "the job"
"$P" export estimate "$J" "$T/e.csv" >/dev/null
is c8 "$(amounts "$T/e.csv")" 4590.00 "the CSV's Amount column adds up to"
is c8 "$(python3 -c 'import csv,sys
rows=list(csv.reader(open(sys.argv[1]))); h=next(i for i,r in enumerate(rows) if "Amount" in r); c=rows[h].index("In the price") if "In the price" in rows[h] else None
print("; ".join("%s %s" % (r[1], r[c]) for r in rows[h+1:]) if c is not None else "not said")' "$T/e.csv")" "Siding no; Paint yes; Allowance yes" "in the price:"
S="$("$P" import prior "$J" "$T/e.csv" --status Assumed --source plan 2>&1)"
has c8 "$S" "1 line was not in its price"
S="$("$P" compare "$J" 2>&1)"
has c8 "$S" "the prior estimate's lines add to \$4,590.00"
has c8 "$S" "1 line was not in its price"

echo "== c9. A thing removed takes its allowance with it"
begin c9; W1="$(wall "0,0 20,0")"; "$P" set "$J" "$W1" allowance 24 "${K[@]}" >/dev/null
S="$("$P" remove "$J" "$W1" 2>&1)"
has c9 "$S" "its allowance went with it: \$4,320.00 is out of the job cost"
begin c9b; D="$(first "$("$P" type "$J" door entry --width "3 ft" --height "7 ft" "${K[@]}")")"
for y in 0 10; do
  W="$(wall "0,$y 20,$y")"; [ "$y" = 0 ] && W1="$W"
  O="$(first "$("$P" door "$J" "$W" "$D" --offset "5 ft" --sill "0 ft" "${K[@]}")")"
  "$P" set "$J" "$W" allowance 24 "${K[@]}" >/dev/null
  "$P" line "$J" "$O" Lockset 1 --status Known --source "made-up count" --cost-type material --division 8 >/dev/null; price_line "$O" Lockset 85 >/dev/null
done
costs c9 '$7,802.00' "two walls, each with its door"
S="$("$P" remove "$J" "$W1" 2>&1)"
has c9 "$S" "\$3,901.00 is out of the job cost"
hasnt c9 "$S" "\$85.00 is out"
costs c9 '$3,901.00' "the first removed"

echo "== c10. The PM's sheets"
begin c10; W1="$(wall "0,0 20,0")"; W2="$(wall "0,10 10,10")"; three "$W1" >/dev/null
"$P" set "$J" "$W2" allowance 20 "${K[@]}" >/dev/null; "$P" line "$J" "$W2" Paint net_area --cost-type subcontract --division 9 >/dev/null
costs c10 '$3,240.00' "the job"
"$P" export pm "$J" "$T/pm.csv" >/dev/null
is c10 "$(python3 -c 'import csv,sys
rows=list(csv.reader(open(sys.argv[1]))); h=next(i for i,r in enumerate(rows) if r and r[0]=="Cost type"); t=0.0
for r in rows[h+1:]:
    if r[0] == "Job cost": print("%.2f of %s" % (t, r[1])); break
    try: t += float(r[1])
    except ValueError: pass' "$T/pm.csv")" "3240.00 of 3240.00" "the cost types and the allowances add to"
is c10 "$(amounts "$T/pm.csv")" 3240.00 "his lines add to"
has c10 "$(grep '^wall 2,' "$T/pm.csv")" "wall 2,Allowance,"
has c10 "$(grep '^Job cost,' "$T/pm.csv")" "3 lines and 1 allowance"
has c10 "$(sed -n '/budget by cost type/,$p' "$T/pm.csv" | grep '^Subcontract,')" "1 line under an allowance"
has c10 "$(grep '^9 Finishes,' "$T/pm.csv")" "1 line under an allowance"

echo "== c11. A whole kind at once"
begin c11; W1="$(wall "0,0 20,0")"; W2="$(wall "0,10 10,10")"; W3="$(wall "0,20 5,20")"; W4="$(wall "0,30 5,30")"
"$P" set "$J" "$W1" allowance 24 "${K[@]}" >/dev/null; three "$W1" >/dev/null
"$P" set "$J" "$W2" allowance 20 "${K[@]}" >/dev/null; line "$W2" Siding material >/dev/null; price_line "$W2" Siding 6 >/dev/null
"$P" set "$J" "$W3" allowance 30 "${K[@]}" >/dev/null
line "$W4" Paint material >/dev/null; price_line "$W4" Paint 2 >/dev/null
costs c11 '$7,560.00' "at the allowances"
cp "$J" "$T/c11.was"
"$P" set "$J" "$W1" carry lines >/dev/null; "$P" set "$J" "$W2" carry lines >/dev/null; mv "$J" "$T/c11.one"; cp "$T/c11.was" "$J"
S="$("$P" set "$J" walls carry lines 2>&1)" && R=taken || R=refused
is c11 "$R" taken "walls carry lines:"
costs c11 '$3,420.00' "every wall that has lines carried by them"
cmp -s "$J" "$T/c11.one" && check c11 yes "the saved job is as one wall at a time makes it" || check c11 no "the saved job is not as one wall at a time makes it"
has c11 "$S" "wall 1: carried by its lines"
has c11 "$S" "wall 1 is carried by its lines, \$1,440.00: \$2,880.00 under its allowance of \$4,320.00"
has c11 "$S" "wall 2: carried by its lines"
has c11 "$S" "wall 2 is carried by its lines, \$540.00: \$1,260.00 under its allowance of \$1,800.00"
is c11 "$(grep -c 'wall 1 is carried' <<<"$S")" 1 "times wall 1 is said:"
has c11 "$S" "the job cost was \$7,560.00 and is now \$3,420.00"
is c11 "$(tail -1 <<<"$S")" "2 walls now carried by their lines; 2 left as they were: wall 3 has no line that is on, 1 with no allowance" "the last line:"
S="$("$P" set "$J" walls carry lines 2>&1)"
has c11 "$S" "no wall changed; 4 left as they were: 2 already so, wall 3 has no line that is on, 1 with no allowance"
S="$("$P" set "$J" walls carry allowance 2>&1)"; costs c11 '$7,560.00' "back at their allowances"
has c11 "$S" "2 walls now carried by their allowances; 2 left as they were: 1 already so, 1 with no allowance"
cmp -s "$J" "$T/c11.was" && check c11 yes "the job is as it was" || check c11 no "the job is not as it was"
line "$W2" Trim material >/dev/null; cp "$J" "$T/c11.short"
S="$("$P" set "$J" walls carry lines 2>&1)" && R=taken || R=refused
is c11 "$R" refused "with a line of wall 2 to price:"
has c11 "$S" "wall 2's lines cannot carry it yet"
has c11 "$S" '"Trim" has no price'
cmp -s "$J" "$T/c11.short" && check c11 yes "no wall was changed" || check c11 no "a wall was changed"
S="$("$P" set "$J" floors carry lines 2>&1)" && R=taken || R=refused; is c11 "$R" refused "floors, with none:"
has c11 "$S" "this job has no floor"
S="$("$P" set "$J" doors carry lines 2>&1)" && R=taken || R=refused; is c11 "$R" refused "doors:"
has c11 "$S" "a door takes no allowance"

echo "== c12. The differences in one line"
cp "$T/c11.one" "$J"
costs c12 '$3,420.00' "walls 1 and 2 by their lines"
L="carried by lines, in all: allowances \$6,120.00, in no total; lines \$1,980.00; \$4,140.00 under"
has c12 "$EST" "  ! $L"
has c12 "$("$P" estimate "$J" by-item 2>&1)" "  ! $L"
"$P" export pm "$J" "$T/c12.csv" >/dev/null; has c12 "$(cat "$T/c12.csv")" "$L"
"$P" export estimate "$J" "$T/c12.xlsx" >/dev/null
has c12 "$(python3 -c 'import html,sys,zipfile
z=zipfile.ZipFile(sys.argv[1]); print(html.unescape("".join(z.read(n).decode() for n in z.namelist() if n.endswith(".xml"))))' "$T/c12.xlsx" | grep -o 'carried by lines, in all[^<]*')" "$L"
line "$W2" Trim material >/dev/null; EST="$("$P" estimate "$J")"
has c12 "$EST" "carried by lines, in all: allowance \$4,320.00, in no total; lines \$1,440.00; \$2,880.00 under; 1 not counted: wall 2 has a line with no price"
price_line "$W2" Trim 1 >/dev/null; EST="$("$P" estimate "$J")"
has c12 "$EST" "carried by lines, in all: allowances \$6,120.00, in no total; lines \$2,070.00; \$4,050.00 under"
"$P" set "$J" "$W1" allowance 1 "${K[@]}" >/dev/null; "$P" set "$J" "$W2" allowance 1 "${K[@]}" >/dev/null; EST="$("$P" estimate "$J")"
has c12 "$EST" "carried by lines, in all: allowances \$270.00, in no total; lines \$2,070.00; \$1,800.00 over"

echo "== c13. Several refused, and what is typed for a whole kind"
cp "$T/c11.was" "$J"; line "$W1" Trim material >/dev/null; line "$W2" Trim material >/dev/null; cp "$J" "$T/c13.was"
S="$("$P" set "$J" walls carry lines 2>&1)" && R=taken || R=refused; is c13 "$R" refused "two walls with a line to price:"
is c13 "$(grep -c 'cannot carry them yet' <<<"$S")" 1 "times the sentence is said:"
is c13 "$(tail -2 <<<"$S")" '  wall 1: "Trim" has no price
  wall 2: "Trim" has no price' "a line a wall:"
S="$("$P" set "$J" walls allowance 24 2>&1)" && R=taken || R=refused; is c13 "$R" refused "walls allowance 24:"
has c13 "$S" "an allowance is put on one wall at a time"
has c13 "$S" "$J $W1 allowance 24 --status Known --source"
S="$("$P" set "$J" walls carry 2>&1)" && R=taken || R=refused; is c13 "$R" refused "walls carry, with nothing after it:"
is c13 "$S" "buildos: carry takes lines or allowance after it: what carries walls in the price" "it says:"
cmp -s "$J" "$T/c13.was" && check c13 yes "no wall was changed" || check c13 no "a wall was changed"

echo "== c14. An allowance with no figure is left out"
begin c14
ring() { first "$("$P" wall "$J" "$LEVEL" "$TYPE" --points "$1,0 $(($1 + 20)),0 $(($1 + 20)),10 $1,10" --closed --height "9 ft" "${K[@]}")"; }
W1="$(ring 0)"; ring 30 >/dev/null
for r in "Den 5,5" "Study 35,5"; do R="$(first "$("$P" room "$J" "$LEVEL" "${r% *}" --at "${r#* }" "${K[@]}")")"; "$P" set "$J" "$R" allowance 10 "${K[@]}" >/dev/null; done
costs c14 '$3,705.00' "both rooms with their floor areas"
"$P" mark "$J" "$W1" demolish "${K[@]}" >/dev/null
costs c14 '~$1,852.50' "with a wall round Den to come down" '~$2,241.53'
has c14 "$EST" "1 thing priced by an allowance and no cost line"
has c14 "$EST" "it leaves out 1 allowance, named below"
has c14 "$EST" "taken on it: 1 allowance"
has c14 "$EST" "? Den's allowance: no walls close round it, so it has no floor area"
"$P" export pm "$J" "$T/c14.csv" >/dev/null; "$P" export estimate "$J" "$T/c14.xlsx" >/dev/null
BOOK="$(python3 -c 'import html,sys,zipfile
z=zipfile.ZipFile(sys.argv[1]); print(html.unescape("\n".join(z.read(n).decode() for n in z.namelist() if n.endswith(".xml"))))' "$T/c14.xlsx")"
has c14 "$BOOK" "taken on it: 1 allowance"
for no in "room-0" "floor_area" "2 things" "2 allowances"; do hasnt c14 "$EST$(cat "$T/c14.csv")$BOOK" "$no"; done
S="$("$P" proposal "$J" 2>/dev/null)"; has c14 "$S" "It leaves out 1 allowance with no price yet: Den"

echo
if [ "$FAILS" -gt 0 ]; then echo "FAIL: $FAILS of the checks above"; exit 1; fi
echo "PASS: an allowance is carried by the estimator's choice"
