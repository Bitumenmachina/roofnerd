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
line() { "$P" line "$J" "$1" "$2" "$3" --cost-type material --division "$4" >/dev/null; }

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
on "Whole job"; sleep 10; park
on "Plan"; sleep 10; park
shot                                     # 03 the walls on the plan
close_window
SESSION
chmod +x "$T/session.sh"
touch "$T/before"
timeout 1200 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a button it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
for n in 01 02 03; do [ "$OUT/$n-model.png" -nt "$T/before" ] || { echo "FAIL: no picture $n from this run"; exit 1; }; done
python3 -I - "$OUT" "$T/dots" <<'PY'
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
sys.exit(0 if ok else 1)
PY
echo "  PASS: pictures in $OUT; the brick runs to the corner"
