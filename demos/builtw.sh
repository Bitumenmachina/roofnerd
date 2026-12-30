#!/usr/bin/env bash
# The house drawn as it is built (call 472, point 1), in the window: a corner where brick
# meets stucco, a hip roof with its caps priced, its gutters, and the same walls on the plan.
# The page is demos/builtw.md, with the figures worked by hand.
# Run from the repository root:  demos/builtw.sh [folder for the pictures]
#
# It drives the real program with a real pointer on a virtual display (Xvfb, xdotool and a
# Vulkan driver; Mesa's software one will do). The job is made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/builtw.sh needs $tool, which is not installed"; exit 2; }
done
python3 -c "import PIL" 2>/dev/null || { echo "demos/builtw.sh needs python's PIL (the pictures are measured)"; exit 2; }
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/builtw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/builtw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
line() { local n=(); [[ "$3" =~ ^[0-9.]+$ ]] && n=(--status Known --source "made-up count"); "$P" line "$J" "$1" "$2" "$3" "${n[@]}" --cost-type material --division "$4" >/dev/null; }

echo "== The job: 24 by 16 ft, 6 in walls, brick south and east, stucco west and north; a hip roof, 6:12 =="
"$P" new "$J" "Drawn as built (not a real job)" >/dev/null
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
read -r SOUTH EAST NORTH WEST <<<"$("$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
"$P" roof "$J" "Main roof" --points "-1,-1 25,-1 25,17 -1,17" --pitch 6:12 --eave-height "9 ft" "${K[@]}" >/dev/null
line "$SOUTH" "Brick veneer, red" 1 4
line "$EAST" "Brick veneer, red" 1 4
line "$NORTH" "Stucco, three coat" 1 9
line "$WEST" "Stucco, three coat" 1 9
"$P" show "$J" > "$T/show.txt"
for p in $(grep -oE 'plane-[0-9]+' "$T/show.txt" | sort -u); do line "$p" "Standing seam roofing, charcoal" 1 7; done
for e in $(grep -oE 'eave-[0-9]+' "$T/show.txt" | sort -u); do line "$e" "Gutter, white" true_length 7; done
for h in $(grep -oE '\bhip-[0-9]+' "$T/show.txt" | sort -u); do line "$h" "Hip cap, metal" true_length 7; done
for r in $(grep -oE 'ridge-[0-9]+' "$T/show.txt" | sort -u); do line "$r" "Ridge cap and vent" true_length 7; done

