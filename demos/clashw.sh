#!/usr/bin/env bash
# Fittings, connections and clashes in the application. A small job is made at the command
# line: four walls, a duct with a corner and a branch, an air handler over the duct's end,
# and a pipe drawn through the duct. Then, in the window, on the plan: the sheet's Clashes
# tab lists what is in the same space as what and the model marks where; a fitting is put
# on the corner and on the branch with one click each; the duct is joined to the air
# handler with one click, which takes that clash off the list; a clash picked on the sheet
# selects the run on the model. Then the saved job is read back.
# Then, call 490 (demos/clashw.md): the made-up whole house with Clashes on, its marks and its list.
# Run from the repository root:  demos/clashw.sh [folder for the pictures]
#
# It drives the real program with a real pointer and keyboard and has the program save a
# picture of both windows after each step. Here it runs on a virtual display, which needs
# Xvfb, xdotool and a Vulkan driver (Mesa's software one will do). The job is made up.
# Every step fails the script if the program does not do what it says.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/clashw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/clashw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/clash}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1"; }

echo "== The job, made at the command line =="
"$P" new "$J" "Fitted and checked in the window (not a real job)"
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
DT="$(made "$("$P" type "$J" duct "6 in round" --round "6 in" "${K[@]}")")"
PT="$(made "$("$P" type "$J" pipe "1 in" --round "1 in" "${K[@]}")")"
AIR="$(made "$("$P" system "$J" "Supply air" "Supply Air")")"
COLD="$(made "$("$P" system "$J" "Cold water" "Domestic Cold Water")")"
"$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" >/dev/null
"$P" run "$J" "$S" duct "$DT" --points "2,2 10,2 10,14" --height "8 ft" --system "$AIR" "${K[@]}" >/dev/null
"$P" run "$J" "$S" duct "$DT" --points "6,2 6,10" --height "8 ft" --system "$AIR" "${K[@]}" >/dev/null
"$P" place "$J" "$S" equipment "Air handler" --at "2,2" --offset "6 ft" --size "2,2,4" --system "$AIR" "${K[@]}" >/dev/null
"$P" run "$J" "$S" pipe "$PT" --points "4,1 4,15" --height "8 ft" --system "$COLD" "${K[@]}" >/dev/null
# The duct's first 12 in are in the air handler, and the 1 in pipe crosses the 6 in duct at
# one height: 3 in + 1/2 in.
"$P" clashes "$J" | tee "$T/before.txt" | head -3 | sed 's/^/    /'
grep -q "^In the same space: 2" "$T/before.txt" || { echo "FAIL: wanted two clashes to begin with"; exit 1; }
cp "$J" "$T/before.json"

echo
echo "== The session: the Clashes tab, a fitting on the corner and on the branch, the duct joined to the air handler, a clash picked =="
# On the 1600 by 960 model window the plan is 32 pixels to the foot, and the plan's (0, 0),
# the outside corner of the walls' lines, is at (416, 736). The sheet is to its right.
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
keepf() { drawn_for 3 3; cp "\$BUILDOS_MAP" "\$T/f-\$1.txt"; }   # what stands on the screen then (contract 472F)
open_window "$J"
on "Level ground"                       # the level, ground
xdotool key t; drawn_for 3 6                  # the plan
sheet "Clashes"                         # the sheet's Clashes tab
park
shot                                    # 01 two clashes listed, and marked on the plan
on "Fitting"                            # Fitting, where runs meet
xdotool mousemove \$(plan_px 10 2); drawn_for 2 2      # the duct's corner, (10, 2)
shot                                    # 02 about to put a fitting on the corner
hold_button 1; drawn_for 3 4
park
shot                                    # 03 an elbow
at 6 2                           # where the branch meets the duct's side, (6, 2)
park
shot                                    # 04 a tee, and the duct cut there
xdotool key F2; drawn_for 3 3; cp "$J" "\$T/tee.json"   # the job with the tee on, the duct not yet joined
esc
on "Connect"                            # Connect a run to what it ends at
at 2 2                           # the duct's end in the air handler, (2, 2)
esc
park
shot                                    # 05 joined: one clash left
click 2000 205                          # that clash, on the sheet
park
keepf 06; echo "\$(plan_px 3.9583 1) \$(plan_px 4.0417 15)" > "$T/pipe-box"; echo "\$(plan_px 3.75 1.75) \$(plan_px 4.25 2.25)" > "$T/cross-box"
shot                                    # 06 the pipe selected on the model
xdotool key t; drawn_for 3 6
shot                                    # 07 the same in 3D
xdotool key F2; drawn_for 3 3                 # save
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1200 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
ls "$OUT" | tr '\n' ' '; echo
for n in 01 02 03 04 05 06 07; do
  [ "$OUT/$n-model.png" -nt "$T/before.json" ] && [ "$OUT/$n-sheet.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n of both windows from this run"; exit 1; }
