#!/usr/bin/env bash
# A line changed on the sheet (DECISIONS.md call 543, contract 543L): the figures by hand are in demos/linechanged.md. At the command
# line, on the sample house and on a shed drawn from empty; every name and price is made up.
# Run from the root:  demos/linechanged.sh     BUILDOS_BIN=<a folder holding a built buildos> uses that one and builds nothing.
# It needs Python 3 with openpyxl; the workbook is worked again by LibreOffice where it is on the machine, and said where it is not.
# Every point says PASS or FAIL with what it read; the script ends non-zero if any is FAIL.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { [ "$2" = "$3" ] && check "$1" yes "$4: $2" || check "$1" no "$4: $2, by hand $3"; }
has() { if grep -qF -- "$3" <<<"$2"; then check "$1" yes "$3"; else check "$1" no "it does not say: $3 (it says: $(tr '\n' '|' <<<"$2" | cut -c1-300))"; fi; }
hasnt() { if grep -qF -- "$3" <<<"$2"; then check "$1" no "it says: $3"; else check "$1" yes "it does not say: $3"; fi; }
# Refused, in one line, and the job as it was: `refused <point> <the arguments, the job second>`; what it said is in SAID.
refused() {
  local point="$1" was rc; shift; was="$(sha256sum < "$2")"
  SAID="$("$P" "$@" 2>&1)"; rc=$?
  check "$point" "$([ $rc != 0 ] && [ "$(sha256sum < "$2")" = "$was" ] && [ "$(grep -c . <<<"$SAID")" = 1 ] && echo yes || echo no)" "refused in one line, the job as it was: ${SAID//$T\//}"
}
jobcost() { "$P" estimate "$1" 2>&1 | sed -nE 's/^  Job cost +[~?]?\$([0-9,.]+).*/\1/p' | tr -d ,; }
less() { python3 -c 'import sys; print(f"{float(sys.argv[1]) - float(sys.argv[2]):.2f}")' "$1" "$2"; }
# Every line of the estimate, a row each: `lines <job> <out.csv>`.
lines() { "$P" export estimate "$1" "$2" >/dev/null 2>&1; }
K=(--status Known --source "made-up plan")
A="$T/a.json"; "$P" sixteen "$A" --assembled >/dev/null
W=wall-0010; STUDS="Studs, 2x6 at 16 in"
WAS="$(jobcost "$A")"; lines "$A" "$T/a.csv"

echo "== l1. A line taken off is that line and no other"
S="$T/s.json"; cp "$A" "$S"
has l1 "$("$P" remove-line "$S" $W "$STUDS" 2>&1)" ': 57 EA, $390.45'
is l1 "$(less "$WAS" "$(jobcost "$S")")" 390.45 "the job cost falls"
"$P" line "$S" $W "$STUDS" studs --cost-type material >/dev/null 2>&1
"$P" set "$S" $W made_of "Stud, 2x6" --line "$STUDS" >/dev/null 2>&1
"$P" set "$S" $W waste 10 --line "$STUDS" --status Assumed --source "a guess" >/dev/null 2>&1
is l1 "$(jobcost "$S")" "$WAS" "put back, the job cost"
# Each line of the wall, taken off alone, four at a time.
alone() {
  local n="$1" line="$2"
  cp "$A" "$T/w$n.json"; "$P" remove-line "$T/w$n.json" $W "$line" >"$T/w$n.said" 2>&1; lines "$T/w$n.json" "$T/w$n.csv"
}
NAMES="$T/names"; python3 -I - "$T/a.csv" "$NAMES" <<'PY'
import csv, sys
# (The house has a south wall on each floor: the first floor's, wall-0010, is the first.)
names = []
for r in csv.reader(open(sys.argv[1])):
    if r and r[0] == "south wall" and r[1] not in names:
        names.append(r[1])
    elif names:
        break
open(sys.argv[2], "w").write("".join(n + "\n" for n in names))
PY
n=0
while IFS= read -r line; do alone $n "$line" & n=$((n + 1)); [ $((n % 4)) = 0 ] && wait; done < "$NAMES"; wait
ALONE="$(python3 -I - "$T" "$NAMES" <<'PY'
import csv, sys
T, names = sys.argv[1], open(sys.argv[2]).read().splitlines()
def rows(f):
    return [r for r in csv.reader(open(f)) if len(r) > 6 and r[1]]
was, bad = rows(f"{T}/a.csv"), []
for n, line in enumerate(names):
    now, want = rows(f"{T}/w{n}.csv"), list(was)
    del want[next(i for i, r in enumerate(want) if r[:2] == ["south wall", line])]
    if now != want:
        bad.append(f"{line} moved " + ", ".join(f"{w[0]}: {w[1]}" for w, x in zip(want, now) if w != x))
