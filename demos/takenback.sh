#!/usr/bin/env bash
# Many copies out at once, each taken back (contract 544T; the figures are worked by hand in demos/takenback.md). Made up
# from end to end. Every check is made and the count of those that failed is at the end.
# Run from the repository root:  demos/takenback.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
export BUILDOS_ME="$T/me.txt"     # the name kept for this run, not the one of whoever runs it
cd "$T"
K=(--status Known --source "made-up plan")
M=(--status Known --source "my price")
DAY="$(date -u +%F)"
BAD=0
fail() { echo "  FAIL: $*"; BAD=$((BAD + 1)); }
one() { tr -s ' \n' '  ' <<<"$1"; }
says() { if grep -qF -- "$1" <<<"$(one "$2")"; then echo "    $1"; else fail "not said: $1"; fi; }
never() { if grep -qF -- "$1" <<<"$(one "$2")"; then fail "said, and should not be: $1"; fi; }
is() { if [ "$2" = "$3" ]; then printf '    %-58s %s\n' "$1" "$2"; else fail "$1: got $2, by hand $3"; fi; }
same() { if cmp -s "$2" "$3"; then echo "    $1"; else fail "$1: it is not so"; fi; }
cost() { "$P" estimate "$1" | awk '/^  Job cost/ {print $3}'; }
does() { "$P" "$@" 2>&1 || true; }
refused() { local want="$1" out; shift
  if out="$("$@" 2>&1)"; then fail "accepted: ${*:2}"; return; fi
  [ "$(wc -l <<<"$out")" = 1 ] || fail "a refusal of more than one line"
  says "$want" "$out"
}
row() { awk -v w="$2" '{t=$0; sub(/^[ =~?]+/, "", t)} index(t, w) == 1 {sub(w, "", t); gsub(/^ +/, "", t); print t; exit}' <<<"$1"; }

echo "== The house =="
"$P" new house.json "Taken back (not a real job)" >/dev/null
"$P" builder house.json "Pruitt Homes" >/dev/null
"$P" level house.json ground --elevation "0 ft" --height "8 ft" "${K[@]}" >/dev/null
"$P" type house.json wall "w6" --thickness "6 in" "${K[@]}" >/dev/null
"$P" type house.json duct "duct 6 in round" --round "6 in" "${K[@]}" >/dev/null
"$P" system house.json "supply air" "Supply Air" >/dev/null
wall() { "$P" wall house.json level-0002 type-0003 --points "$1" "${@:2}" --height "8 ft" "${K[@]}" | grep -o -m1 'wall-[0-9]*' | tail -1; }
wall "0,0 24,0 24,12 0,12" --closed >/dev/null
PART="$(wall "13,0 13,12")"
WET="$(wall "13,6 24,6")"
line() { # thing, line, quantity, price, cost type, division
  "$P" line house.json "$1" "$2" "$3" --cost-type "$5" --division "$6" >/dev/null
  "$P" set house.json "$1" unit_cost "$4" --line "$2" "${M[@]}" >/dev/null
}
line "$PART" "Partition framing" face_area 4.37 material 6
duct() { "$P" run house.json level-0002 duct type-0004 --points "$1" --height "7 ft" --system system-0005 "${K[@]}" | grep -o -m1 'duct-[0-9]*'; }
D1="$(duct "2,2 13,2")"; D2="$(duct "2,4 12,4")"; D3="$(duct "2,9 10,9")"
for d in "$D1" "$D2" "$D3"; do line "$d" "Ductwork, installed" true_length 18 subcontract 15; done
KIT="$("$P" room house.json level-0002 kitchen --at "6,6" "${K[@]}" | grep -o -m1 'room-[0-9]*')"
"$P" set house.json "$KIT" allowance 9.25 --status Known --source "owner contract" >/dev/null
"$P" set house.json job-0001 overhead 13.7 "${M[@]}" >/dev/null
"$P" set house.json job-0001 profit 9.3 "${M[@]}" >/dev/null
is "job cost, by hand 419.52 + 198 + 180 + 144 + 1,329.69" "$(cost house.json)" '$2,271.21'
cp house.json asitwas.json
"$P" copy house.json hvac.json --for "Aerotech" >/dev/null
"$P" copy house.json arch.json --for "Marlow Studio" >/dev/null
"$P" copy house.json owner.json --for "Jo Harlan" --with price >/dev/null
same "three copies made, and the job is as it was, to the byte" house.json asitwas.json
never '"taken"' "$(cat house.json)"

