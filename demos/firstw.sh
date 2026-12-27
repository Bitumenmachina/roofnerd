#!/usr/bin/env bash
# The first job, on a real plan: from a job whose file is not there yet, USDA Plan No.
# 7213 (Two-Bedroom Farmhouse, 1976; public domain; a scan) is added under a level, its
# scale is set from its 41'-3" overall dimension, and its outside walls, a door, two
# windows, the floor, a room and the roof are traced over it with the build bar's tools.
# The 3D house then stands on its sheet. Then the saved job is read back and set against
# figures worked by hand in STATUS.md ("The first job, on a real plan").
# Run from the repository root:  demos/firstw.sh [folder for the pictures]
# The sheet is fetched once by tools/fetch-plans.sh into plans/, which git ignores.
#
# It drives the real program with a real pointer and keyboard and has the program save a
# picture of both windows after each step. Here it runs on a virtual display, which needs
# Xvfb, xdotool and a Vulkan driver (Mesa's software one will do).
# Every step fails the script if the program does not do what it says.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/firstw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/firstw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
REAL="$PWD/plans/usda-7213-two-bedroom-farmhouse.pdf"
[ -f "$REAL" ] || { echo "demos/firstw.sh traces USDA Plan No. 7213, which is not here: run tools/fetch-plans.sh first"; exit 2; }
# BUILDOS_BIN names a folder holding a program already built: it is used as it is and
# nothing is built (so that a long run is not changed under it by work in the tree).
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/first}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/farmhouse.json"
cp "$REAL" "$T/usda-7213.pdf"
touch "$T/started"

echo "== The session: a new job; the plan, its scale; walls, a door, two windows, the floor, a room, the roof; 3D; save =="
# Where things are on the sheet, two steps of the wheel in: the ends of the 41'-3"
# dimension under the house, and the house's southwest outside corner, by eye (as
# demos/planw.sh has them). The wheel now closes in by 0.81 a step about the pointer, so
# the dimension is 547 dots long on screen, not the 619 it was before the window was
# rebuilt (2026-11-13): its ends are at (512, 664) and (1060, 667), where they were at
# (480, 696) and (1099, 699), and the corner at (511, 592), where it was at (478, 614).
# Clicked at the old places the sheet is scaled about 12 % too small ("1" = 7' 1"" where
# the sheet is drawn at 1/8" = 1'-0"), and the walls, typed in feet, do not lie on the
# drawing. The directions of the typed walls are given the way planw.sh gives them.
# Everything after the corner is placed in feet from it: the script asks the program
# where on screen that is.
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
open_window "$J"
# Two steps of the wheel over the floor plan: the wheel closes in on what the pointer is on.
closer() { xdotool mousemove \$(plan_px \$1 \$2); drawn_for 2 2; xdotool click 4; drawn_for 2 2; xdotool click 4; drawn_for 2 6; }
# A place so many feet east and north of the first corner.
from_corner() { at "\$(awk -v a="\$E0" -v d="\$1" 'BEGIN { print a + d }')" "\$(awk -v a="\$N0" -v d="\$2" 'BEGIN { print a + d }')"; }
shot                                    # 01 a new job: Next steps says where to start
on "Plan"; sleep 4
on "Add level"; sleep 2; typed "Ground, 0 ft, 8 ft"
on "Drawing"; sleep 2; typed "$T/usda-7213.pdf, 4"
sleep 30                                # a scanned sheet takes a while to read
closer 35.32 36.84                      # (call 250: a place on the sheet, in feet of the plan as shown)
on "Set scale"
at 18.52 20.32                          # the west end of the 41'-3" dimension
at 55.64 20.11                          # its east end
typed "41' 3\""
closer 39.2 40.89                       # the sheet is to scale now, and was framed again
park
shot                                    # 02 the sheet, to scale
tool "Wall" "6 in, 8 ft"
at 20.48 27.96                          # the southwest outside corner, by eye
read -r E0 N0 <<<"20.48 27.96"          # where that is on the plan, in feet
len \$(plan_px 55.14 27.96) "41' 3\""     # east, the overall dimension
len \$(plan_px 61.75 42.24) "23' 11\""   # north
len \$(plan_px 35.21 51.87) "41' 3\""   # west
from_corner 0 0                         # and closed on the first corner
esc; esc
park
cp "\$BUILDOS_MAP" "$T/f-03.txt"          # the walls' sizes, and where the house's outside corners are (contract 495L)
echo "\$(plan_px \$E0 \$N0) \$(plan_px \$(awk -v e="\$E0" -v n="\$N0" 'BEGIN { print e + 41.25, n + 23.9167 }'))" > "$T/house-box"
shot                                    # 03 the outside walls
tool "Door" "3 ft, 7 ft, 0 ft"
from_corner 10 0                        # 10 ft along the south wall
esc
tool "Window" "4 ft, 3 ft, 3 ft"
from_corner 30 0                        # 30 ft along the south wall
from_corner 20 23.9167                  # 20 ft along the north wall
esc
tool "Floor" "4 in"
from_corner 20 12                       # anywhere on the level
esc
on "Room"
from_corner 20 12; sleep 2; typed "House"
esc
park
shot                                    # 04 a door, two windows, the floor and the room
tool "Roof" "6:12, 8 ft"                # the overhang left as the tool offers it, 1 ft
from_corner 0 0                         # the walls' four corners in turn
from_corner 41.25 0
from_corner 41.25 23.9167
from_corner 0 23.9167
from_corner 0 0                         # and the first again
sleep 4
park
shot                                    # 05 the roof over the level, as a plan draws what is overhead
on "3D"; sleep 8
shot                                    # 06 the house in 3D, standing on its sheet
on "Save"; sleep 3
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1800 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
ls "$OUT" | tr '\n' ' '; echo
for n in 01 02 03 04 05 06; do
  [ "$OUT/$n-model.png" -nt "$T/started" ] && [ "$OUT/$n-sheet.png" -nt "$T/started" ] || { echo "FAIL: no picture $n of both windows from this run"; exit 1; }
