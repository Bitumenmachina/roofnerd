#!/usr/bin/env bash
# A new job starts with the assemblies in, and what is drawn is priced as drawn (call 400; the points s1 to s10 are in
# demos/startw.md, written before it was built). The real program, a real pointer and keyboard, on a virtual display, from a
# job file that is not there yet: nothing is made at the command line before the window opens.
#
# Run from the repository root:  [BUILDOS_BIN=<folder>] demos/startw.sh [folder for the pictures]
# Every step fails the script if the program does not do what the step says. The job and every figure are made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/startw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/startw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/startw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap '[ -z "${STARTW_KEEP:-}" ] || cp -r "$T" "$STARTW_KEEP"; rm -rf "$T"' EXIT
FAILS=0
pass() { echo "PASS $1: $2"; }
fail() { echo "FAIL $1: $2"; FAILS=$((FAILS + 1)); }
check() { if [ "$2" = yes ]; then pass "$1" "$3"; else fail "$1" "$3"; fi; }
words_in() { awk -F'\t' -v w="$3" -v n="$2" '$1=="text" && $2==w && $3==n {f=1} END {exit !f}' "$1" && echo yes || echo no; }
said_has() { grep -qF -- "$2" "$1" && echo yes || echo no; }
# How many assemblies and rows a saved job holds, as it writes its assemblies out.
assemblies_of() { "$P" export assemblies "$1" "$T/a.csv" >/dev/null 2>&1 || { echo "none"; return; }; python3 -I -c 'import csv,sys; r=list(csv.reader(open(sys.argv[1])))[1:]; print(len({x[0] for x in r if x}), len(r))' "$T/a.csv"; }
# The lines on one thing in a saved job's estimate, from its heading to the next.
lines_of() { "$P" estimate "$1" 2>/dev/null | awk -v n="$2  [$3]" 'index($0, n)==1 {on=1; next} on && /^[^ ]/ {on=0} on && /^  [A-Z]/'; }
figure_of() { lines_of "$1" "$2" "$3" | awk -v l="  $4 " 'index($0, l)==1 {print substr($0, length(l))}' | grep -oE '[0-9]+(\.[0-9]+)? [A-Za-z]+' | head -1; }
LAP="Exterior wall, 2x6, lap siding"; PART="Interior partition, 2x4"

mkdir -p "$T/job"; J="$T/job/first.json"
# The made-up price list, written out as rows by the command line, in the job's folder (s10). It is not in the job until the
# window brings it in.
"$P" sixteen "$T/h.json" --assembled >/dev/null
"$P" export prices "$T/h.json" "$T/job/prices.csv" > "$T/export.txt" 2>&1 || { echo "FAIL s10: the price list was not written: $(cat "$T/export.txt")"; exit 1; }
echo "== The price list: $(head -1 "$T/job/prices.csv" | cut -c1-200)"
for m in "Lap siding" "Plate, 2x6" "Concrete, 4 in slab"; do echo "   $(grep -m1 -F "$m," "$T/job/prices.csv" | cut -c1-200)"; done
[ -e "$J" ] && { echo "FAIL: the job file is there before the window opens"; exit 1; }

cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" JOB="$J" LAP="$LAP" PART="$PART"
. "$PWD/demos/window.sh"
keep_map() { sleep 3; cp "\$T/map.txt" "\$T/map-\$1.txt"; }
keep_said() { cp "\$T/map.txt.said" "\$T/said-\$1.txt" 2>/dev/null || : > "\$T/said-\$1.txt"; }
save_as() { xdotool key F2; drawn_for 3 4; cp "\$JOB" "\$T/\$1.json"; }
bash -n "$T/steps.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps.sh"
WRAP
chmod +x "$T/session.sh"
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
sleep 8; park
shot; keep_map 00; keep_said 00            # 01 a new job, not yet saved
save_as s1                                 # s1: saved before anything is drawn
on "Add level"; sleep 2; typed "Ground, 0 ft, 9 ft"
park
for t in Door Window Floor Wall; do        # s2: each card as the tool is taken up, nothing clicked on it
  on "$t"; drawn_for 2 2; park; keep_map "card-$t"; [ "$t" = Wall ] || esc
