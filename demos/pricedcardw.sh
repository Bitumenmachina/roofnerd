#!/usr/bin/env bash
# What a tool draws is priced as its card says (call 378, M2Wb; the lines c0 to c10 are in demos/pricedcardw.md, written
# before it was built). The real program, a real pointer and keyboard, on a virtual display, from an empty job.
#
# One session on a made-up job: the starter's assemblies brought in from the window, a level 9 ft high; the Wall tool's card
# read (c1) and picked (c2), wall 1 undone and done again (c8), wall 2 as the card stands (c3), wall 3 in brick (c4), wall 4
# not priced (c5), the tool taken up again with its pick kept and a run of walls drawn (c6), the job of c3 opened again with the card left alone (c6b, last), then a door, a window
# and a floor each picked on its card (c7). Every wall of c2 to c5 is 20 ft long, 9 ft high, no opening: 180 SF a face.
# c9 sets the saved job's estimate against the same four walls drawn at the command line; c10 is pricedw, draww, toolsw,
# tracew and firstw, run by tools/window-run.sh beside this one.
#
# Run from the repository root:  [BUILDOS_BIN=<folder>] demos/pricedcardw.sh [folder for the pictures]
# Every step fails the script if the program does not do what the step says. The job and every figure are made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/pricedcardw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/pricedcardw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/pricedcardw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap '[ -z "${PRICEDCARDW_KEEP:-}" ] || cp -r "$T" "$PRICEDCARDW_KEEP"; rm -rf "$T"' EXIT
A=(--status Assumed --source made-up)
FAILS=0
pass() { echo "PASS $1: $2"; }
fail() { echo "FAIL $1: $2"; FAILS=$((FAILS + 1)); }
check() { if [ "$2" = yes ]; then pass "$1" "$3"; else fail "$1" "$3"; fi; }
first() { grep -oE '[a-z]+-[0-9]{4}' <<<"$1" | head -1; }
# A control of a window on a map kept; the words of a window as it letters them; what was said.
inmap() { awk -F'\t' -v w="$3" -v n="$2" '$1==w && $2==n {f=1} END {exit !f}' "$1" && echo yes || echo no; }
# (The words in the price box, at the top of the window, are not the card's: it reads "Not priced" too since contract 495N.)
words_in() { awk -F'\t' -v w="$3" -v n="$2" '$1=="text" && $2==w && $3==n && (w!="model" || $5>70) {f=1} END {exit !f}' "$1" && echo yes || echo no; }
mapsentence() { awk -F'\t' '$1=="text" && $2=="sheet" && index($3, "Nothing is priced on")==1 {print $3; exit}' "$1"; }
said_has() { grep -qF -- "$2" "$1" && echo yes || echo no; }
# The lines on one thing in a saved job's estimate, as the estimate sheet prints them: from its heading to the next.
# (A line's own cost type is written after it in brackets, "Brick veneer [Subcontract]": a section ends at the next line that is not indented.)
lines_of() { "$P" estimate "$1" 2>/dev/null | awk -v n="$2  [wall]" 'index($0, n)==1 {on=1; next} on && /^[^ ]/ {on=0} on && /^  [A-Z]/'; }
figure_of() { lines_of "$1" "$2" | awk -v l="  $3 " 'index($0, l)==1' | grep -oE '[0-9]+\.[0-9]+ [A-Za-z]+' | head -1; }
types_of() { "$P" show "$1" 2>/dev/null | grep -E '^  type-[0-9]{4}  (6 in wall|.*, 6 in  \[type\]$)' | sed -E 's/^  type-[0-9]{4}  //; s/  \[type\]$//'; }
LAP="Exterior wall, 2x6, lap siding"
BRICK="Exterior wall, 2x6, brick veneer"

