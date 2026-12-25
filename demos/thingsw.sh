#!/usr/bin/env bash
# A placed thing looks like the thing (contract 472T, calls 472 point 2 and 473 point 4): a cabinet run with its
# countertop, a vanity, a wall oven, a water heater, an air handler, a panel, a sink, a condenser and a receptacle, set down by the
# command line and looked at in the window. demos/thingsw.md has the sizes and what is checked.
# Run from the repository root:  demos/thingsw.sh [folder for the pictures]
# The job is made up (no real job data).
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/thingsw.sh needs $tool, which is not installed"; exit 2; }
done
python3 -c "import PIL" 2>/dev/null || { echo "demos/thingsw.sh needs python's PIL, to measure the pictures"; exit 2; }
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/thingsw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"; APP="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/thingsw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")

echo "== The job: a level, the starter items, and the things set down with their fronts to the south =="
"$P" new "$J" "Things looked at (not a real job)" >/dev/null
S="$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}" | grep -oE 'level-[0-9]+' | head -1)"
"$P" import items "$J" starter > "$T/items.txt"
item() { "$P" items "$J" | sed -nE "s/^ *$1 \[(type-[0-9]+)\].*/\1/p" | head -1; }
set_item() { local id; id="$(item "$1")"; [ -n "$id" ] || { echo "FAIL: no item $1"; exit 1; }; "$P" place "$J" "$S" "$id" --at "$2" "${K[@]}" >/dev/null; }
set_item B36 "1.5,8"; set_item DB18 "3.75,8"; set_item SB36 "6,8"; set_item Dishwasher "8.5,8"
"$P" place "$J" "$S" furnishing "Countertop" --at "4.75,7.9375" --offset "34.5 in" --size "9.5,2.125,0.125" "${K[@]}" >/dev/null
set_item "Vanity, 36 in" "12,8"
"$P" place "$J" "$S" equipment "Wall oven, 27 in" --at "15,8" --offset "0 ft" --size "2.25,2,2.4167" "${K[@]}" >/dev/null
set_item "Water heater, 50 gal" "19,8"; set_item "Air handler" "22,8"; set_item "Panelboard, 200 A" "25,8"
set_item "Kitchen sink, double bowl" "29,8"; set_item "Heat pump, outdoor unit" "33.5,8"
"$P" place "$J" "$S" fixture "receptacle" --at "37,8" --offset "1 ft" --size "0.25,0.1,0.4" "${K[@]}" >/dev/null
"$P" check "$J"
cp "$J" "$T/before.json"

cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
# Only walls and floors set where the view is drawn from; there are none, so it is the plan's own 0, 0.
export MODEL_ORIGIN="0 0"
open_window "$J"
sleep 10; park
turn_to 0
on "Whole job"; sleep 10; park
shot                                     # 01 the whole row
# The wheel closes on what is under the pointer, so a close look is the pointer on the thing and the wheel turned.
closer() { model_to "\$1" "\$2" "\$3"; drawn_for 2 2; local i; for i in \$(seq "\$4"); do xdotool click 4; drawn_for 2 2; done; sleep 6; park; }
look() { on "Whole job"; sleep 8; park; closer "\$1" "\$2" "\$3" "\$4"; }
look 4.75 7.0 2.0 8
shot                                     # 02 the cabinet run
place_dot 1.0 7.6 3.0 > "$T/dot-top.txt" || true
look 13.5 7.0 1.6 9
shot                                     # 03 the vanity and the oven
look 22.0 7.0 2.0 8
shot                                     # 04 the heater, the air handler, the panel
look 31.0 7.2 0.8 9
shot                                     # 05 the sink and the condenser
look 37.0 7.95 1.2 22
shot                                     # 06 the receptacle
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
for n in 01 02 03 04 05 06; do
  [ "$OUT/$n-model.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n from this run"; exit 1; }
done
cmp "$J" "$T/before.json" || { echo "FAIL: looking changed the saved job"; exit 1; }
python3 -I - "$OUT/02-model.png" "$T/dot-top.txt" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("RGB")
x, y = map(int, open(sys.argv[2]).read().split()[:2])
r, g, b = [sum(c) / 25 for c in zip(*[im.getpixel((x + i, y + j)) for i in range(-2, 3) for j in range(-2, 3)])]
print(f"    the countertop's top at {x} {y}: {r:.0f} {g:.0f} {b:.0f}")
if r - b > 40:
    print("FAIL: the countertop is the colour of the boxes"); sys.exit(1)
PY
echo "  PASS: the things were set down and looked at, the countertop has its own colour, and looking changed nothing"
