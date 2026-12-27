#!/usr/bin/env bash
# Face over a drawn plan (contract 452C): walls traced by their faces along the plan's own lines come
# out the size the plan draws them, a partition closes two rooms, and where the plan has no wall Face goes
# off and says why. The steps and the figures worked by hand are in demos/facew.md.
#
# Run from the repository root:  [BUILDOS_BIN=<folder>] demos/facew.sh [folder for the pictures]
# The real program, a real pointer and keyboard, on a virtual display. The plan and the job are made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/facew.sh needs $tool, which is not installed"; exit 2; }
done
python3 -c "import PIL" 2>/dev/null || { echo "demos/facew.sh needs python's PIL (the pictures)"; exit 2; }
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/facew.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/facew}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap '[ -z "${FACEW_KEEP:-}" ] || cp -r "$T" "$FACEW_KEEP"; rm -rf "$T"' EXIT
J="$T/house.json"
K=(--status Known --source "made-up plan")

echo "== The made-up plan: 40 ft by 26 ft outside, 6 in walls, a partition =="
python3 -I - "$T/plan.pdf" <<'PY'
import sys
K, O = 18.0, 180.0   # points to the foot (1/4 in to the foot); the house's southwest corner on the page
L = [(0, 0, 40, 0), (40, 0, 40, 26), (40, 26, 0, 26), (0, 26, 0, 0),
     (.5, .5, 15.5, .5), (15.5, .5, 15.5, 25.5), (15.5, 25.5, .5, 25.5), (.5, 25.5, .5, .5),
     (16, .5, 39.5, .5), (39.5, .5, 39.5, 25.5), (39.5, 25.5, 16, 25.5), (16, 25.5, 16, .5)]
body = "1 w\n" + "".join("%g %g m %g %g l S\n" % tuple(O + K * v for v in l) for l in L)
objs = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 1224 792] /Contents 4 0 R /Resources << >> >>",
        "<< /Length %d >>\nstream\n%sendstream" % (len(body), body)]
out, at = "%PDF-1.4\n", []
for i, o in enumerate(objs, 1):
    at.append(len(out))
    out += "%d 0 obj\n%s\nendobj\n" % (i, o)
x = len(out)
out += "xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + "".join("%010d 00000 n \n" % a for a in at)
out += "trailer << /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, x)
open(sys.argv[1], "w").write(out)
PY
"$P" new "$J" "A traced house (not a real job)" >/dev/null
"$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}" >/dev/null
D="$("$P" drawing "$J" level-0002 plan --file "$T/plan.pdf" "${K[@]}" | grep -oE 'drawing-[0-9]+' | head -1)"
"$P" calibrate "$J" "$D" --from "180,180" --to "900,180" --distance "40 ft" "${K[@]}" >/dev/null
"$P" lineup "$J" "$D" --page-point "180,180" --plan-point "0,0" "${K[@]}" >/dev/null
"$P" find-walls "$J" "$D" | grep -m1 "walls found: 5" || { echo "FAIL: the plan's five walls are not found"; exit 1; }

cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" JOB="$J"
. "$PWD/demos/window.sh"
keep() { sleep 2; cp "\$T/map.txt" "\$T/map-\$1.txt"; cp "\$T/map.txt.said" "\$T/said-\$1.txt" 2>/dev/null || : > "\$T/said-\$1.txt"; }
save_as() { xdotool key F2; drawn_for 3 4; cp "\$JOB" "\$T/\$1.json"; }
bash -n "$T/steps.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps.sh"
WRAP
chmod +x "$T/session.sh"
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
sleep 10; park
on "Plan"; sleep 8; park
tool "Wall" "6 in, 9 ft"
park; keep centre; shot                    # 01 the Wall tool over the plan as it opens: Face lit
on "Face"; sleep 3; park
keep face; shot                            # 02 Face lit
at 0 0                                     # the four outside corners, and the first again
at 40 0
at 40 26
at 0 26
at 0 0
park; keep ring; shot                      # 03 the outside walls, each with its outside face on the plan's line
esc
save_as ring
tool "Wall"
at 15.5 0.5                                # the partition, up its west line
at 15.5 25.5
echo "$(plan_px 0 0) $(plan_px 40 26)" > "$T/house-box"
park; keep part; shot                      # 04 the partition, wall to wall
esc; esc
save_as part
tool "Floor" "4 in"
at 8 13
esc; park; keep slab
on "Room"; at 8 13; sleep 2; typed "West"; esc
on "Room"; at 28 13; sleep 2; typed "East"; esc
park; keep rooms; shot                     # 05 the slab and two rooms
save_as rooms
tool "Wall"
park; keep again
at 28 13                                   # no wall of the plan here
park; keep off; shot                       # 06 Face is off, and says why; no wall is laid
save_as off
close_window
STEPS
timeout 5400 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
echo "  pictures in $OUT"

echo "== Each outside wall wears its outside length, outside the house; the partition its own (contract 495L) =="
python3 -I demos/picked.py "$T/map-part.txt" sizes "40' 0\"" "26' 0\"" "25' 0\"" || exit 1
python3 -I demos/picked.py "$T/map-part.txt" outside $(cat "$T/house-box") 40 "40' 0\"" "26' 0\"" || exit 1