print("; ".join(bad) if bad else f"{len(names)} lines, each alone: no other line moves")
PY
)"
is l1 "$ALONE" "$(grep -c . "$NAMES") lines, each alone: no other line moves" "the wall's lines"

echo "== l2. A wall's allowance and its lines, on one area"
J="$T/j.json"; "$P" new "$J" "A made-up shed" >/dev/null
"$P" level "$J" Main --elevation "0 ft" --height "8 ft" "${K[@]}" >/dev/null
"$P" type "$J" wall "Outside, 6 in" --thickness "6 in" "${K[@]}" >/dev/null
"$P" wall "$J" Main "Outside, 6 in" --points "0,0 20,0 20,10 0,10" --closed --face outside --height "8 ft" "${K[@]}" >/dev/null
"$P" type "$J" floor "Porch slab" --thickness "4 in" "${K[@]}" >/dev/null
"$P" floor "$J" Main "Porch slab" --points "30,0 42,0 42,8 30,8" "${K[@]}" >/dev/null
"$P" set "$J" "wall 2" allowance 50 "${K[@]}" >/dev/null 2>&1
"$P" set "$J" "floor 1" allowance 30 "${K[@]}" >/dev/null 2>&1
E="$("$P" estimate "$J" 2>&1)"
row() { grep -E "^  $2 .* allowance" <<<"$1" | tr -s ' '; }
has l2 "$(row "$E" "wall 2")" '80.00 SF $50.00/SF allowance, $4,000.00'
has l2 "$(row "$E" "floor 1")" '96.00 SF $30.00/SF allowance, $2,880.00'
is l2 "$(jobcost "$J")" 6880.00 "the two"
"$P" line "$J" "wall 2" Panels net_area --cost-type material >/dev/null 2>&1
"$P" set "$J" "wall 2" unit_cost 5 --line Panels "${K[@]}" >/dev/null 2>&1
PR="$("$P" price "$J" 2>&1 | grep -A6 '^wall 2 ')"
has l2 "$PR" 'priced by its outside net area: 80.00 SF'
has l2 "$PR" 'allowance   $4,000.00 at $50.00 per SF of its outside net area'
has l2 "$PR" 'detail      $400.00, which is $5.00 per SF of its outside net area'
"$P" export page "$J" "$T/o.html" --for owner >/dev/null 2>&1
OWN="$(sed -e 's/<[^>]*>/ /g' "$T/o.html" | tr -s ' \n' ' ' | grep -oE '.{0,60}\$4,000\.00.{0,60}' | head -3)"
has l2 "$OWN" "80"; hasnt l2 "$OWN" "76"

echo "== l3. Hours"
H="$T/h.json"; cp "$A" "$H"; HANG="Hang the siding"
on() { "$P" estimate "$H" 2>&1 | grep -A60 "($W)" | grep -m1 "^  $HANG " | tr -s ' ' | tr -d '~'; }
refused l3 set "$H" $W quantity 24 --line "$HANG" "${K[@]}"
has l3 "$SAID" "24 SF of work, or 24 hr"
S="$("$P" set "$H" $W quantity "24 hr" --line "$HANG" "${K[@]}" 2>&1)"
has l3 "$S" "the line's hours are 24 hr, as typed; they were 7.5833 hr, worked at 30 SF/hr, and that production rate no longer works them"
has l3 "$(on)" ' 24 hr $54.00/hr $1,296.00'
cp "$A" "$H"; "$P" set "$H" $W quantity "24 SF" --line "$HANG" "${K[@]}" >/dev/null 2>&1
has l3 "$(on)" ' 0.8 hr $54.00/hr $43.20'

echo "== l4. A formula the program changes"
N="net_area on an outside wall is its outside face: outside_net_area, 335 SF"
cp "$A" "$H"; has l4 "$("$P" set "$H" $W quantity net_area --line "Batt insulation" "${K[@]}" 2>&1)" "$N"
has l4 "$("$P" line "$H" $W "A made-up coat" net_area --cost-type material 2>&1)" "$N"
hasnt l4 "$("$P" line "$H" $W "A second coat" outside_net_area --cost-type material 2>&1)" "is its outside face"

echo "== l5. A price typed on a line"
"$P" line "$J" job "A made-up pipe" "10 LF" --cost-type material "${K[@]}" >/dev/null 2>&1
"$P" set "$J" job overhead 0 "${K[@]}" >/dev/null 2>&1; "$P" set "$J" job profit 0 "${K[@]}" >/dev/null 2>&1
"$P" set "$J" job unit_cost 9.50 --line "A made-up pipe" "${K[@]}" >/dev/null 2>&1
refused l5 set "$J" job unit_cost "9,500" --line "A made-up pipe" "${K[@]}"
has l5 "$SAID" 'A made-up pipe: $9,500.00/LF is 1,000 times the job'"'"'s $9.50/LF'
has l5 "$SAID" "if it is right, set it again with --take-far"
has l5 "$("$P" set "$J" job unit_cost 9.75 --line "A made-up pipe" "${K[@]}" 2>&1)" 'the price was $6,975.00 and is $6,977.50'
has l5 "$("$P" set "$J" job unit_cost "9,500" --line "A made-up pipe" "${K[@]}" --take-far 2>&1)" 'and is $101,880.00'