done
shot                                       # 02 the Wall card, its field for the thickness empty, its pick read
typed "6 in"                               # the thickness typed into the empty field; the height and the pick as offered
at 0 0                                     # s3: a run round 24 ft by 30 ft
len $(plan_px 10 0) "24 ft"
len $(plan_px 24 10) "30 ft"
len $(plan_px 10 30) "24 ft"
at 0 0                                     # closed on the first corner
esc; park
keep_said s3; shot                         # 03 the four walls, priced as the card said
save_as s3
tool "Door" "3 ft"                         # s4: the width typed into its empty field; its height and sill as offered
at 6 0
esc; park
tool "Window" "4 ft, 3 ft, 3 ft"
at 16 0
esc; park
keep_said s4
save_as s4
tool "Floor" "4 in"                        # s5
at 12 15
esc; park
on "Room"
at 12 15; sleep 2; typed "Great room"
esc; park
keep_said s5; shot                         # 04 the door, the window, the floor and the room
save_as s5
keep_map s6
sheet "Estimate"; sleep 5; park
shot; keep_map s6e                         # 05 s6: the estimate, quantities and no dollars
on "3D"; sleep 10; park
shot                                       # 06 s7: the house in 3D, its walls lap siding
on "Zoom to fit"; sleep 12; park
shot                                       # 07 s7: the same house filling the window, where its courses read (call 444)
on "Plan"; sleep 8; park
tool "Wall" "4 in"                         # s8: the thickness typed over, the pick changed on the card
on "Card assembly"; park
on "Assembly $PART"; park
keep_map s8
at 6 10
len $(plan_px 18 10) "12 ft"
esc; park
keep_said s8
save_as s8
close_window
rm -f "$T/map.txt.said"
mkdir -p "$OUT/opened"; export BUILDOS_SHOTS="$OUT/opened"   # the job opened again numbers its pictures from 01
open_window "$JOB"                         # s9: opened from its file
sleep 8; park
on "Plan"; sleep 6; park
for t in Door Window Floor Wall; do
  on "$t"; drawn_for 2 2; park; keep_map "again-$t"; esc
done
save_as s9
on "Price list"; sleep 3; park             # s10: Import, Price list, the file clicked in the list
keep_map s10list
on "File prices.csv"; sleep 8; park
keep_said s10
shot                                       # opened/01 the price list brought in
save_as s10
sheet "Estimate"; sleep 5; park
shot; keep_map s10e                        # opened/02 the estimate with dollars
close_window
STEPS
rm -f "$T/missing.txt"
timeout 5400 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
echo "  pictures in $OUT"
M="$T/map"
have() { [ -s "$T/$1.json" ] && echo yes || echo no; }

# s1
read -r NA NR <<<"$( [ "$(have s1)" = yes ] && assemblies_of "$T/s1.json" || echo "none 0")"
check s1 "$([ "$NA" = 47 ] && [ "$NR" = 298 ] && "$P" show "$T/s1.json" 2>/dev/null | grep -qF 'Room, hardwood floor' && echo yes || echo no)" "saved at once: $NA assemblies, $NR rows; the rules: $("$P" show "$T/s1.json" 2>/dev/null | grep -F 'priced as' | tr '\n' '|' | cut -c1-200)"
# Call 446: a new job's open items and counts leave out a material nothing on the estimate buys.
cp "$T/map-00.txt" "$OUT/map-00.txt" 2>/dev/null || true
OI0="$(grep -c 'Gravel base' "$T/map-00.txt" || true)"; OIT="$(grep -c 'Open items' "$T/map-00.txt" || true)"; OIK="$(grep -cP '^text\tsheet\t0 values known\t' "$T/map-00.txt" || true)"
check s1b "$([ "$OI0" = 0 ] && [ "$OIT" = 0 ] && [ "$OIK" = 1 ] && echo yes || echo no)" "a new job, nothing drawn: rows of the sheet naming a material of the starter: $OI0 (0); a table of open items: $OIT (0); the sheet says \"0 values known\": $OIK (1)"
# s2
S2=""; for t in Wall Door Window Floor; do case $t in Wall) w="$LAP";; Door) w="Entry door";; Window) w="Window";; Floor) w="Slab on grade, 4 in";; esac
  S2="$S2$t:$(words_in "$M-card-$t.txt" "$w" model) "; done