python3 -W ignore -I - "$T" "$OUT" <<'PY'
import json, os, sys
from PIL import Image
T, OUT = sys.argv[1:3]
bad = 0
def want(what, ok, got=""):
    global bad
    print("%s %s%s" % ("PASS" if ok else "FAIL", what, "" if got == "" else ": %s" % (got,)))
    bad += 0 if ok else 1
def job(name):
    f = "%s/%s.json" % (T, name)
    return json.load(open(f))["data"] if os.path.exists(f) else []
def of(name, kind):
    return [e for e in job(name) if e["attributes"].get("pl::class") == kind]
def m(e, name):
    d = e["attributes"].get("pl::measure", {}).get(name) or {}
    return d.get("value")
def line(e):
    return e["attributes"]["pl::wall"]["line"]["value"]
def said(name):
    f = "%s/said-%s.txt" % (T, name)
    return open(f).read() if os.path.exists(f) else ""
near = lambda a, b, by=0.01: a is not None and abs(a - b) <= by

ring = [line(w) for w in of("ring", "Wall")]
hand = [[[0.25, 0.25], [39.75, 0.25]], [[39.75, 0.25], [39.75, 25.75]], [[39.75, 25.75], [0.25, 25.75]], [[0.25, 25.75], [0.25, 0.25]]]
want("four outside walls, centers 3 in inside the corners clicked", len(ring) == 4 and all(near(x, y) for a, b in zip(ring, hand) for p, q in zip(a, b) for x, y in zip(p, q)), ring)
want("130 LF of outside wall", near(sum(m(w, "plan_length") or 0 for w in of("ring", "Wall")), 130.0, 0.05))
if ring:
    xs, ys = [p[0] for l in ring for p in l], [p[1] for l in ring for p in l]
    want("the house is 40 ft by 26 ft outside", near(max(xs) - min(xs) + 0.5, 40.0) and near(max(ys) - min(ys) + 0.5, 26.0), (max(xs) - min(xs) + 0.5, max(ys) - min(ys) + 0.5))
want("each says it was traced by its face", bool(ring) and all("by its face over the plan" in w["attributes"]["pl::wall"]["line"]["source"] for w in of("ring", "Wall")))
want("each holds the outside face it was drawn by", bool(ring) and all((w["attributes"]["pl::wall"].get("face") or {}).get("face", {}).get("value") == "outside face" for w in of("ring", "Wall")))
want("each is Assumed", bool(ring) and all(w["attributes"]["pl::wall"]["line"]["status"] == "Assumed" for w in of("ring", "Wall")))
part = [line(w) for w in of("part", "Wall")][4:]
want("the partition, 15.75 ft east, 0.5 to 25.5 ft north", len(part) == 1 and near(part[0][0][0], 15.75) and near(part[0][1][0], 15.75) and near(part[0][0][1], 0.5) and near(part[0][1][1], 25.5), part)
called = {path: name for e in job("rooms") for name, path in e.get("children", {}).items()}
rooms = {called.get(e["path"]): m(e, "floor_area") for e in of("rooms", "Room")}
want("the west room, 15 by 25, 375 SF", near(rooms.get("West"), 375.0, 0.5), rooms)
want("the east room, 23.5 by 25, 587.5 SF", near(rooms.get("East"), 587.5, 0.5), rooms)
slab = of("rooms", "Floor")
want("the slab, 40 by 26, 1,040 SF and 132 LF round", len(slab) == 1 and near(m(slab[0], "plan_area"), 1040.0, 0.7) and near(m(slab[0], "perimeter"), 132.0, 0.05), [(m(s, "plan_area"), m(s, "perimeter")) for s in slab])
want("the window says what the slab is to", "to the outside face of this level's walls" in said("slab"))
want("no message puts a wall on its center line under Face", "laid on its center line" not in said("part") and "laid on the line clicked" not in said("part"))
want("off a wall: Face is off, and why", "Face is off: no wall of the plan lies under this point." in said("off"))
want("off a wall: no wall laid", len(of("off", "Wall")) == 5, len(of("off", "Wall")))

# The one of the two choices that is chosen is lit in the window's blue (as demos/tracew.sh reads it).
def place(map_file, name):
    for l in open(map_file):
        f = l.rstrip("\n").split("\t")
        if f[0] == "model" and f[1] == name:
            return float(f[2]), float(f[3])
def blue(img, at):
    px = img.load()
    v = [px[int(at[0] + dx), int(at[1] - 9)] for dx in (-6, -3, 3, 6)]
    return sum(p[2] - p[0] for p in v) / len(v)
for pic, lit, unlit, name in (("01", "Face", "Centerline", "centre"), ("02", "Face", "Centerline", "face"), ("06", "Centerline", "Face", "off")):
    f, g = "%s/%s-model.png" % (OUT, pic), "%s/map-%s.txt" % (T, name)
    a, b = (place(g, lit), place(g, unlit)) if os.path.exists(g) and os.path.exists(f) else (None, None)
    if not a or not b:
        want("picture %s: %s is lit" % (pic, lit), False, "no picture, or the choice is not on it")
        continue
    img = Image.open(f).convert("RGB")
    want("picture %s: %s is lit, %s is not" % (pic, lit, unlit), blue(img, a) > blue(img, b) + 8, "%.0f and %.0f" % (blue(img, a), blue(img, b)))
print()
if bad:
    sys.exit("FAIL: %d of the points above" % bad)
print("PASS: a plan's walls traced by their faces are the size the plan draws them, its rooms close, and Face is off where the plan has no wall")
PY