echo "== l6. Refusals that say what to do"
cp "$A" "$H"
# What a reply gives to type after `buildos`, run as it is printed: `as_printed <the reply> <verb>`.
as_printed() { local c; c="$(grep -oE "buildos $2 .*" <<<"$1" | head -1 | sed -E 's/, then .*//; s/^buildos //')"; eval "\"\$P\" $c" 2>&1; }
refused l6 cost-type "$H" $W subcontract --line "$HANG"
as_printed "$SAID" remove-line >/dev/null; as_printed "$SAID" line >/dev/null
has l6 "$("$P" estimate "$H" 2>&1 | grep -A60 "($W)" | grep -m1 "^  $HANG" | tr -s ' ')" "$HANG [Subcontract]"
refused l6 labor "$H" $W off --line "Lap siding"
has l6 "$(as_printed "$SAID" remove-line)" 'took "Lap siding" off wall-0010'
refused l6 set "$J" "wall 2" allowance '$100/LF' "${K[@]}"
has l6 "$SAID" '$100.00/LF on 10 LF is $1,000.00, and on its 80 SF that is $12.50/SF'
printf 'Material,Unit,Price\n"Stud, 2x6",EA,6.90\n' > "$T/y.csv"
Y="$("$P" import prices "$H" "$T/y.csv" --supplier "A made-up yard" "${K[@]}" 2>&1)"
has l6 "$Y" "its row says no size"; has l6 "$Y" "say each row's size in a column headed Size"

echo "== l7. The workbook"
X="$T/e.xlsx"; "$P" export estimate "$A" "$X" >/dev/null 2>&1
OUT="$(python3 tools/workbook.py "$X" 2>&1)"; has l7 "$OUT" "each comes to what is written with it"
cat > "$T/blank.py" <<'PY'
import openpyxl, sys
book = openpyxl.load_workbook(sys.argv[1]); s = book["Estimate"]
def of(line):
    return next(r for r in s.iter_rows(min_row=5) if r[0].value == "south wall" and r[1].value == line)
of("Plates, 2x6")[5].value = None
of("Hang the siding")[3].value += 1
book.save(sys.argv[2])
PY
python3 -I "$T/blank.py" "$X" "$T/blank.xlsx"
# What a workbook's figures are, as last worked out: `figures <workbook>`.
cat > "$T/read.py" <<'PY'
import openpyxl, sys
def figures(f):
    b = openpyxl.load_workbook(f, data_only=True)
    r = {x[0].value: [c.value for c in x] for x in b["Recap"].iter_rows(min_row=4) if x[0].value}
    a = [x[6].value for x in b["Estimate"].iter_rows(min_row=5) if x[0].value == "south wall" and x[1].value == "Plates, 2x6"][0]
    return a, r
(a, was), (b, now) = figures(sys.argv[1]), figures(sys.argv[2])
print(f"plates {a:.2f} then {b or 'empty'}; Material {now['Material'][1] - was['Material'][1]:+.2f}; no price {was['Material'][5]:g} then {now['Material'][5]:g}, Job cost {was['Job cost'][5]:g} then {now['Job cost'][5]:g}; Labor hours {now['Labor'][3] - was['Labor'][3]:+.4f}")
PY
if command -v soffice >/dev/null; then
  mkdir "$T/again"
  soffice "-env:UserInstallation=file://$T/office" --headless --convert-to xlsx --outdir "$T/again" "$X" "$T/blank.xlsx" >/dev/null 2>&1
  is l7 "$(python3 -I "$T/read.py" "$T/again/e.xlsx" "$T/again/blank.xlsx" 2>&1 | tail -1)" "plates 122.40 then empty; Material -122.40; no price 0 then 1, Job cost 0 then 1; Labor hours +1.0000" "worked again by LibreOffice"
else
  echo "LEFT OUT l7: LibreOffice (soffice) is not on this machine; the emptied price was not worked again by it"
fi

echo "== l8. The samples"
"$P" sixteen "$T/p.json" >/dev/null
is l8 "$(sha256sum < "$T/p.json" | cut -c1-16)" 3c22b2aa849db36e "the plain sample's file"
is l8 "$(sha256sum < "$A" | cut -c1-16)" bcaef06fc879dcbf "the assembled sample's file"
is l8 "$(jobcost "$T/p.json") and $WAS" "394705.37 and 355347.19" "their job costs"

[ "$FAILS" = 0 ] && echo "all pass" || { echo "$FAILS FAIL"; exit 1; }