done
echo "  12 pictures saved to $OUT (model and sheet, after each of 6 steps)"

echo
echo "== Each wall wears the length the plan gives it, outside the house (contract 495L) =="
python3 -I demos/picked.py "$T/f-03.txt" sizes "41' 3\"" "23' 11\"" || exit 1
python3 -I demos/picked.py "$T/f-03.txt" outside $(cat "$T/house-box") 41.25 "41' 3\"" "23' 11\"" || exit 1
for long in "41' 3\"" "23' 11\""; do
  grep -qF "$long on its outside face" "$T/map.txt.said" || { echo "FAIL: no message says a wall is $long on its outside face"; cat "$T/map.txt.said"; exit 1; }
  echo "    said: $long on its outside face"
done

echo
echo "== What the session left in the saved job =="
[ -s "$J" ] || { echo "FAIL: the new job was not written when it was saved"; exit 1; }
"$P" check "$J"
# The sheet is to scale as the sheet draws it: the program says the drawing's scale in
# a draftsman's words. The sheet is a 1/8" = 1'-0" plan; a scale set from ends picked
# in the wrong places said 1" = 7' 1" (12 % too small), which does not contain this.
SCALE="$("$P" drawings "$J")"
echo "$SCALE" | sed 's/^/    /' | head -3
case "$SCALE" in
  *'1/8" = 1'"'"'-0"'*) echo "    the sheet's scale, as the program says it, is 1/8\" = 1'-0\"" ;;
  *) echo "FAIL: the program does not say the sheet is at 1/8\" = 1'-0\": the ends of the dimension were not picked where it is"; exit 1 ;;