J="$T/job.json"
"$P" new "$J" "Drawn in the window (not a real job)" >/dev/null
echo "== The job: empty; the session =="
cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" JOB="$J" LAP="$LAP" BRICK="$BRICK"
. "$PWD/demos/window.sh"
keep_map() { sleep 3; cp "\$T/map.txt" "\$T/map-\$1.txt"; }
keep_said() { cp "\$T/map.txt.said" "\$T/said-\$1.txt" 2>/dev/null || : > "\$T/said-\$1.txt"; }
save_as() { xdotool key F2; drawn_for 3 4; cp "\$JOB" "\$T/\$1.json"; }
# The estimate window read from where it is to six turns of the wheel down, kept as one map, and back to where it was.
read_sheet() { local i; sleep 1.5; cp "\$T/map.txt" "\$T/map-\$1.txt"; for i in 1 2 3 4 5 6; do xdotool mousemove 2000 600; drawn_for 1 0.3; xdotool click --repeat 3 --delay 60 5; drawn_for 2 1.2; cat "\$T/map.txt" >> "\$T/map-\$1.txt"; done; xdotool click --repeat 24 --delay 60 4; drawn_for 2 1.5; }
bash -n "$T/steps.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps.sh"
WRAP
chmod +x "$T/session.sh"
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
sleep 8; park
on "Sample assemblies"; park
on "Add level"; sleep 2; typed "Ground, 0 ft, 9 ft"
park; save_as empty                       # the empty job: the starter's assemblies and a level
tool "Wall" "6 in, 9 ft"
park; shot; keep_map 01                   # the Wall tool's card: what the next wall is priced as
[ -n "$(where model "Card assembly")" ] || { echo "the Wall tool's card has no control named Card assembly" > "$T/c0.txt"; close_window; exit 0; }
on "Card assembly"; park
shot; keep_map 02                         # the list: the assemblies that go on a wall, their counts, and Not priced
on "Assembly $LAP"; park
keep_map 02p                              # the card after the pick
on "Centerline"; sleep 3                 # the figures here are on the walls' center lines (call 487)
at -30 10                                 # wall 1: 20 ft east
len $(plan_px -10 10) "20 ft"
park; shot                                # wall 1 drawn: the window says what it is priced as (taken before Esc says something else)
esc; park
keep_said 02; keep_map 02w; shot         # n2: wall 1 has its lines and no price: the price box
save_as c2
on "Undo"; sleep 6; park
save_as c8                                # c8: the wall and its type gone in one step
keep_map 08
on "Redo"; sleep 6; park                  # and done again
save_as c8r
at -30 5                                  # wall 2, the card as it stands
len $(plan_px -10 5) "20 ft"
esc; park
save_as c3
on "Card assembly"; park
on "Assembly $BRICK"; park
at -30 0                                  # wall 3, brick veneer
len $(plan_px -10 0) "20 ft"
esc; park
keep_said 04
save_as c4
on "Card assembly"; park
on "Not priced"; park
keep_map 05p
at -30 -5                                 # wall 4, not priced
len $(plan_px -10 -5) "20 ft"
esc; park
save_as c5
shot; keep_map 04                         # four walls, three make-ups and one not priced; the sheet lists them
read_sheet 04s; park                      # n3: the sheet down to its Open items
sheet "Estimate"; sleep 5; park
shot; keep_map 05                         # the Estimate: the unpriced sentence counts 1 wall
sheet_at "Assembly"; sleep 5; park
sheet_at "1 wall, 6 in wall"; sleep 5; park
shot; keep_map 05g                        # its list opened on the wall not priced: each assembly with its count of line items
esc; esc; park                            # the tool put away
tool "Wall" "6 in, 9 ft"
park; keep_map 06                         # c6: taken up again, the card not touched
shot                                      # the pick is kept: the card still reads Not priced (call 380)
at 5 -5                                   # a run of walls round a room: the floor of c7 fills it
len $(plan_px 25 -5) "20 ft"
len $(plan_px 25 10) "15 ft"
len $(plan_px 5 10) "20 ft"
at 5 -5                                   # and back to the first corner
esc; park
keep_said 06
esc; park
tool "Door" "3 ft, 7 ft, 0 ft"
on "Card assembly"; park
keep_map 07d
shot                                      # the Door's list
on "Assembly Interior door"; park
at -20 10                                 # in wall 1
park; shot                                # the door set: the window says what it is priced as
esc; park
keep_said 07d
tool "Window" "4 ft, 3 ft, 3 ft"
on "Card assembly"; park
on "Assembly Window"; park
shot                                      # the Window's card after its pick
at -20 5                                  # in wall 2
esc; park
keep_said 07w
tool "Floor" "4 in"
on "Card assembly"; park
on "Assembly Framed floor"; park
shot                                      # the Floor's card after its pick
at 15 2                                   # inside the run's walls
esc; park
keep_said 07f
shot                                      # the door, the window and the floor drawn, each priced as its card said
save_as c7
close_window
rm -f "$T/map.txt.said"
mkdir -p "$OUT/opened"; export BUILDOS_SHOTS="$OUT/opened"   # a window opened numbers its pictures from 01 again
open_window "$T/c3.json"                  # c6b: the job saved after c3, opened again
sleep 8; park
on "Plan"; sleep 8; park
tool "Wall" "6 in, 9 ft"
park; keep_map 06b
shot                                      # opened/01 a job opened, the card not touched: it reads what its 6 in type is priced as
on "Centerline"; sleep 3                 # the figures here are on the walls' center lines (call 487)
at -30 7.5                                # between walls 1 and 2: clear of what is said at the lower left
len $(plan_px -10 7.5) "20 ft"
esc; park
keep_said 06b
close_window
STEPS
rm -f "$T/missing.txt"
timeout 4800 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/c0.txt" ]; then fail c0 "$(cat "$T/c0.txt"): the program has nothing to pick; the rest is not run"; echo "$FAILS failed"; exit 1; fi
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
echo "  pictures in $OUT"