# The four left (call 473, point 4). A gable house with a door and a double-hung window, and its fascia priced by
# the length; and the hip house again with fascia in place of gutters.
G="$T/gable.json"
"$P" new "$G" "Gable end (not a real job)" >/dev/null
GS="$(made "$("$P" level "$G" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
GW="$(made "$("$P" type "$G" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
NT="$(made "$("$P" type "$G" window "window 3 ft" --width "3 ft" --height "5 ft" "${K[@]}")")"
DT="$(made "$("$P" type "$G" door "door 3 ft" --width "3 ft" --height "6 ft 8 in" "${K[@]}")")"
read -r GSOUTH _ <<<"$("$P" wall "$G" "$GS" "$GW" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
WIN="$(made "$("$P" window "$G" "$GSOUTH" "$NT" --offset "18 ft" --sill "2.5 ft" "${K[@]}")")"
"$P" door "$G" "$GSOUTH" "$DT" --offset "6 ft" --sill "0 ft" "${K[@]}" >/dev/null
GR="$(made "$("$P" roof "$G" "Main roof" --points "-1,-1 25,-1 25,17 -1,17" --pitch 6:12 --eave-height "9 ft" "${K[@]}")")"
"$P" set "$G" "$GR" edge:2 gable "${K[@]}" >/dev/null
"$P" set "$G" "$GR" edge:4 gable "${K[@]}" >/dev/null
"$P" line "$G" "$WIN" "Double hung window" 1 --status Known --source "made-up count" --cost-type material --division 8 >/dev/null
"$P" show "$G" > "$T/gshow.txt"
for e in $(grep -oE '\b(eave|rake)-[0-9]+' "$T/gshow.txt" | sort -u); do "$P" line "$G" "$e" "Fascia, 1x8" true_length --cost-type material --division 6 >/dev/null; done
H="$T/hip.json"; cp "$J" "$H"
for e in $(grep -oE 'eave-[0-9]+' "$T/show.txt" | sort -u); do
  "$P" remove-line "$H" "$e" "Gutter, white" >/dev/null
  "$P" line "$H" "$e" "Fascia, 1x8" true_length --cost-type material --division 6 >/dev/null
done

cat > "$T/four.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
export MODEL_ORIGIN="12 8"
wheel_at() { model_to \$1 \$2 \$3; drawn_for 2 1; for i in \$(seq 1 \$4); do xdotool click 4; drawn_for 2 0.6; done; sleep 6; }
aside() { xdotool mousemove 1000 60; drawn_for 2 1; }
# Each program counts its pictures from 01: each writes to its own folder, and they are named as the page has them.
mkdir -p "\$T/h" "\$T/g"
export BUILDOS_SHOTS="\$T/h"
open_window "$H"
sleep 5; wheel_at -1 -1 8.5 8; park
shot                                     # 04 the hip corner of the fascia
close_window
for w in model sheet; do cp "\$T/h/01-\$w.png" "\$OUT/04-\$w.png"; done
export BUILDOS_SHOTS="\$T/g"
open_window "$G"
sleep 5; park
shot                                     # 05 the gable house as it opens
wheel_at -1 -1 8.5 8; park
shot                                     # 06 the gable corner: the rake over the fascia's end
on "Zoom to fit"; sleep 10
wheel_at 18 -0.25 5 7; aside
shot                                     # 07 the double-hung window
# The door has no hand yet (call 485): what the plan and its panel say of it, and then its hand given on its panel.
on "Zoom to fit"; sleep 10; aside
on "Plan"; sleep 10; aside
shot                                     # 12 the plan before the hand: the door's "?"
for q in "6.8 0" "4.5 1.75" "12 3"; do plan_px \$q >> "\$T/bare-dots"; done
at 5.4 0; sleep 6; aside
shot                                     # 13 the door's panel before the hand
cp "\$T/map.txt" "\$T/map-nohand.txt"
on_right "Flip its hinge"; on_right "Flip its swing"   # the controls' names; they read Set hinge and Set swing here
sleep 3; cp "\$T/map.txt" "\$T/map-hand.txt"
esc; esc; strike t 8                     # and back to the house
on "Zoom to fit"; sleep 10
wheel_at 6 -0.25 3.5 6; aside
shot                                     # 08 the door, not picked
place_xy 5.6 -0.115 2; echo "\$PX \$PY" > "\$T/door-before"
at_model 5.6 -0.115 2; sleep 8; aside; view_rest; sleep 4
shot                                     # 09 the door picked
place_xy 5.6 -0.115 2; echo "\$PX \$PY" > "\$T/door-after"
strike Escape
on "Zoom to fit"; sleep 10; aside
on "Plan"; sleep 10; aside
shot                                     # 10 the door and the window on the plan
# The inside face across the door's opening, the leaf standing open at its hinge jamb, the inside face of the wall beside it, the
# floor, and where the "?" was.
for q in "6.8 0.25" "4.5 1.75" "12 0.25" "12 3" "6.8 0"; do plan_px \$q >> "\$T/plan-dots"; done
at 5.4 0; sleep 6; aside
shot                                     # 11 the door picked on the plan
close_window
# In the order taken: 05 to 07, the two before the hand (12, 13), then 08 to 11.
k=0; for n in 05 06 07 12 13 08 09 10 11; do k=\$((k + 1)); for w in model sheet; do cp "\$T/g/\$(printf %02d \$k)-\$w.png" "\$OUT/\$n-\$w.png"; done; done
SESSION
chmod +x "$T/four.sh"

cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
export MODEL_ORIGIN="12 8"
open_window "$J"
sleep 5; park
shot                                     # 01 as it opens: the roof's caps and gutters, the brick corner
model_to -0.25 -0.25 5; drawn_for 2 1; for i in 1 2 3 4 5 6 7 8; do xdotool click 4; drawn_for 2 0.6; done; sleep 6
# Two dots on the brick face, 1.2 and 4.8 in from the corner of the outside faces.
for x in -0.15 0.15; do place_xy \$x -0.25 5; echo "\$PX \$PY" >> "\$T/dots"; done
park
shot                                     # 02 the corner close
on "Zoom to fit"; sleep 10; park
on "Plan"; sleep 10; park
shot                                     # 03 the walls on the plan
close_window
SESSION
chmod +x "$T/session.sh"
touch "$T/before"
timeout 1200 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
timeout 2400 xvfb-run -a -s "-screen 0 2500x980x24" "$T/four.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
for n in 01 02 03 04 05 06 07 08 09 10 11 12 13; do [ "$OUT/$n-model.png" -nt "$T/before" ] || { echo "FAIL: no picture $n from this run"; exit 1; }; done
python3 -I - "$OUT" "$T/dots" "$T" <<'PY'
import sys
from PIL import Image
im = Image.open(f"{sys.argv[1]}/02-model.png").convert("RGB")
ok = True
for n, at in enumerate(open(sys.argv[2])):
    x, y = map(int, at.split())
    r, g, b = [sum(c) / 25 for c in zip(*(im.getpixel((x + i, y + j)) for i in range(-2, 3) for j in range(-2, 3)))]
    good = r - g > 25
    ok = ok and good
    print("    brick face at dot %d: (%d, %d, %d) %s" % (n + 1, r, g, b, "as wanted (brick to the corner)" if good else "FAIL: not brick"))
def patch(n, at, pick):
    im = Image.open(f"{sys.argv[1]}/{n}-model.png").convert("RGB")
    x, y = map(int, at)
    dots = [im.getpixel((x + i, y + j)) for i in range(-2, 3) for j in range(-2, 3)]
    return pick(dots)
mean = lambda d: tuple(round(sum(c) / len(d)) for c in zip(*d))
darkest = lambda d: min(sum(c) / 3 for c in d)
def say(good, words):
    global ok
    ok = ok and good
    print("    " + words + (" as wanted" if good else " FAIL"))
before = patch("08", open(sys.argv[3] + "/door-before").read().split(), mean)
after = patch("09", open(sys.argv[3] + "/door-after").read().split(), mean)
say(max(abs(a - b) for a, b in zip(before, after)) <= 10, f"the door's leaf is {before} and, picked, {after}: its own colour")
face, leaf, wall, floor, mark = [patch("10", l.split(), darkest) for l in open(sys.argv[3] + "/plan-dots")]
say(wall < floor - 60, f"plan: the wall's inside face is inked ({wall:.0f} against {floor:.0f})")
say(face > floor - 40, f"plan: no face line across the door's opening ({face:.0f} against {floor:.0f})")
say(leaf < floor - 60, f"plan: the leaf is a line, open at its hinge jamb ({leaf:.0f} against {floor:.0f})")
say(mark > floor - 40, f"plan: with its hand given, no ? over the door ({mark:.0f} against {floor:.0f})")
# Before the hand was given: the door marked as having none, on the plan and in its panel's words, and no leaf where the leaf's
# check reads, so that check is shown to fail where no leaf is drawn.
dots = [l.split() for l in open(sys.argv[3] + "/bare-dots")]
r, g, b = patch("12", dots[0], lambda d: max(d, key=lambda c: c[0] - c[1]))
say(r - g > 60 and r - b > 60, f"before its hand: a red ? over the door ({r}, {g}, {b})")
bare, floor12 = [patch("12", d, darkest) for d in dots[1:]]
say(not bare < floor12 - 60, f"before its hand: the leaf's check finds no leaf ({bare:.0f} against {floor12:.0f})")
def reads(name, words):
    rows = [l.rstrip("\n").split("\t") for l in open(f"{sys.argv[3]}/{name}.txt")]
    return any(f[0] == "text" and f[1] == "model" and words in f[2] for f in rows if len(f) > 2)
say(reads("map-nohand", "hand not said"), "before its hand: the door's panel says hand not said")
say(reads("map-hand", "LH (hardware), left hand (yard)") and not reads("map-hand", "hand not said"), "its hand given on the panel: LH, left hand")
sys.exit(0 if ok else 1)
PY
echo "  PASS: pictures in $OUT"
