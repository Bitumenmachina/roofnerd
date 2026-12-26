#!/usr/bin/env bash
# Floors, rooms and a roof drawn in the application, on a house traced from a plan. From
# an empty job: the made-up vector plan (demos/plans/made-up-plan.pdf: 30 ft by 20 ft, a
# partition 12 ft from its west side) is laid under a level and given its scale from its
# 30 ft dimension; its outline and its partition are traced, the pointer snapping to the
# plan's own lines; then the Floor tool and one click (the floor is the outline the walls
# enclose); the Room tool, a click inside each room and its name typed; the Roof tool, the
# footprint's four corners, the first again to close it, with "6:12, 8 ft" said first.
# Then the saved job is read back and set against figures worked by hand.
# Run from the repository root:  demos/buildw.sh [folder for the pictures]
#
# It drives the real program with a real pointer and keyboard and has the program save a
# picture of both windows after each step. Here it runs on a virtual display, which needs
# Xvfb, xdotool and a Vulkan driver (Mesa's software one will do). The job is made up.
# Every step fails the script if the program does not do what it says. The figures are
# worked by hand in STATUS.md ("Floors, rooms and roofs") and in demos/build.sh.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/buildw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/buildw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/build}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/house.json"
cp demos/plans/made-up-plan.pdf "$T/"
"$P" new "$J" "Built from a plan in the window (not a real job)"
cp "$J" "$T/before.json"

echo "== The session: the plan, its scale, the walls, the floor, two rooms and the roof =="
# On the whole sheet as it is framed in the 1600 by 960 model window, the plan's outline
# has its corners at (539, 653), (1061, 653), (1061, 305) and (539, 305): 522 pixels for
# 30 ft, 17.4 to the foot. Its partition runs from (748, 653) to (748, 305), 12 ft east.
# Its dimension line runs from (539, 688) to (1061, 688). Every click below is a few
# pixels off the place it is for. The left panel's rows, with a drawing laid: the scale
# at 318; Wall 413, Floor 533, Room 573, Roof 613.
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
open_window "$J"
xdotool key t; drawn_for 3 4
on "Add level"; sleep 2; typed "Ground, 0 ft, 8 ft"    # Add level
on "Drawing"; sleep 2; typed "$T/made-up-plan.pdf" # Drawing
sleep 8
on "Set scale"                          # Set scale, from one dimension
at 13.02 8.78                           # the ends of the PDF's own dimension line
at 66.18 8.78
typed "30 ft"
tool "Wall" "6 in, 8 ft"                # Wall
at 7.18 7.23                           # near each corner of the outline, in turn
at 36.82 6.89
at 37.17 26.88
at 6.83 27.23
at 7.18 7.23                           # and the first again
esc; esc
tool "Wall"                              # Wall again: the partition, end to end
at 19.18 6.89
at 18.84 27.23
esc; esc
shot                                    # 01 the walls traced over the plan
tool "Floor" "4 in"                     # Floor
at 27.75 20.45                           # anywhere on the level
esc
shot                                    # 02 the floor: the outline the walls enclose
on "Room"                               # Room
at 12.98 17.06; sleep 2; typed "West room"
at 27.98 17.06; sleep 2; typed "East room"
esc
shot                                    # 03 two rooms, each with its floor inside the walls
tool "Roof" "6:12, 8 ft"                # Roof
at 7.18 7.23                           # the footprint's corners, in turn
at 36.82 6.89
at 37.17 26.88
at 6.83 27.23
xdotool mousemove \$(plan_px 7.18 7.23); drawn_for 2 3
shot                                    # 04 about to close the footprint on its first corner
hold_button 1; drawn_for 3 6
shot                                    # 05 the roof on the plan
xdotool key t; drawn_for 3 8
shot                                    # 06 the house in 3D with its roof on
xdotool key F2; drawn_for 3 3                 # save
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
ls "$OUT" | tr '\n' ' '; echo
for n in 01 02 03 04 05 06; do
  [ "$OUT/$n-model.png" -nt "$T/before.json" ] && [ "$OUT/$n-sheet.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n of both windows from this run"; exit 1; }
done
echo "  12 pictures saved to $OUT (model and sheet, after each of 6 steps)"

echo
echo "== What the session left in the saved job =="
"$P" check "$J"
# The outline traced is the outside of the house (call 487): center lines 29.5 + 19.5 + 29.5 + 19.5 = 98 LF, and the partition,
# by its center line 12 ft east, from the middle of one wall to the middle of the other, 19.5: 117.5 LF. The floor, a slab to the
# walls' outside faces (contract 452C), 30 by 20: 600 SF. The rooms inside the walls' faces: 0.5 to 11.75 by 0.5 to 19.5 is
# 11.25 x 19 = 213.75 SF and 12.25 to 29.5 is 17.25 x 19 = 327.75 SF. The roof, 6:12 on every side with its eaves 8 ft up and
# 1 ft out from the walls' outside faces (call 487 point 2), is 32 by 22 on plan: a 10 LF ridge, four hips of 11 x 1.5 = 16.5 LF,
# 108 LF of eaves, and 704 SF on plan times the square root of 1.25: 787.10 SF. All of it traced, so all of it Assumed.
python3 - "$J" <<'PY'
import sys, json
data = json.load(open(sys.argv[1]))["data"]
kind = lambda e: e["attributes"].get("pl::class")
m = lambda e, name: e["attributes"]["pl::measure"][name]
of = lambda k: [e for e in data if kind(e) == k]
total = lambda k, name: round(sum(m(e, name)["value"] for e in of(k)), 2)
# What a thing is called is held by what it is under: its name there, to its path.
called = {path: name for e in data for name, path in e.get("children", {}).items()}
rooms = {called[e["path"]]: round(m(e, "floor_area")["value"], 2) for e in of("Room")}
got = {
    "walls": (len(of("Wall")), total("Wall", "plan_length")),
    "floor": (len(of("Floor")), total("Floor", "plan_area")),
    "rooms": rooms,
    "roof planes": (len(of("RoofPlane")), total("RoofPlane", "surface_area")),
    "ridge": total("Ridge", "true_length"),
    "hips": (len(of("Hip")), total("Hip", "true_length")),
    "eaves": total("Eave", "true_length"),
}
want = {
    "walls": (5, 117.5),
    "floor": (1, 600.0),
    "rooms": {"West room": 213.75, "East room": 327.75},
    "roof planes": (4, 787.1),
    "ridge": 10.0,
    "hips": (4, 66.0),
    "eaves": 108.0,
}
for k in want:
    print("    %-12s %s" % (k, got[k]))
if got != want:
    print("FAIL: wanted", want); sys.exit(1)
for e in of("Wall") + of("Floor") + of("Room"):
    for name, d in e["attributes"]["pl::measure"].items():
        if d["value"] is not None and d["status"] == "Known" and name in ("plan_length", "plan_area", "floor_area", "face_area"):
            print("FAIL: traced, and Known:", e["path"], name); sys.exit(1)
floor = of("Floor")[0]["attributes"]["pl::floor"]["boundary"]
if "the outside face of the walls on Ground" not in floor["source"]:
    print("FAIL: the floor does not say it goes to the outside face of its walls:", floor["source"]); sys.exit(1)
print("    everything traced is Assumed; the floor says it goes to the outside face of the walls on Ground")
PY
echo "  PASS: a floor, two rooms and a roof were drawn in the window on walls traced from a plan, and the saved job gives the figures worked by hand"