M="$T/map"
check c0 "$(inmap "$M-01.txt" "Card assembly" model)" "the Wall tool's card has a control named \"Card assembly\""
check c1 "$([ "$(inmap "$M-01.txt" "Card assembly" model)" = yes ] && [ "$(words_in "$M-01.txt" "Not priced" model)" = yes ] && echo yes || echo no)" "beside it \"Not priced\": the job has no 6 in wall type"
N13="$(awk -F'\t' '$1=="text" && $2=="model" && $3 ~ /^[0-9]+ line items?$/' "$M-02.txt" | wc -l)"
ROWS="$(awk -F'\t' '$1=="model" && index($2, "Assembly ")==1 {print substr($2, 10)}' "$M-02.txt" | tr '\n' '|')"
check c2a "$([ "$(inmap "$M-02.txt" "Assembly $LAP" model)" = yes ] && [ "$(inmap "$M-02.txt" "Assembly $BRICK" model)" = yes ] && [ "$(inmap "$M-02.txt" "Not priced" model)" = yes ] && [ "$(inmap "$M-02.txt" "Assembly Framed floor" model)" = no ] && [ "$(words_in "$M-02.txt" "20 line items" model)" = yes ] && [ "$N13" -ge 2 ] && echo yes || echo no)" "the list: ${ROWS}Not priced; $N13 counts of line items, lap siding's 20"
check c2b "$(words_in "$M-02p.txt" "$LAP" model)" "the card after the pick reads \"$LAP\""
W1="$(grep -oE "Added [^,.]*, 20' 0\" long\." "$T/said-02.txt" | head -1)"
check c2c "$([ -n "$W1" ] && [ "$(said_has "$T/said-02.txt" "priced as \"$LAP\", by its type \"$LAP, 6 in\"")" = yes ] && echo yes || echo no)" "said: ${W1:-no Added line}; $(grep -F 'priced as' "$T/said-02.txt" | tail -1 | cut -c1-140)"
check c2d "$([ "$(figure_of "$T/c2.json" "wall 1" "Lap siding")" = "198.00 SF" ] && echo yes || echo no)" "saved, wall 1's lap siding: $(figure_of "$T/c2.json" "wall 1" "Lap siding")"
check c3 "$([ "$(types_of "$T/c3.json" | wc -l)" = 1 ] && [ "$(figure_of "$T/c3.json" "wall 1" "Lap siding")" = "198.00 SF" ] && [ "$(figure_of "$T/c3.json" "wall 2" "Lap siding")" = "198.00 SF" ] && echo yes || echo no)" "6 in wall types: $(types_of "$T/c3.json" | tr '\n' '|'); lap siding on walls 1 and 2: $(figure_of "$T/c3.json" "wall 1" "Lap siding"), $(figure_of "$T/c3.json" "wall 2" "Lap siding")"
SAME12="$([ "$(lines_of "$T/c3.json" "wall 1")$(lines_of "$T/c3.json" "wall 2")" = "$(lines_of "$T/c4.json" "wall 1")$(lines_of "$T/c4.json" "wall 2")" ] && [ -n "$(lines_of "$T/c3.json" "wall 1")" ] && echo yes || echo no)"
check c4 "$([ "$(types_of "$T/c4.json" | wc -l)" = 2 ] && [ "$(figure_of "$T/c4.json" "wall 3" "Brick veneer")" = "180.00 SF" ] && [ -z "$(lines_of "$T/c4.json" "wall 3" | grep -F 'Lap siding')" ] && [ "$SAME12" = yes ] && echo yes || echo no)" "6 in wall types: $(types_of "$T/c4.json" | tr '\n' '|'); wall 3's brick veneer $(figure_of "$T/c4.json" "wall 3" "Brick veneer"); walls 1 and 2 as they were, line for line: $SAME12"
S5="$(mapsentence "$M-05.txt")"
check c5 "$([ "$(types_of "$T/c5.json" | grep -cx '6 in wall')" = 1 ] && [ -z "$(lines_of "$T/c5.json" "wall 4")" ] && [[ "$S5" == "Nothing is priced on 1 thing that could be (1 wall)"* ]] && [ "$(words_in "$M-05p.txt" "Not priced" model)" = yes ] && echo yes || echo no)" "wall 4 has no line; its type \"6 in wall\"; the sentence: $S5"
N5="$(awk -F'\t' '$1=="text" && $2=="sheet" && $3 ~ /^[0-9]+ line items?$/' "$M-05g.txt" | wc -l)"
check c5b "$([ "$(awk -F'\t' '$1=="text" && $2=="sheet" && $3=="Not priced"' "$M-04.txt" | wc -l)" = 1 ] && echo yes || echo no)" "the sheet's list of walls says \"Not priced\" on one row (call 381, C4): $(awk -F'\t' '$1=="text" && $2=="sheet" && $3=="Not priced"' "$M-04.txt" | wc -l)"
check p4 "$([ "$(inmap "$M-05g.txt" "Assembly $LAP" sheet)" = yes ] && [ "$(words_in "$M-05g.txt" "20 line items" sheet)" = yes ] && [ "$N5" -ge 8 ] && echo yes || echo no)" "the Estimate's list (call 378 point 4, beside c5): $N5 counts of line items, lap siding's 20"
check c6 "$([ "$(words_in "$M-06.txt" "Not priced" model)" = yes ] && [ "$(words_in "$M-06.txt" "$LAP" model)" = no ] && [ "$(types_of "$T/c7.json" | wc -l)" = 3 ] && [ -z "$(lines_of "$T/c7.json" "wall 5")$(lines_of "$T/c7.json" "wall 8")" ] && echo yes || echo no)" "taken up again the card still reads \"Not priced\" (call 380); the run's walls are not priced; 6 in wall types in the job: $(types_of "$T/c7.json" | wc -l)"
check c6b "$([ "$(words_in "$M-06b.txt" "$LAP" model)" = yes ] && [ "$(said_has "$T/said-06b.txt" "priced as \"$LAP\", by its type \"$LAP, 6 in\"")" = yes ] && echo yes || echo no)" "a job opened, the card not touched, reads \"$LAP\"; said: $(grep -F 'priced as' "$T/said-06b.txt" 2>/dev/null | tail -1 | cut -c1-140)"
check c7a "$([ "$(inmap "$M-07d.txt" "Assembly Interior door" model)" = yes ] && [ "$(said_has "$T/said-07d.txt" "priced as \"Interior door\", by its type \"Interior door, 3 ft by 7 ft\"")" = yes ] && echo yes || echo no)" "the door: $(grep -F 'Interior door' "$T/said-07d.txt" | tail -1 | cut -c1-140)"
check c7b "$(said_has "$T/said-07w.txt" "priced as \"Window\", by its type \"Window, 4 ft by 3 ft\"")" "the window: $(grep -F 'priced as "Window"' "$T/said-07w.txt" | tail -1 | cut -c1-140)"
check c7c "$(said_has "$T/said-07f.txt" "priced as \"Framed floor\", by its type \"Framed floor, 4 in\"")" "the floor: $(grep -F 'Framed floor' "$T/said-07f.txt" | tail -1 | cut -c1-140)"
nostamp() { grep -v '"timestamp":' "$1"; }
check c8 "$([ "$(nostamp "$T/c8.json")" = "$(nostamp "$T/empty.json")" ] && [ "$(nostamp "$T/c8r.json")" = "$(nostamp "$T/c2.json")" ] && echo yes || echo no)" "Undo: the saved job against the empty job's, its day stamp set aside: $(diff <(nostamp "$T/c8.json") <(nostamp "$T/empty.json") | wc -l) lines differ; done again, against wall 1's: $(diff <(nostamp "$T/c8r.json") <(nostamp "$T/c2.json") | wc -l)"