echo "== 1. The job goes first =="
cp hvac.json sent.json
refused "hvac.json is the copy sent to Aerotech on $DAY, and house.json is the job: the job goes first: buildos take house.json hvac.json --all" "$P" take hvac.json house.json --all
same "the copy is as it was sent, to the byte" hvac.json sent.json
never "4.37" "$(cat hvac.json)"
cp sent.json hvac.json
refused "the job goes first: buildos compare house.json hvac.json" "$P" compare hvac.json house.json
refused "arch.json is no copy of it: the job goes first: buildos take <job> arch.json --all" "$P" take hvac.json arch.json --all
same "still as it was sent" hvac.json sent.json
cp sent.json hvac.json

echo "== 8. The owner's own allowance is in the owner's copy =="
kitchen="$("$P" show owner.json "$KIT")"
is "show: the allowance" "$(row "$kitchen" allowance)" '9.25 $/SF'
says "sent by the builder" "$(grep -A14 "$KIT" owner.json)$(python3 -c 'import json,sys; print([d["attributes"]["pl::allowance"]["rate"]["source"] for d in json.load(open("owner.json"))["data"] if d["path"]==sys.argv[1]])' "$KIT")"
is "show: what it comes to" "$(row "$kitchen" "in the price at")" 'its allowance, $1,329.69'
is "estimate: allowances" "$("$P" estimate owner.json | awk '/^  Allowances/ {print $2}')" '$1,329.69'
is "proposal: allowances" "$("$P" proposal owner.json | awk '/^ *Allowances/ {print $2}')" '$1,329.69'
"$P" export page owner.json owner.html --for owner >/dev/null
says '$1,329.69' "$(cat owner.html)"
never "owner contract" "$(cat owner.json)"
never "4.37" "$(cat owner.json)"

echo "== Each party works on its copy, and the builder on the job =="
S=(--status Known --source walked)
"$P" me "Sam Ortiz" HVAC >/dev/null
"$P" move hvac.json "$D1" --by "0,1" "${S[@]}" >/dev/null
"$P" size hvac.json "$D2" "8 in round" "${S[@]}" >/dev/null
"$P" remove hvac.json "$D3" >/dev/null
"$P" me "Lee Marlow" architect >/dev/null
"$P" move arch.json "$PART" --by "1,0" "${S[@]}" >/dev/null
"$P" me "Jo Harlan" homeowner >/dev/null
"$P" set owner.json "$KIT" allowance 12 --status Known --source "my choice" >/dev/null
"$P" me "Dana Pruitt" "Project manager" >/dev/null
B=(--status Known --source site)
"$P" remove house.json "$D1" >/dev/null
"$P" size house.json "$D2" "7 in round" "${B[@]}" >/dev/null
"$P" move house.json "$PART" --by "-1,0" "${B[@]}" >/dev/null
"$P" set house.json "$KIT" allowance 10 "${B[@]}" >/dev/null
is "job cost, by hand 419.52 + 180 + 144 + 1,322.50" "$(cost house.json)" '$2,066.02'

echo "== 6 and 7. What the HVAC contractor's copy says =="
hvac="$(does compare house.json hvac.json)"
says "removed duct 3 ($D3)" "$hvac"
says "by Aerotech: Sam Ortiz, HVAC, $DAY" "$hvac"
says "in the job: removed, Dana Pruitt, Project manager, $DAY" "$hvac"
SEVEN="$("$P" show house.json | grep -o 'type-[0-9]*  duct 7 in round' | cut -d' ' -f1)"
says "type: duct 7 in round ($SEVEN); in the copy duct 8 in round (new in the copy)" "$hvac"
says "added duct 8 in round (new in the copy), type" "$hvac"
never "duct 8 in round (type-" "$hvac"

echo "== 5. Nothing comes that nothing taken uses =="
took="$(does take house.json hvac.json --all)"
says "taken duct 3 ($D3), duct: 6 in supply, 8 ft long, ground, removed by Aerotech: Sam Ortiz, HVAC, $DAY" "$took"
says "left duct 8 in round (new in the copy), type, added: nothing taken uses it" "$took"
never "duct 8 in round" "$("$P" show house.json)"
is "job cost, by hand 2,066.02 - 144" "$(cost house.json)" '$1,922.02'

