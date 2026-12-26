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
# One wall along the back of the row, so that what hangs on a wall hangs on one and a small thing is seen against its face.
WT="$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}" | grep -oE 'type-[0-9]+' | head -1)"
"$P" wall "$J" "$S" "$WT" --points "-1,9.25 39,9.25" --height "9 ft" "${K[@]}" >/dev/null
item() { "$P" items "$J" | sed -nE "s/^ *$1 \[(type-[0-9]+)\].*/\1/p" | head -1; }
set_item() { local id; id="$(item "$1")"; [ -n "$id" ] || { echo "FAIL: no item $1"; exit 1; }; "$P" place "$J" "$S" "$id" --at "$2" "${K[@]}" >/dev/null; }
set_item B36 "1.5,8"; set_item DB18 "3.75,8"; set_item SB36 "6,8"; set_item Dishwasher "8.5,8"
"$P" place "$J" "$S" furnishing "Countertop" --at "4.75,7.9375" --offset "34.5 in" --size "9.5,2.125,0.125" "${K[@]}" >/dev/null
set_item "Vanity, 36 in" "12,8"
"$P" place "$J" "$S" furnishing "Oven cabinet, 30 in" --at "15,8" --offset "0 ft" --size "2.5,2,7" "${K[@]}" >/dev/null
"$P" place "$J" "$S" equipment "Wall oven, 27 in" --at "15,8" --offset "30 in" --size "2.25,2,2.4167" "${K[@]}" >/dev/null
set_item "Water heater, 50 gal" "19,8"; set_item "Air handler" "22,8"; set_item "Panelboard, 200 A" "25,8.8333"
set_item "Kitchen sink, double bowl" "29,8"; set_item "Heat pump, outdoor unit" "33.5,7.45"
"$P" place "$J" "$S" fixture "receptacle" --at "27,8.95" --offset "1 ft" --size "0.25,0.1,0.4" "${K[@]}" >/dev/null
"$P" check "$J"
SAME="$("$P" clashes "$J" | grep -m1 "^In the same space")"; echo "    $SAME"
[[ "$SAME" == "In the same space: 0"* ]] || { echo "FAIL: the oven in its cabinet is listed as a clash"; exit 1; }
UPS="$("$P" show "$J" | grep -A12 "Panelboard, 200 A.*\[equipment\]" | grep -m1 "height above")"; echo "    the panel: $UPS"
[[ "$UPS" == *"3.5 ft"* ]] || { echo "FAIL: the panel does not hang 3 ft 6 in up"; exit 1; }
cp "$J" "$T/before.json"

cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
# The middle of the one wall on plan: from 1 ft west to 39 ft east, at north 9.25.
export MODEL_ORIGIN="19 9.25"
open_window "$J"
sleep 10; park
turn_to 0
on "Whole job"; sleep 10; park
shot                                     # 01 the whole row
# The wheel closes on what is under the pointer, so a close look is the pointer on the thing and the wheel turned.
closer() { model_to "\$1" "\$2" "\$3"; drawn_for 2 2; local i; for i in \$(seq "\$4"); do xdotool click 4; drawn_for 2 2; done; sleep 6; park; }
look() { on "Whole job"; sleep 8; park; closer "\$1" "\$2" "\$3" "\$4"; }
look 4.75 7.0 2.0 6
shot                                     # 02 the cabinet run
place_dot 1.0 7.6 3.0 > "$T/dot-top.txt" || true
place_dot 6.0 8.676 3.3333 > "$T/dot-faucet.txt" || true
place_dot 6.4167 8.676 3.3333 > "$T/dot-beside.txt" || true
look 13.5 7.0 1.6 9
shot                                     # 03 the vanity and the oven
place_dot 15 7.0 3.3 > "$T/dot-oven.txt" || true
place_dot 15.4 7.0 1.25 > "$T/dot-under.txt" || true
look 22.0 7.0 2.0 8
shot                                     # 04 the heater, the air handler, the panel
look 31.0 7.2 0.8 9
shot                                     # 05 the sink and the condenser
look 27.0 8.9 1.2 13
shot                                     # 06 the receptacle
# The names (contract 490D): none with the pointer away; the heater's with the pointer on it; none again; its name when picked.
names() { grep -P '^model\tTag ' "\$BUILDOS_MAP" | cut -f2 > "\$T/names-\$1.txt" || true; }
on "Whole job"; sleep 10; park; names away
model_to 19 7.1 2.5; drawn_for 4 4; names pointed
shot                                     # 07 the pointer on the water heater
park; names off
at_model 19 7.1 2.5; park; names picked
shot                                     # 08 the water heater picked
esc; park; on "Cabinets and items"; sleep 5
on_at "Change item Duplex receptacle"; sleep 5
on_right "Bench"; sleep 12; park
shot                                     # 09 a receptacle looked at alone, the wall's face behind it
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
for n in 01 02 03 04 05 06 07 08 09; do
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
python3 -I - "$OUT" "$T" <<'PY'
import sys
from PIL import Image
out, t = sys.argv[1:]
def at(picture, dot):
    im = Image.open(f"{out}/{picture}-model.png").convert("RGB")
    x, y = map(int, open(f"{t}/dot-{dot}.txt").read().split()[:2])
    return [sum(c) / 9 for c in zip(*[im.getpixel((x + i, y + j)) for i in range(-1, 2) for j in range(-1, 2)])]