# n1 to n4 (contract 495N; by hand in the page): what the price leaves out is one count, in both windows and as the estimate prints it.
box_says() { awk -F'\t' -v n="$2" '$1=="text" && $2=="model" && $3==n && $5<=70 {f=1} END {exit !f}' "$1" && echo yes || echo no; }
counts() { awk -F'\t' -v w="$2" '$1=="text" && $2==w && $3 ~ /^[0-9]+ lines?, no price$/ {print $3}' "$1" | sort -u | tr '\n' '|'; }
check n1 "$([ "$(inmap "$M-01.txt" "Job price" model)" = no ] && [ -z "$(counts "$M-01.txt" model)" ] && echo yes || echo no)" "an empty job has no price box"
check n2 "$([ "$(inmap "$M-02w.txt" "Job price" model)" = yes ] && [ "$(box_says "$M-02w.txt" "Not priced")" = yes ] && [ "$(counts "$M-02w.txt" model)" = "17 lines, no price|" ] && echo yes || echo no)" "wall 1 drawn, nothing with a price: the price box reads \"Not priced\", and $(counts "$M-02w.txt" model) by hand 17"
CLI5="$("$P" estimate "$T/c5.json" | sed -n 's/^ *left out of the job cost, and of everything taken on it: //p')"
check n3 "$([ "$(counts "$M-04.txt" model)" = "51 lines, no price|" ] && [ "$(counts "$M-04s.txt" sheet)" = "51 lines, no price|" ] && [ "$CLI5" = "51 lines, no price" ] && echo yes || echo no)" "four walls: the price says $(counts "$M-04.txt" model) Open items $(counts "$M-04s.txt" sheet) the estimate as printed $CLI5; by hand 51"
check n4 "$(box_says "$M-04.txt" "1 drawn, no line")" "beside it, wall 4: \"1 drawn, no line\""