esac
python3 - "$J" <<'PY'
import sys, json
data = json.load(open(sys.argv[1]))["data"]
kind = lambda e: e["attributes"].get("pl::class")
m = lambda e, name: e["attributes"]["pl::measure"][name]
of = lambda k: [e for e in data if kind(e) == k]
total = lambda k, name, places=2: round(sum(m(e, name)["value"] for e in of(k)), places)
called = {path: name for e in data for name, path in e.get("children", {}).items()}
got = {
    "walls": (len(of("Wall")), total("Wall", "plan_length", 4)),
    "wall face, net": total("Wall", "net_area"),
    "doors, windows": (len(of("Door")), len(of("Window"))),
    "floor": (len(of("Floor")), total("Floor", "plan_area")),
    "rooms": {called[e["path"]]: round(m(e, "floor_area")["value"], 2) for e in of("Room")},
    "roof planes": (len(of("RoofPlane")), total("RoofPlane", "surface_area")),
    "ridge": total("Ridge", "true_length"),
    "hips": (len(of("Hip")), total("Hip", "true_length")),
    "eaves": total("Eave", "true_length"),
}
# The corners clicked and the lengths typed are the outside of the house (call 487; demos/firstw.md has each figure by hand). Center lines
# 2 x (40.75 + 23.4167); 8 x that less 21 + 12 + 12; 41.25 x 23.9167 (the slab, to the outside faces); 40.25 x 22.9167;
# The roof (call 487 point 2) goes 1 ft past the walls' outside faces on every side, 43.25 by 25.9167: 1,120.90 x the square root
# of 1.25; 43.25 - 25.9167; 4 x 12.9583 x 1.5; 2 x (43.25 + 25.9167).
want = {
    "walls": (4, 128.3334),
    "wall face, net": 981.67,
    "doors, windows": (1, 2),
    "floor": (1, 986.56),
    "rooms": {"House": 922.4},
    "roof planes": (4, 1253.2),
    "ridge": 17.33,
    "hips": (4, 77.75),
    "eaves": 138.33,
}
for k in want:
    print("    %-16s %s" % (k, got[k]))
if got != want:
    print("FAIL: wanted", want); sys.exit(1)
source = "traced from usda-7213, page 4 (usda-7213.pdf, page 4)"
for e in of("Wall"):
    line = e["attributes"]["pl::wall"]["line"]
    if line["status"] != "Assumed" or line["source"] != source:
        print("FAIL: a traced wall is not flagged as traced from the drawing:", e["path"], line); sys.exit(1)
# Each wall holds the face it was drawn by, and the four outside faces are the plan's 41' 3" by 23' 11".
faces = [(e["attributes"]["pl::wall"].get("face") or {}) for e in of("Wall")]
if any(f.get("face", {}).get("value") != "outside face" for f in faces):
    print("FAIL: a wall does not hold the outside face it was drawn by:", faces); sys.exit(1)
pts = [p for e in of("Wall") for p in e["attributes"]["pl::wall"]["line"]["value"]]
size = [round(max(p[i] for p in pts) - min(p[i] for p in pts) + 0.5, 3) for i in (0, 1)]
if abs(size[0] - 41.25) > 0.002 or abs(size[1] - 23.9167) > 0.002:
    print("FAIL: the house is not the plan's 41.25 by 23.9167 ft outside:", size); sys.exit(1)
print("    outside face to outside face, %s by %s ft: the plan's own" % tuple(size))
for e in of("Wall") + of("Floor") + of("Room") + of("RoofPlane"):
    for name, d in e["attributes"]["pl::measure"].items():
        if d["value"] is not None and d["status"] == "Known" and name in ("plan_length", "plan_area", "floor_area", "face_area", "net_area", "surface_area"):
            print("FAIL: traced, and Known:", e["path"], name); sys.exit(1)
print("    every wall is Assumed, traced from the drawing; no traced figure is Known")
PY
# The roof is in the 3D picture: a job with one level once showed none (its roof was
# drawn only with "All levels" showing). Nothing is priced, so it is the bare roof's
# blue-gray, a color nothing else in the picture has; counted over the model's part of it.
python3 - "$OUT/06-model.png" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("RGB").crop((252, 44, 1256, 830))
roof = sum(1 for r, g, b in im.getdata() if 115 <= r <= 190 and 14 <= b - r <= 40 and 4 <= g - r <= 22)
print("    picture 06: %d dots of bare roof" % roof)
if roof < 15000:
    print("FAIL: the roof is not in the 3D picture"); sys.exit(1)
PY
echo "  PASS: from a new job, a real plan was added, scaled and traced into walls, a door, windows, a floor, a room and a roof in the window, and the saved job gives the figures worked by hand"