check s2 "$([[ "$S2" != *no* ]] && echo yes || echo no)" "each card reads its pick: $S2"
# s3
W="wall"
check s3a "$([ "$(said_has "$T/said-s3.txt" "priced as \"$LAP\", by its type \"$LAP, 6 in\"")" = yes ] && echo yes || echo no)" "said: $(grep -F 'priced as' "$T/said-s3.txt" 2>/dev/null | tail -1 | cut -c1-160)"
F3=""; for w in "wall 1" "wall 2"; do for l in "Studs, 2x6 at 16 in" "Plates, 2x6" "Wall sheathing" "Lap siding" "Weather barrier"; do F3="$F3$w $l=$(figure_of "$T/s3.json" "$w" wall "$l"); "; done; done
check s3b "$([[ "$F3" == *"wall 1 Studs, 2x6 at 16 in=21.00 EA;"* && "$F3" == *"wall 1 Plates, 2x6=5 pieces"* && "$F3" == *"wall 1 Wall sheathing=7.09 sheets"* && "$F3" == *"wall 1 Lap siding=237.60 SF"* && "$F3" == *"wall 1 Weather barrier=0.26 roll"* && "$F3" == *"wall 2 Studs, 2x6 at 16 in=26.00 EA"* && "$F3" == *"wall 2 Plates, 2x6=7 pieces"* && "$F3" == *"wall 2 Wall sheathing=8.86 sheets"* && "$F3" == *"wall 2 Lap siding=297.00 SF"* && "$F3" == *"wall 2 Weather barrier=0.33 roll"* ]] && echo yes || echo no)" "by hand, on the face drawn (24 ft and 30 ft, call 487) and with the starter's waste (contract 452B2): 21 EA, 5 pieces, 216/32 x 1.05 = 7.09 sheets, 216 x 1.10 = 237.60 SF, 0.26 roll; 26 EA, 7 pieces, 270/32 x 1.05 = 8.86 sheets, 297 SF, 0.33 roll. The program: $F3"
# s4
check s4 "$([ "$(figure_of "$T/s4.json" "door 1" door "Exterior casing")" = "16.33 LF" ] && [ "$(figure_of "$T/s4.json" "window 1" window "Exterior casing")" = "14.00 LF" ] && [ "$(figure_of "$T/s4.json" "wall 1" wall "Lap siding")" = "202.40 SF" ] && echo yes || echo no)" "door casing $(figure_of "$T/s4.json" "door 1" door "Exterior casing") (16.33), window casing $(figure_of "$T/s4.json" "window 1" window "Exterior casing") (14.00), wall 1 siding $(figure_of "$T/s4.json" "wall 1" wall "Lap siding") (184.00 x 1.10 = 202.40); door lines $(lines_of "$T/s4.json" "door 1" door | wc -l) (5), window lines $(lines_of "$T/s4.json" "window 1" window | wc -l) (6)"
# s5
check s5 "$([ "$(figure_of "$T/s5.json" "floor 1" floor "Excavation and grading")" = "720.00 SF" ] && [ "$(figure_of "$T/s5.json" "floor 1" floor "Concrete, 4 in slab")" = "9.33 CY" ] && [ "$(said_has "$T/said-s5.txt" "Room, hardwood floor")" = yes ] && echo yes || echo no)" "floor: excavation $(figure_of "$T/s5.json" "floor 1" floor "Excavation and grading") (720), gravel $(figure_of "$T/s5.json" "floor 1" floor "Gravel base, 4 in") (8.89 CY), concrete $(figure_of "$T/s5.json" "floor 1" floor "Concrete, 4 in slab") (9.33 CY); room hardwood $(figure_of "$T/s5.json" "Great room" room "Hardwood flooring") (700.35 by hand); said: $(grep -F 'Room, hardwood' "$T/said-s5.txt" 2>/dev/null | tail -1 | cut -c1-140)"
# s6
"$P" estimate "$T/s5.json" > "$T/est5.txt" 2>&1 || true
DOLLARS="$(grep -cE '\$[0-9]' "$T/est5.txt" || true)"
NOTP="$(awk -F'\t' '$1=="text" && $2=="model" && $3 ~ /^[0-9]+ lines?, no price$/ {print $3}' "$M-s6.txt" | head -1)"
check s6 "$([ "$DOLLARS" = 0 ] && [ -n "$NOTP" ] && echo yes || echo no)" "the estimate's lines with a dollar figure: $DOLLARS; a line as it reads: $(grep -m1 -F 'Lap siding' "$T/est5.txt" | tr -s ' ' | cut -c1-140); the window's price: $NOTP"
# s7: what the window dresses each wall in is the model's (`finish::dress`, which the scene draws from); `buildos finishes`
# says it from the same function. And the picture 06, read.
"$P" finishes "$T/s5.json" > "$T/finishes.txt" 2>&1 || true
NLAP="$(grep -cE '^  wall [1-4] \(wall-[0-9]+\): lap siding, on its (south|east|north|west) face' "$T/finishes.txt" || true)"
check s7 "$([ "$NLAP" = 4 ] && echo yes || echo no)" "walls dressed in lap siding on their outside face: $NLAP of 4 (4); read the pictures $OUT/06-model.png and 07-model.png"
# s8
SAME="$([ "$(lines_of "$T/s5.json" "wall 1" wall)$(lines_of "$T/s5.json" "wall 2" wall)" = "$(lines_of "$T/s8.json" "wall 1" wall)$(lines_of "$T/s8.json" "wall 2" wall)" ] && [ -n "$(lines_of "$T/s8.json" "wall 1" wall)" ] && echo yes || echo no)"
check s8 "$([ "$(figure_of "$T/s8.json" "wall 5" wall "Studs, 2x4 at 16 in")" = "11.00 EA" ] && [ "$(figure_of "$T/s8.json" "wall 5" wall "Plates, 2x4")" = "3 pieces" ] && [ "$SAME" = yes ] && echo yes || echo no)" "wall 5 studs $(figure_of "$T/s8.json" "wall 5" wall "Studs, 2x4 at 16 in") (11.00), plates $(figure_of "$T/s8.json" "wall 5" wall "Plates, 2x4") (3), board $(figure_of "$T/s8.json" "wall 5" wall "Gypsum board, both sides") (7.43 sheets); walls 1 and 2 as they were, line for line: $SAME"
# s9
read -r NA9 NR9 <<<"$( [ "$(have s9)" = yes ] && assemblies_of "$T/s9.json" || echo "none 0")"
# (The words in the price box, at the top of the window, are not the card's: it reads "Not priced" too since contract 495N.)
R9=""; for t in Wall Door Window Floor; do R9="$R9$t: $(awk -F'\t' '$1=="text" && $2=="model" && $5>70 && ($3=="Not priced" || $3 ~ /^(Exterior|Interior|Entry|Window$|Slab|Framed)/) {print $3}' "$M-again-$t.txt" 2>/dev/null | head -1); "; done
check s9 "$([ "$NA9" = 47 ] && [ "$NR9" = 298 ] && [ "$R9" = "Wall: $PART; Door: Entry door; Window: Window; Floor: Slab on grade, 4 in; " ] && echo yes || echo no)" "opened again and saved: $NA9 assemblies, $NR9 rows; the cards read: $R9"
# s10
"$P" estimate "$T/s10.json" > "$T/est10.txt" 2>&1 || true
amount() { lines_of "$T/s10.json" "$1" "$2" | awk -v l="  $3 " 'index($0, l)==1' | grep -oE '\$[0-9,]+\.[0-9]{2}' | tail -1; }
A1="$(amount "wall 2" wall "Plates, 2x6")"; A2="$(amount "wall 2" wall "Lap siding")"; A3="$(amount "floor 1" floor "Concrete, 4 in slab")"
REC="$(sed -n '/^THE RECAP/,/^BY DIVISION/p' "$T/est10.txt" | grep -E '^  (Material|Labor|Job cost|PRICE) ' | tr -s ' ' | tr '\n' '|')"
check s10a "$([ "$(said_has "$T/said-s10.txt" "Imported the price list “prices”")" = yes ] && [ "$(grep -cE '\$[0-9]' "$T/est10.txt" || true)" -gt 0 ] && echo yes || echo no)" "said: $(grep -m1 -F "Imported the price list" "$T/said-s10.txt" | cut -c1-200)"
check s10b "$([ "$A1" = '$95.20' ] && [ "$A2" = '$1,291.95' ] && [ "$A3" = '$1,539.99' ] && echo yes || echo no)" "by hand \$95.20, 297 SF x \$4.35 = \$1,291.95, \$1,539.99; the program: $A1, $A2, $A3"
check s10c "$([[ "$REC" == *"PRICE Unknown"* ]] && [[ "$REC" == *"Job cost ~\$"* ]] && echo yes || echo no)" "the recap: $REC"
cp "$T"/said-*.txt "$T"/est*.txt "$OUT/" 2>/dev/null || true
echo
[ "$FAILS" = 0 ] || { echo "$FAILS failed"; exit 1; }
echo "all passed"