echo "== 2. A duct put back =="
back="$(does take house.json hvac.json --use-copy "$D1")"
says 'back with no price: it was $198.00 when it was removed' "$back"
NOW="$(grep -o 'duct 1 (duct-[0-9]*)' <<<"$back" | head -1 | grep -o 'duct-[0-9]*' || true)"
if "$P" show house.json "${NOW:-none}" 2>/dev/null | grep -q "duct 1 "; then echo "    duct 1 is ${NOW}, and show finds it"; else fail "the number said, ${NOW:-none}, is nothing in the job"; fi
is "job cost, as it was, and ~: a line has no price" "$(cost house.json)" '~$1,922.02'

echo "== 3. The partition and the wet wall that moved with it =="
arch="$(does compare house.json arch.json)"
says "2 both changed" "$arch"
says "wall 6 moved with it" "$arch"
says "it moved with wall 5" "$arch"
is "job cost with it taken, said on each of the two" "$(grep -c 'now, $2,152.02 (1 line left out of it) with this taken' <<<"$arch")" 2
took="$(does take house.json arch.json --use-copy "$WET")"
says "wall 5 and wall 6 moved together: taken together" "$took"
is "wall 5" "$(row "$("$P" show house.json "$PART")" "wall line" | sed "s/  (.*//")" "(14, 0) to (14, 12) ft"
is "wall 6 ends on it" "$(row "$("$P" show house.json "$WET")" "wall line" | sed "s/  (.*//")" "(14, 6) to (24, 6) ft"
is "job cost, by hand 419.52 + 180 + 1,552.50" "$(cost house.json)" '~$2,152.02'
# The partition moved alone in a copy leaves the wet wall a foot past it, and the reply names it.
cp asitwas.json alone.json
"$P" copy alone.json a2.json --for "Marlow Studio" >/dev/null
"$P" move a2.json "$PART" --by "1,0" --alone "${S[@]}" >/dev/null
says "wall 6 ($WET) runs 1 ft past wall 5 ($PART), which it ended on" "$(does take alone.json a2.json --all)"

echo "== 4. An allowance both changed =="
own="$(does compare house.json owner.json)"
says 'both changed kitchen' "$own"
says 'allowance: 10.00 $/SF; in the copy 12.00 $/SF' "$own"
says "in the job: site, Dana Pruitt, Project manager, $DAY" "$own"
says "by Jo Harlan: my choice, Jo Harlan, homeowner, $DAY" "$own"
says "left for you" "$(does take house.json owner.json --all)"
is "job cost, nothing taken" "$(cost house.json)" '~$2,152.02'
does take house.json owner.json --use-copy kitchen >/dev/null
is "job cost, by hand 419.52 + 180 + 1,863.00" "$(cost house.json)" '~$2,462.52'

echo "== 9. What was taken is kept =="
cp house.json before.json
for c in hvac arch owner; do says "nothing to take" "$(does take house.json $c.json --all)"; done
same "taken a second time, nothing: the job is as it was, to the byte" house.json before.json
list="$(does taken house.json)"
echo "$list"
is "whose, the newest first" "$(grep -o 'from the copy made for [A-Z][a-z]*' <<<"$list" | awk '{print $6}' | paste -sd' ')" "Jo Marlow Aerotech Aerotech"
says "$DAY, Dana Pruitt, Project manager, from the copy made for Jo Harlan on $DAY" "$list"
says "kitchen ($KIT), allowance: 12.00 \$/SF (my choice, Jo Harlan, homeowner, $DAY); both changed was 10.00 \$/SF (site, Dana Pruitt, Project manager, $DAY)" "$list"
says "duct 3 ($D3): removed (Sam Ortiz, HVAC, $DAY)" "$list"
says 'was 6 in supply, 8 ft long, ground; Ductwork, installed: 8 LF, $144.00' "$list"
says "nothing yet" "$(does taken asitwas.json)"
"$P" export page house.json pm.html --for pm >/dev/null
says "Taken from copies" "$(cat pm.html)"
"$P" export page asitwas.json pm0.html --for pm >/dev/null
never "Taken from copies" "$(cat pm0.html)"
"$P" copy house.json next.json --for "Tin Shop" --with costs >/dev/null
never '"taken"' "$(cat next.json)"
never '"removed"' "$(cat next.json)"

echo
[ "$BAD" = 0 ] || { echo "$BAD checks failed"; exit 1; }
echo "takenback: every figure is the one worked by hand"