light = lambda c: sum(c) / 3
ok = True
def check(what, got, good):
    global ok
    ok = ok and good
    print(f"    {what}: {got}: {'as wanted' if good else 'FAIL'}")
post, beside = at("02", "faucet"), at("02", "beside")
check("the faucet stands over the counter, dark on the wall beside it", f"{light(post):.0f} and {light(beside):.0f}", light(post) < light(beside) - 40)
oven, under = at("03", "oven"), at("03", "under")
check("the oven's window is seen, dark", f"{light(oven):.0f}", light(oven) < 80)
check("under it is the cabinet's wood", " ".join(f"{c:.0f}" for c in under), under[0] - under[2] > 40)
names = lambda n: [l.strip()[4:] for l in open(f"{t}/names-{n}.txt")]
heater = "Water heater, 50 gal"
check("the pointer away: no names", names("away"), names("away") == [])
check("the pointer on the water heater", names("pointed"), names("pointed") == [heater])
check("taken away again", names("off"), names("off") == [])
check("the water heater picked", names("picked"), names("picked") == [heater])
sys.exit(0 if ok else 1)
PY

echo
echo "== The roof: the sample house priced in all sixteen divisions, its vent and a 6 in exhaust duct through the north roof =="
R="$T/roof.json"
"$P" sixteen "$R" >/dev/null
UP="$("$P" show "$R" | sed -nE "s/^ *(level-[0-9]+)  second.*/\1/p" | head -1)"
EX="$("$P" system "$R" "Bath exhaust" "Exhaust Air" | grep -oE 'system-[0-9]+' | head -1)"
DT="$("$P" type "$R" duct "6 in round" --round "6 in" "${K[@]}" | grep -oE 'type-[0-9]+' | head -1)"
"$P" run "$R" "$UP" duct "$DT" --points "28,22" --height "8.5 ft" --rises-to "13.7 ft" --system "$EX" "${K[@]}"
cp "$R" "$T/roof-before.json"
cat > "$T/session2.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/roof" ICD="$ICD"
. "$PWD/demos/window.sh"
# The middle of the house on plan: 40 by 28 ft.
export MODEL_ORIGIN="20 14"
names() { grep -P '^model\tTag ' "\$BUILDOS_MAP" | cut -f2 > "\$T/names-\$1.txt" || true; }
open_window "$R"
sleep 10; park
on "Whole job"; sleep 10
turn_to 180; park; names roof-away       # from the north: the vent and the duct are on that slope
shot                                     # 01 the north roof, a vent and an exhaust duct through it
closer() { model_to "\$1" "\$2" "\$3"; drawn_for 2 2; local i; for i in \$(seq "\$4"); do xdotool click 4; drawn_for 2 2; done; sleep 6; park; }
closer 23 22 22.4 9
shot                                     # 02 close on the two
model_to 18.5 22 23.3; drawn_for 4 4; names vent
shot                                     # 03 the pointer on the vent
model_to 28 22 23.6; drawn_for 4 4; names duct
shot                                     # 04 the pointer on the duct's hood
close_window
SESSION
chmod +x "$T/session2.sh"; mkdir -p "$OUT/roof"; rm -f "$T/missing.txt"
timeout 1200 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session2.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
for n in 01 02 03 04; do
  [ "$OUT/roof/$n-model.png" -nt "$T/roof-before.json" ] || { echo "FAIL: no picture $n of the roof from this run"; exit 1; }
done
cmp "$R" "$T/roof-before.json" || { echo "FAIL: looking changed the saved job"; exit 1; }
said() { [ "$(cat "$T/names-$1.txt")" = "$2" ] || { echo "FAIL: $1: the model says \"$(cat "$T/names-$1.txt")\", not \"$2\""; exit 1; }; echo "    $1: \"$2\""; }
said roof-away ""
said vent "Tag 2 in vent through roof"
said duct "Tag 6 in exhaust through roof"
echo "  PASS: the things were set down and looked at, the countertop has its own colour, and looking changed nothing"
