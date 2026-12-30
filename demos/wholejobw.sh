#!/usr/bin/env bash
# "Zoom to fit" frames what is built (call 349; demos/wholejobw.md has the lines j1 to j7 with the figures worked by hand).
#
# Two sessions. The first is from an empty job: the made-up vector sheet is brought in and its scale set from its 30 ft dimension line
# (the page is then 44 ft by 34 ft), "Zoom to fit" is pressed with nothing built (j1), a room of 10 ft by 8 ft is traced from the outline's
# south-west corner and the view is dived (j2), "Zoom to fit" is pressed again (j3), the room's corners are looked for in the window (j4),
# the wheel is turned back out (j5), and one picture is taken after j3 for a person to read (j7). The second opens the made-up whole house
# from its file, moves the view and presses "Zoom to fit" (j6).
# Run from the repository root:  demos/wholejobw.sh [folder for the pictures]
# It drives the real program with a real pointer and keyboard, on a virtual display (Xvfb, xdotool, a Vulkan driver).
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/wholejobw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/wholejobw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/wholejobw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
cp demos/plans/made-up-plan.pdf "$T/"
J="$T/room.json"; H="$T/house.json"
"$P" new "$J" "A room traced on a made-up plan (not a real job)"
"$P" house "$H" >/dev/null
cp "$J" "$T/before.json"

preamble() { cat <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" LOG="$T/app.log" MODEL_ORIGIN="$3"
. "$PWD/demos/window.sh"
rm -f "\$BUILDOS_MAP.view" "\$BUILDOS_MAP.said"
open_window "$1"
# How far back the view stands, from the last line of the view file (column 5), once it is at rest.
back() { view_rest; awk -F'\t' '\$1=="view" {d=\$5} END {print d}' "\$BUILDOS_MAP.view"; }
said_times() { local n; n="\$(grep -cF "Zoomed to fit." "\$BUILDOS_MAP.said" 2>/dev/null || true)"; echo "\${n:-0}"; }
# "Zoom to fit": the button when the window shows one (it comes with the first wall, or sits in the View list), else the key F it is labelled with.
whole() { if [ -n "\$(where model "Zoom to fit")\$(way_of "Zoom to fit")" ]; then on "Zoom to fit"; else xdotool key f; drawn_for 3 2; fi; }
fact() { echo "\$1 \$2" >> "\$T/facts.txt"; }
SESSION
}

# ---- Session 1: from an empty job. The sheet, after its scale is set, is 44 by 34 ft: its middle is (22, 17).
{ preamble "$J" x "22 17"; cat <<'SESSION'
xdotool key t; drawn_for 3 4
on "Add level"; sleep 2; typed "Ground, 0 ft, 8 ft"
on "Drawing"; sleep 2; typed "$T/made-up-plan.pdf"
sleep 8
on "Set scale"
view_rest
xdotool mousemove $(plan_px 13.02 8.78); drawn_for 2 3
at 13.02 8.78
at 66.18 8.78
typed "30 ft"
park
on "3D"; sleep 4
fact j1_before "$(back)"
s0="$(said_times)"
whole; sleep 4
fact j1_back "$(back)"
fact j1_said "$(( $(said_times) - s0 ))"
shot                                    # 01 j1: the sheet alone, nothing built
xdotool key t; drawn_for 3 4
view_rest
tool "Wall" "6 in, 8 ft"
on "Centerline"; sleep 3                 # the figures here are on the walls' center lines (call 487)
at 7.18 7.23                            # the outline's south-west corner, snapped to
len $(plan_px 17.18 7.23) "10 ft"       # east
len $(plan_px 17.18 15.23) "8 ft"       # north
len $(plan_px 7.18 15.23) "10 ft"       # west
xdotool mousemove $(plan_px 7.18 7.23); drawn_for 2 3
hold_button 1; drawn_for 3 4            # shut on the first corner
esc; esc
park
xdotool key F2; drawn_for 3 4           # save
cp "$T/room.json" "$T/room-saved.json"
on "3D"; sleep 4
fact j2_before "$(back)"
xdotool mousemove 1000 800; drawn_for 2 1
xdotool click 4; drawn_for 2 3; xdotool click 4; drawn_for 2 3
fact j2_after "$(back)"
s0="$(said_times)"
whole; sleep 4
fact j3_back "$(back)"
fact j3_said "$(( $(said_times) - s0 ))"
park
shot                                    # 02 j3 and j7: the room, after "Zoom to fit"
view_rest
cp "$BUILDOS_MAP" "$T/map-j3.txt"
k=0
for e_n in "7 7" "17 7" "17 15" "7 15" "12 11"; do
  k=$((k + 1)); set -- $e_n
  if d="$(place_dot "$1" "$2" 0)"; then fact "j4_dot$k" "$1 $2 $d"; else fact "j4_dot$k" "$1 $2 none"; fi
done
# j5: the wheel back out until the view stops going.
prev=0; now="$(back)"; n=0
while [ $n -lt 12 ]; do
  xdotool mousemove 1000 800; drawn_for 2 1
  xdotool click 5; drawn_for 2 2; xdotool click 5; drawn_for 2 2; xdotool click 5; drawn_for 2 2
  prev="$now"; now="$(back)"; n=$((n + 1))
  python3 -I -c 'import sys; sys.exit(0 if abs(float(sys.argv[1]) - float(sys.argv[2])) < 0.05 else 1)' "$prev" "$now" && break
done
fact j5_out "$now"
close_window
SESSION
} > "$T/session1.sh"
chmod +x "$T/session1.sh"
echo "== j1 to j5, j7: a room traced on the made-up sheet, from an empty job =="
timeout 3600 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session1.sh" || true
if [ -s "$T/missing.txt" ] && ! grep -q '^j4_dot' "$T/facts.txt" 2>/dev/null; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi

