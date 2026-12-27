#!/usr/bin/env bash
# An allowance in the window (call 480, contract 464M): the jobs, the points w1 to w5 and the figures by hand are in
# demos/allowancew2.md, written before it was built. The real program, a real pointer and keyboard, on a virtual display.
# Run from the root:  [BUILDOS_BIN=<folder>] demos/allowancew2.sh [folder for the pictures]
# ONLY=house or ONLY=roof runs one of its two sessions. Every job, name and price is made up.
set -uo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do command -v "$tool" >/dev/null || { echo "demos/allowancew2.sh needs $tool, which is not installed"; exit 2; }; done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/allowancew2.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/allowancew2}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
ONLY="${ONLY:-house roof}"
K=(--status Known --source made-up)
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
first() { grep -oE "${2:-[a-z]+}-[0-9]{4}" <<<"$1" | head -1; }
# The job cost of a saved job, as the estimate has it, with no mark.
cost() { "$P" estimate "$T/$1.json" 2>/dev/null | awk '/^THE RECAP/ {on=1} on && /^  Job cost / {print $3; exit}' | tr -d '~'; }
costs() { local c; c="$(cost "$2")"; check "$1" "$([ "$c" = "$3" ] && echo yes || echo no)" "$4: the job cost is ${c:-not there}, by hand $3"; }
# The words of a window on a map kept, one to a line; and what was said by then, the last message.
words() { awk -F'\t' -v w="$2" '$1=="text" && $2==w {print $3}' "$T/map-$1.txt" 2>/dev/null; }
# The words of the panel of the thing selected, at the right of the model window: the message card says some of the same.
panel() { awk -F'\t' '$1=="text" && $2=="model" && $4>1264 && $5>70 {print $3}' "$T/map-$1.txt" 2>/dev/null; }
control() { awk -F'\t' -v w="$2" -v n="$3" '($1==w || $1=="way" || $1=="away") && ($2==n) {f=1} END {exit !f}' "$T/map-$1.txt" 2>/dev/null && echo yes || echo no; }
last() { tail -1 "$T/said-$1.txt" 2>/dev/null; }
# Two sentences alike but for a capital at the head, a full stop at the end and the marks a list puts before one.
holds() { python3 -I -c 'import sys
plain = lambda s: " ".join(s.replace("\u201c", "\"").replace("\u201d", "\"").split()).lower().strip(" .!?")
sys.exit(0 if plain(sys.argv[2]) and plain(sys.argv[2]) in " ".join(sys.argv[1].split()).lower() else 1)' "$1" "$2" && echo yes || echo no; }
says() { check "$1" "$(holds "$2" "$3")" "$4 says: $3$([ "$(holds "$2" "$3")" = yes ] || echo " (it says: $(tr '\n' '|' <<<"$2" | cut -c1-420))")"; }
session() {
  mkdir -p "$3"
  cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$3" ICD="$ICD" JOB="$1" MODEL_ORIGIN="$2"
. "$PWD/demos/window.sh"
keep_map() { sleep 1.5; cp "\$T/map.txt" "\$T/map-\$1.txt"; cp "\$T/map.txt.said" "\$T/said-\$1.txt" 2>/dev/null || : > "\$T/said-\$1.txt"; }
save_as() { xdotool key F2; drawn_for 3 2; cp "\$JOB" "\$T/\$1.json"; }
# A control pressed if the window has it; where it does not, the checks below say so and the session goes on.
if_there() { if [ -n "\$(where model "\$1")\$(way_of "\$1")\$(away "\$1")" ]; then on "\$1"; else echo "not there: \$1"; fi; }
# The estimate window read from where it is to four turns of the wheel down, kept as one map.
read_sheet() { local i; sleep 1.5; cp "\$T/map.txt" "\$T/map-\$1.txt"; for i in 1 2 3 4; do xdotool mousemove 2000 600; drawn_for 1 0.3; xdotool click --repeat 3 --delay 60 5; drawn_for 2 1.2; sleep 0.5; cat "\$T/map.txt" >> "\$T/map-\$1.txt"; done; }
. "$T/steps.sh"
WRAP
  timeout 2400 xvfb-run -a -s "-screen 0 2500x980x24" bash "$T/session.sh" || true
  if [ -s "$T/missing.txt" ]; then check session no "the session stopped: $(head -1 "$T/missing.txt")"; cp "$T/missing.txt" "$OUT/"; rm -f "$T/missing.txt"; fi
  if grep -q panicked "$T/app.log"; then check session no "the program panicked: $(grep -A2 panicked "$T/app.log" | tr '\n' ' ')"; fi
}
begin() { "$P" new "$J" "Made-up" >/dev/null; LEVEL="$(first "$("$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${K[@]}")")"; "$P" set "$J" job-0001 overhead 10 "${K[@]}" >/dev/null 2>&1; "$P" set "$J" job-0001 profit 10 "${K[@]}" >/dev/null 2>&1; }
line() { "$P" line "$J" "$1" "$2" "$3" --cost-type "$4" --division "$5" >/dev/null; [ -z "${6:-}" ] || "$P" set "$J" "$1" unit_cost "$6" --line "$2" "${K[@]}" >/dev/null; }

if [[ $ONLY == *house* ]]; then
echo "== The house =="
J="$T/house.json"; begin
WT="$(first "$("$P" type "$J" wall "Out 6" --thickness "6 in" "${K[@]}")")"
W1="$(first "$("$P" wall "$J" "$LEVEL" "$WT" --points "8,28 28,28" --height "9 ft" "${K[@]}")" wall)"
"$P" set "$J" "$W1" allowance 24 "${K[@]}" >/dev/null
line "$W1" Siding net_area material 7 6; line "$W1" Wrap net_area material 7 0.5; line "$W1" Hang net_area subcontract 7
"$P" wall "$J" "$LEVEL" "$WT" --points "0,0 36,0 36,24 0,24 0,0" --height "9 ft" "${K[@]}" >/dev/null
FT="$(first "$("$P" type "$J" floor "Wood floor 12" --thickness "12 in" "${K[@]}")")"
FLOOR="$(first "$("$P" floor "$J" "$LEVEL" "$FT" --points "0,0 36,0 36,24 0,24" "${K[@]}")" floor)"
DEN="$(first "$("$P" room "$J" "$LEVEL" Den --at 6,8 "${K[@]}")" room)"
line "$FLOOR" Oak plan_area material 9 9; line "$DEN" Oak floor_area material 9
put() { "$P" place "$J" "$LEVEL" "$1" "$2" --at "$3,-4" --offset "0 ft" --size "$4" "${K[@]}" >/dev/null; }
put fixture "Water closet" 6 "1.5,2.25,2.5"; put fixture "Pendant light" 14 "1.5,1.5,1"; put equipment "Range" 22 "2.5,2,3"; put furnishing "Base cabinet" 30 "3,2,3"
cp "$J" "$T/open.json"
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
strike t 3; view_rest; park
n=0
for x in 6 14 22 30; do                    # w1: each thing picked and given B, 450
  n=$((n + 1)); at $x -4
  keep_map "pick$n"
  strike b 1; keep_map "field$n"; [ $n != 1 ] || shot            # 01 the field, open
  typed 450; keep_map "given$n"; [ $n != 2 ] || shot             # 02 the light at its allowance
  esc; save_as "given$n"
done
at 18 28; park; keep_map w2open; shot      # 03 w2: wall 1 at its allowance, a line not priced
if_there "Carry lines"; park; keep_map w2no; shot   # 04 refused
save_as w2no
at 18 28; strike u 1; typed 1.50; park; keep_map w2hang; save_as w2hang
if_there "Carry lines"; park; keep_map w2lines; shot; save_as w2lines              # 05 its lines carry it
if_there "Carry allowance"; park; keep_map w2back; save_as w2back
on "To demolish"; park                     # w3
on "Keep its lines"; park; keep_map w3; shot; save_as w3      # 06 to demolish
esc; on "Job price"; park; shot; read_sheet w3list            # 07 the price's sheet
sheet_at "Whole estimate" 4; park; shot; read_sheet w3whole   # 08
sheet_at "Den"; park; keep_map w5pick; strike u 1; typed 9; park; keep_map w5; shot; save_as w5   # 09 w5: the same floor twice
esc; on "Job price"; park; shot; read_sheet w5list            # 10
sheet_at "Whole estimate" 4; park; shot; read_sheet w5whole   # 11
close_window
STEPS
session "$J" "18 12" "$OUT"
costs w1 open '$12,096.00' "as opened"
i=0; for want in '$12,546.00' '$12,996.00' '$13,446.00' '$13,896.00'; do
  i=$((i + 1)); name="$(sed -n "${i}p" <<<$'the water closet\nthe pendant light\nthe range\nthe base cabinet')"
  costs w1 "given$i" "$want" "$name given B, 450"
  says w1 "$(panel "field$i")" "Dollars each, like 450" "the field on $name"
  check w1 "$(control "pick$i" model 'Allowance, $/EA')" "$name's panel has the control \"Allowance, \$/EA\""
  check w1 "$(panel "given$i" | grep -A4 -xF Allowance | grep -A2 -xF '$450.00' | grep -qxF each && echo yes || echo no)" "$name's panel reads Allowance, \$450.00, each"
done
check w1 "$(control w2open model 'Allowance, $/SF')" "wall 1's control is still \"Allowance, \$/SF\""
# What the estimate says of wall 1 on a saved job, and what the command line says to the same step.
of_wall() { "$P" estimate "$T/$1.json" 2>/dev/null | sed -n 's/^ *! //p' | grep -i '^wall 1' | head -1; }
cli() { cp "$T/$1.json" "$T/cli.json"; "$P" set "$T/cli.json" "$W1" carry "$2" 2>&1 | grep -v "$T"; }
says w2 "$(panel w2open)" "$(of_wall given4)" "wall 1's panel"
says w2 "$(last w2no)" "\"Hang\" has no price" "Carry lines, refused,"; costs w2 w2no '$13,896.00' "refused"
costs w2 w2hang '$13,896.00' "Hang priced under the allowance"
says w2 "$(panel w2hang)" "$(of_wall w2hang)" "wall 1's panel"
costs w2 w2lines '$11,016.00' "Carry lines"
while read -r said; do says w2 "$(last w2lines)" "$said" "the message"; done < <(cli w2hang lines)
says w2 "$(panel w2lines)" "$(of_wall w2lines)" "wall 1's panel"
check w2 "$([ "$(control w2lines model "Carry allowance")$(control w2lines model "Carry lines")" = yesno ] && echo yes || echo no)" "the control is then \"Carry allowance\", and is one"
costs w2 w2back '$13,896.00' "Carry allowance"
while read -r said; do says w2 "$(last w2back)" "$said" "the message"; done < <(cli w2lines allowance)
costs w3 w3 '$9,576.00' "wall 1 to demolish"
OUTS="$("$P" estimate "$T/w3.json" | grep -A1 'left out of the job cost, and of everything taken on it: 1 allowance' | sed 's/^ *! //')"
[ -n "$OUTS" ] || check w3 no "the command line's estimate lists no allowance left out"
while read -r said; do for map in w3list w3whole; do says w3 "$(words $map sheet)" "$said" "the price's sheet ($map)"; done; done <<<"$OUTS"
says w3 "$(panel w3)" "$(tail -1 <<<"$OUTS")" "wall 1's panel"
costs w5 w5 '$17,084.25' "Oak on Den at 9"
TWICE="$("$P" estimate "$T/w5.json" | grep -m1 'counted twice: ' | sed 's/^ *! //')"
says w5 "$TWICE" "counted twice: Oak on floor 1" "the estimate"
says w5 "$(last w5)" "$TWICE" "the step that made it"
for map in w5list w5whole; do says w5 "$(words $map sheet)" "$TWICE" "the price's sheet ($map)"; done
# Contract 495N, points 2 and 6 (by hand in the page): beside the price, and over the lines that are in no total.
# (The whole of the words is read: "grep -q" stops at the first and, with pipefail, a long list then reads as a miss.)
check w5 "$(words w5 model | grep -xF "1 counted twice" >/dev/null && echo yes || echo no)" "beside the price: 1 counted twice"
check w5 "$(words w5whole sheet | grep -xF '($1,440.00)' >/dev/null && echo yes || echo no)" "over wall 1's three lines in no total: what they come to, (\$1,440.00)"
says w5 "$(words w5whole sheet)" "3 lines under an allowance, in no total" "the same heading"
check w5 "$(words w3whole sheet | grep -qi "counted twice" && echo no || echo yes)" "before it, nothing was said to be counted twice"
fi

if [[ $ONLY == *roof* ]]; then
echo "== The roof =="
J="$T/roof.json"; begin
"$P" roof "$J" "Main roof" --points "0,0 40,0 40,24 0,24" --pitch 6:12 --eave-height "9 ft" "${K[@]}" >/dev/null
for p in $("$P" show "$J" | grep -oE 'plane-[0-9]{4}' | sort -u); do "$P" set "$J" "$p" allowance 10 "${K[@]}" >/dev/null; done
cp "$J" "$T/ropen.json"
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
at_model 20 5 11.5; park; keep_map r1; shot      # roof/01 w4: the plane on the south side
on "Gable"; park; keep_map r2; shot; save_as r2  # roof/02 a gable
on "Undo"; park; save_as r3
close_window
STEPS
session "$J" "20 12" "$OUT/roof"
costs w4 ropen '$10,733.12' "four planes"; costs w4 r2 '$10,733.14' "the south side a gable"; costs w4 r3 '$10,733.12' "undone"
says w4 "$(last r2)" "plane 1's allowance went with it: \$3,756.59 is out of the job cost" "the message"
says w4 "$(last r2)" "the job cost was \$10,733.12 and is \$10,733.14" "the message"
fi
cp "$T"/map-*.txt "$T"/said-*.txt "$OUT/" 2>/dev/null
echo
if [ $FAILS = 0 ]; then echo "PASS: an allowance in the window, every point"; else echo "FAIL: $FAILS checks"; exit 1; fi