# c9: the same four walls at the command line, the two types' rules said by set priced_as.
TW="$T/twin.json"
"$P" new "$TW" "Drawn in the window (not a real job)" >/dev/null
"$P" import assemblies "$TW" starter >/dev/null
LEVEL="$(first "$("$P" level "$TW" "Ground" --elevation "0 ft" --height "9 ft" "${A[@]}")")"
TLAP="$(first "$("$P" type "$TW" wall "$LAP, 6 in" --thickness "6 in" "${A[@]}")")"
"$P" wall "$TW" "$LEVEL" "$TLAP" --points "-30,10 -10,10" --height "9 ft" "${A[@]}" >/dev/null
"$P" wall "$TW" "$LEVEL" "$TLAP" --points "-30,5 -10,5" --height "9 ft" "${A[@]}" >/dev/null
TBRICK="$(first "$("$P" type "$TW" wall "$BRICK, 6 in" --thickness "6 in" "${A[@]}")")"
"$P" wall "$TW" "$LEVEL" "$TBRICK" --points "-30,0 -10,0" --height "9 ft" "${A[@]}" >/dev/null
TNONE="$(first "$("$P" type "$TW" wall "6 in wall" --thickness "6 in" "${A[@]}")")"
"$P" wall "$TW" "$LEVEL" "$TNONE" --points "-30,-5 -10,-5" --height "9 ft" "${A[@]}" >/dev/null
"$P" set "$TW" "$LAP, 6 in" priced_as "$LAP" >/dev/null
"$P" set "$TW" "$BRICK, 6 in" priced_as "$BRICK" >/dev/null
"$P" export estimate "$T/c5.json" "$T/win.csv" >/dev/null 2>&1 || true; "$P" export estimate "$TW" "$T/twin.csv" >/dev/null 2>&1 || true
python3 -I - "$T/win.csv" "$T/twin.csv" > "$T/csv.txt" <<'PY'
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
for x, y in list(zip(a, b))[:400]:
    if x != y:
        print("  window:", x); print("  twin:  ", y); break
PY
check c9 "$([ "$(said_has "$T/csv.txt" "same ")" = yes ] && echo yes || echo no)" "the estimate's CSV, the window's four walls against the command line's (each line's \"where from\" set aside): $(head -3 "$T/csv.txt" | tr '\n' ' ' | cut -c1-400)"

echo
echo "c10: pricedw, draww, toolsw, tracew and firstw are run by tools/window-run.sh beside this one"
[ "$FAILS" = 0 ] || { echo "$FAILS failed"; exit 1; }
echo "all passed"