# ---- Session 2: the sample house, opened from its file. Its middle on plan is read from the job's own model.
echo "== j6: the sample house, no sheet =="
read -r HX HY <<<"$(python3 -I - "$H" <<'PY'
import sys, json
data = json.load(open(sys.argv[1]))["data"]
xs, ys = [], []
for e in data:
    w = e["attributes"].get("pl::wall")
    if w:
        for p in w["line"]["value"]: xs.append(p[0]); ys.append(p[1])
print((min(xs) + max(xs)) / 2, (min(ys) + max(ys)) / 2)
PY
)"
{ preamble "$H" x "$HX $HY"; cat <<'SESSION'
fact j6_open "$(back)"
xdotool mousemove 1000 800; drawn_for 2 1
xdotool click 4; drawn_for 2 3; xdotool click 4; drawn_for 2 3; xdotool click 4; drawn_for 2 3
fact j6_moved "$(back)"
whole; sleep 4
fact j6_back "$(back)"
close_window
SESSION
} > "$T/session2.sh"
chmod +x "$T/session2.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session2.sh" || true
if [ -s "$T/missing.txt" ] && ! grep -q '^j6_back' "$T/facts.txt" 2>/dev/null; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
cp "$T/facts.txt" "$OUT/facts.txt" 2>/dev/null || true

echo
echo "== The lines of demos/wholejobw.md =="
python3 -I - "$T" "$OUT" <<'PY'
import sys, json, os
T, OUT = sys.argv[1], sys.argv[2]
f = {}
for l in open(os.path.join(T, "facts.txt")):
    k, _, v = l.strip().partition(" ")
    f[k] = v
num = lambda k: float(f[k]) if k in f and f[k] not in ("", "none") else None
bad = 0
def line(name, ok, said):
    global bad
    print(("PASS: " if ok else "FAIL: ") + name + " -- " + said)
    if not ok: bad += 1
inr = lambda x, a, b: x is not None and a <= x <= b
j1 = num("j1_back")
line("j1 the sheet alone, nothing built: Zoom to fit stands back 87 to 91 and says so", inr(j1, 87, 91) and f.get("j1_said") == "1", f"stands back {j1} (before the press {f.get('j1_before')}); said {f.get('j1_said')} time(s)")
data = json.load(open(os.path.join(T, "room-saved.json")))["data"]
walls = [e for e in data if e["attributes"].get("pl::class") == "Wall"]
lens = sorted(round(e["attributes"]["pl::measure"]["plan_length"]["value"], 4) for e in walls)
assumed = all(e["attributes"]["pl::wall"]["line"]["status"] == "Assumed" for e in walls)
a, b = num("j2_before"), num("j2_after")
line("j2 the room traced (four walls, 10, 8, 10 and 8 ft, Assumed) and the view dived elsewhere", lens == [8.0, 8.0, 10.0, 10.0] and assumed and a is not None and b is not None and abs(a - b) > 3 and b > 30, f"walls {lens}, Assumed {assumed}; the view stood back {a}, then {b} after the dive")
j3 = num("j3_back")
line("j3 Zoom to fit after the room: stands back 23 to 27 (24.16 by the lines, 25.12 by the faces) and says so", inr(j3, 23, 27) and f.get("j3_said") == "1", f"stands back {j3}; said {f.get('j3_said')} time(s)")
floats = []
for l in open(os.path.join(T, "map-j3.txt")):
    c = l.rstrip("\n").split("\t")
    if c[0] == "float": floats.append(tuple(float(v) for v in c[2:6]))
ok4, said4 = True, []
for k in range(1, 6):
    c = f.get(f"j4_dot{k}", "none").split()
    if len(c) != 4:
        ok4 = False; said4.append(f"({c[0]}, {c[1]}) ft: no dot"); continue
    x, y = float(c[2]), float(c[3])
    under = [b for b in floats if b[0] <= x <= b[0] + b[2] and b[1] <= y <= b[1] + b[3]]
    if under: ok4 = False
    said4.append(f"({c[0]}, {c[1]}) ft at the dot {c[2]},{c[3]}{' under a panel' if under else ''}")
line("j4 the four corners and the middle are dots of the model window that no panel covers", ok4 and len(said4) == 5, "; ".join(said4))
j5 = num("j5_out")
line("j5 the wheel still backs out to the whole sheet (at least 87)", j5 is not None and j5 >= 87, f"backed out to {j5}")
o, m, r = num("j6_open"), num("j6_moved"), num("j6_back")
line("j6 a job with no sheet is as it was: Zoom to fit stands back where the job opened (within 0.5)", o is not None and r is not None and abs(o - r) < 0.5 and m is not None and abs(m - o) > 1, f"opened at {o}, moved to {m}, after Zoom to fit {r}")
pics = sorted(p for p in os.listdir(OUT) if p.endswith(".png"))
print("  j7 picture for a person to read: the room after Zoom to fit is the *-model.png after 'j3' in", OUT, "(", len(pics), "pictures )")
sys.exit(1 if bad else 0)
PY