done
echo "  14 pictures saved to $OUT (model and sheet, after each of 7 steps)"

echo
echo "== What the panel and the label hold of the pipe (contract 472F) =="
picked() { python3 -I demos/picked.py "$T/f-$1.txt" "${@:2}" || exit 1; }
# The 1 in cold water pipe along 4 ft east from 1 ft to 15 ft north, 14 ft of it, still through the 6 in duct.
picked 06 figure "Length" "14.00"
picked 06 figure "Size" "1 in"
picked 06 figure "System" "Cold water"
picked 06 reads "Clash: "
picked 06 clear "Tag pipe 1" $(cat "$T/pipe-box")
# The clash's own mark is off the crossing: the duct is 6 in wide there, at (4, 2).
picked 06 clear "Tag clash duct and pipe" $(cat "$T/cross-box")

echo
echo "== What the session left in the saved job =="
"$P" check "$J"
"$P" takeoff "$J" | tr -s ' ' > "$T/takeoff.txt"
"$P" clashes "$J" > "$T/after.txt"
says() { grep -qF -- "$2" "$3" || { echo "FAIL: $1: not said: $2"; cat "$3"; exit 1; }; printf '    %s\n' "$2"; }
# The duct is 8 + 12 + 8 = 28 LF still, in four pieces now that the tee has cut one. What
# was put in the window is Assumed, so the tee, the elbow and the cut duct are flagged.
says "the duct" "28.00 LF" "$T/takeoff.txt"
says "the elbow" "Bend 6 in round elbow: 1 EA" "$T/takeoff.txt"
says "the tee" "Tee 6 in round tee: 1 EA" "$T/takeoff.txt"
# Joined to the air handler, the supply air is open at the corner piece's far end and at
# the branch's far end, and nowhere does a run meet another with no fitting.
says "what is joined" "joined: 1 network; 2 open ends; 0 places" "$T/takeoff.txt"
# A fitting set on a run changes nothing known of its line (call 472 point 7,
# demos/fittingkeeps.md): with the tee on, both clashes are findings still.
[ -s "$T/tee.json" ] || { echo "FAIL: the job was not saved with the tee on"; exit 1; }
"$P" clashes "$T/tee.json" > "$T/tee.txt"
says "with the tee on" "In the same space: 2 (2 findings)" "$T/tee.txt"
# One clash left: the pipe through the duct, 3 in + 1/2 in. Both are from the plan, and
# the duct's line was not moved by the cut, so it is a finding.
says "one clash left" "In the same space: 1 (1 finding)" "$T/after.txt"
says "which" "in each other by 3.50 in, at (4, 2, 8)" "$T/after.txt"
python3 - "$J" <<'PY'
import sys, json
data = json.load(open(sys.argv[1]))["data"]
kind = lambda e: e["attributes"].get("pl::class")
fittings = [e for e in data if kind(e) == "Fitting"]
for f in fittings:
    what = f["attributes"]["pl::placed"]["what"]
    if what["status"] != "Assumed" or "entered on screen" not in what["source"] or "is bought is not specified" not in what["source"]:
        print("FAIL: a fitting put in the window is not flagged as put there:", what); sys.exit(1)
ahu = next(e for e in data if kind(e) == "Equipment")
c = ahu["attributes"]["pl::connectors"]
if len(c) != 1 or c[0]["at"]["value"] != [0.0, 0.0, 24.0] or c[0]["at"]["status"] != "Assumed":
    print("FAIL: the air handler's connector is not where the duct ends, flagged:", c); sys.exit(1)
print("    2 fittings, each Assumed and saying which runs it joins; the air handler's connector at (0, 0, 24) in, Assumed")
PY

echo
echo "== A clash is seen where it is (call 490; demos/clashw.md): the made-up whole house, Clashes on =="
H="$T/house.json"
"$P" sixteen "$H" >/dev/null
"$P" clashes "$H" > "$T/house-clashes.txt"
says "the count stands" "In the same space: 11 (5 findings, 6 to verify in the field)" "$T/house-clashes.txt"
rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
OUT2="$OUT/house"; rm -rf "$OUT2"; mkdir -p "$OUT2"
cat > "$T/session-h.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT2" ICD="$ICD" LOG="$T/app-h.log"
. "$PWD/demos/window.sh"
keep() { view_rest; drawn_for 4 4; cp "\$BUILDOS_MAP" "\$T/h-\$1.txt"; }
clash_box() { awk -F'\t' '\$1=="model" && \$2 ~ /^Tag clashes [0-9]+/ {print \$2; exit}' "\$BUILDOS_MAP"; }
open_window "$H"
park; keep before
on "Show Clashes"; park; keep on
shot                                    # 01 the house seen through, each mark at its place
COUNT="\$(clash_box)"
[ -n "\$COUNT" ] || { echo "no mark with a count stands" >> "\$T/missing.txt"; close_window; exit 1; }
echo "\$COUNT" > "\$T/h-count.txt"
on "\$COUNT"; park; keep open
shot                                    # 02 the count opened to its rows
# Shut, then flown to: a press on the count itself shuts it, and a double-click goes to its clashes.
at="\$(awk -F'\t' '\$1=="rect" && \$2=="model" && \$3 ~ /^Tag clashes [0-9]+/ && \$7 > 40 {printf "%d %d", \$4 + 20, \$5 + 9; exit}' "\$BUILDOS_MAP")"
click \$at; park; keep shut
double_click \$(found model "\$COUNT"); park; keep flown
shot                                    # 03 flown to them
strike f 4; view_rest
on "Show Clashes"; park; keep off
shot                                    # 04 Clashes off: the house as it was
sheet "Clashes"; sleep 3; park; keep tab
shot                                    # 05 the sheet's tab: the house seen through again, and the rows
sheet "Estimate"; sleep 3; park; keep left
sheet "VIF list"; sleep 3; park; keep vif
shot                                    # 06 the VIF list: its marks seen through the house as well
sheet "Estimate"; sleep 3; park; keep vif-left
strike x 3; keep glass
on "Show Clashes"; park; keep glass-on
on "Show Clashes"; park; keep glass-off
cp "\$BUILDOS_MAP.said" "\$T/h-said.txt"
close_window
SESSION
chmod +x "$T/session-h.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session-h.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app-h.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app-h.log" | head; exit 1; fi
python3 - "$T" <<'PY'
import re, sys
from collections import Counter
T = sys.argv[1]
def rows(name): return [l.rstrip("\n").split("\t") for l in open(f"{T}/h-{name}.txt")]
def glass(name): return next(r[2] for r in rows(name) if r[0] == "state" and r[1] == "See through")
def texts(name, window): return [r[2] for r in rows(name) if r[0] == "text" and r[1] == window]
def marks(name):
    out = [re.sub(r" #\d+$", "", r[1]) for r in rows(name) if r[0] == "model" and r[1].startswith("Tag clash")]
    return out, sum(int(m.split()[2]) if m.startswith("Tag clashes ") else 1 for m in out)
red = []
def line(n, what, ok, got):
    print(f"    {'ok ' if ok else 'RED'} {n} {what}: {got}")
    if not ok: red.append(n)
line("h1", "See through is off as the job opens, on with Clashes, and off again after", (glass("before"), glass("on"), glass("off")) == ("off", "on", "off"), (glass("before"), glass("on"), glass("off")))
line("h2", "the sheet's Clashes tab is the same: on there, off when it is left", (glass("tab"), glass("left")) == ("on", "off"), (glass("tab"), glass("left")))
line("h3", "seen through before Clashes, the house stays so after", (glass("glass"), glass("glass-on"), glass("glass-off")) == ("on", "on", "on"), (glass("glass"), glass("glass-on"), glass("glass-off")))
vm, vn = marks("vif")
line("h13", "the VIF list marks them as well: seen through there, all eleven stood for, and off when it is left", (glass("vif"), vn, glass("vif-left")) == ("on", 11, "off"), (glass("vif"), vn, glass("vif-left")))
said = [l for l in open(f"{T}/h-said.txt").read().splitlines() if "See through is on until Clashes is off." in l]
line("h4", "said once each time it is switched, and not where the house was seen through already; and it is the line on the window", len(said) == 2 and any("See through is on until" in t for t in texts("on", "model")), (len(said), [t for t in texts("on", "model") if t.startswith("Clashes:")]))
m, n = marks("on")
line("h5", "the marks stand for all eleven, none twice and none hidden, and some are one mark with a count", n == 11 and any(x.startswith("Tag clashes") for x in m), f"{n}: {m}")
WHERE = ["First floor, in the wall of bath", "Second floor, above bath", "First floor, utility", "Second floor, in the wall of bath", "First floor, kitchen", "Second floor, under bath"]
low = [w.lower() for w in WHERE]
on = [t for t in texts("on", "model") if t.lower() in low]
line("h6", "each mark of one clash says its level and room", len(on) == sum(not x.startswith("Tag clashes") for x in m), on)
k = int(open(f"{T}/h-count.txt").read().split()[2])
opened = [r[1] for r in rows("open") if r[0] == "model" and r[1].startswith("Clash row ")]
line("h7", f"the count of {k} opens to its {k} rows, and shuts", len(opened) == k and not [r for r in rows("shut") if r[1].startswith("Clash row ")], opened)
here = texts("open", "model")
line("h8", "a row says both things with their size, and the dollars riding on it", any(re.search(r"\d in .* and |gal and ", t) for t in here) and any(re.fullmatch(r"\$[\d,]+\.\d\d", t) for t in here), [t for t in here if re.search(r" and .*(water|waste|vent)", t)][:3])
views = {}
v0, v1 = marks("on")[0], marks("flown")[0]
line("h9", "flown to, the count is fewer marks in one or comes apart", v1 != v0, v1)
sheet = texts("tab", "sheet")
place = re.compile(r"^\d+' \d+\" [EW], \d+' \d+\" [NS] of the (building's )?SW corner, \d+' \d+\" (up|down)$")
places = [t for t in sheet if place.match(t)]
rooms = Counter(t.lower() for t in sheet if t.lower() in low)
line("h10", "the list's rows say level and room, and under it the place off the room's corner", len(places) >= 11 and sum(rooms.values()) >= 11, f"{len(places)} places; {places[:1]}")
line("h11", "\"outside any room\" is on neither window", not [t for t in sheet + texts("on", "model") if "outside any room" in t], "none")
cut = [r[2] for r in rows("tab") if r[0] == "cut" and r[1] == "sheet"]
line("h12", "nothing on the list is cut at a side", not cut, cut[:3])
print(f"    red: {', '.join(red) or 'none'}")
sys.exit(1 if red else 0)
PY
echo "  PASS: fittings and a connection were made in the window with one click each, the sheet listed the clashes and the model marked them, the saved job says the same, and with Clashes on the house is seen through, its marks say where and what, and those that fall on one another are one"
