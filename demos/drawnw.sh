#!/usr/bin/env bash
# Drawn as it is priced (contract 496D): a roof priced in copper is copper, shingles lie in level courses at the line's
# exposure on every plane, and a window on plan is a window. The figures are worked by hand in demos/drawnw.md, and the
# rule for which of two finishes on a plane is drawn is written there.
# Run from the repository root:  demos/drawnw.sh [folder for the pictures]     (by tools/window-run.sh drawnw)
# The job is made up. It drives the real program on a virtual display: Xvfb, xdotool, and a Vulkan driver (Mesa's will do).
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/drawnw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/drawnw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/drawnw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "${T:?}"' EXIT
J="$T/job.json"
K=(--status Known --source "made-up plan")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }

echo "== Two jobs: a hip house in laminated shingles, its west plane in copper; a gable garage in three-tab =="
line() { "$P" line "$J" "$1" "$2" surface_area --cost-type material "${@:3}" >/dev/null; }
building() { # $1 the job, $2 its name, $3 its walls' lines, $4 its eave line: leaves S, SOUTH and ROOF
  J="$1"; "$P" new "$J" "$2 (not a real job)" >/dev/null
  S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
  WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
  SOUTH="$("$P" wall "$J" "$S" "$WT" --points "$3" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | sed -n 1p)"
  ROOF="$(made "$("$P" roof "$J" "Main roof" --points "$4" --pitch 6:12 --eave-height "9 ft" "${K[@]}")")"
}
planes() { "$P" show "$J" | grep -oE '\bplane-[0-9]+' | sort -u; }
G="$T/garage.json"; H="$T/house.json"
building "$G" "Garage" "0,0 16,0 16,14 0,14" "-1,-1 17,-1 17,15 -1,15"
for e in edge:2 edge:4; do "$P" set "$J" "$ROOF" "$e" gable "${K[@]}" >/dev/null; done
planes > "$T/garage.txt"
while read -r p; do line "$p" "Three-tab shingles, brown"; done < "$T/garage.txt"
"$P" check "$J"; "$P" finishes "$J" > "$T/finishes.txt"
building "$H" "House" "0,0 28,0 28,20 0,20" "-1,-1 29,-1 29,21 -1,21"
NT="$(made "$("$P" type "$J" window "window 3 by 5" --width "3 ft" --height "5 ft" "${K[@]}")")"
DT="$(made "$("$P" type "$J" door "door 3 by 7" --width "3 ft" --height "7 ft" "${K[@]}")")"
"$P" window "$J" "$SOUTH" "$NT" --offset "6 ft" --sill "2.5 ft" "${K[@]}" >/dev/null
"$P" door "$J" "$SOUTH" "$DT" --offset "14 ft" --sill "0 ft" "${K[@]}" >/dev/null
"$P" import items "$J" starter >/dev/null
"$P" place "$J" "$S" "Water closet" --at "22,17" --offset "0 ft" "${K[@]}" > "$T/wc.txt" || { cat "$T/wc.txt"; exit 1; }
"$P" material "$J" "Copper, 16 oz" lb >/dev/null
# The planes are in the order of the eave line's edges: south, east, north and west.
planes | sed -n 1,3p > "$T/house.txt"; planes | sed -n 4p > "$T/copper.txt"
while read -r p; do line "$p" "Self-adhered membrane"; line "$p" "Laminated shingles, charcoal"; done < "$T/house.txt"
while read -r p; do "$P" set "$J" "$p" material "Copper, 16 oz" "${K[@]}" >/dev/null; line "$p" "Standing seam panels" --of-material; done < "$T/copper.txt"
"$P" check "$J"; "$P" finishes "$J" > "$T/finishes-house.txt"
FAILS=0
says() { # $1 what, $2 the planes, $3 the words, $4 which report
  local p said
  [ -s "$2" ] || { echo "FAIL 1 $1: it has no planes"; FAILS=$((FAILS + 1)); }
  while read -r p; do
    said="$(grep -F "($p)" "$T/$4.txt" || true)"
    if grep -qF -- "$3" <<<"$said"; then echo "PASS 1 $1, $p: $3"
    else echo "FAIL 1 $1, $p: wanted: $3"; echo "       it says: $(cut -c1-330 <<<"$said")"; FAILS=$((FAILS + 1)); fi
  done < "$2"
}
says "the copper plane" "$T/copper.txt" 'standing seam, copper (the line "Standing seam panels", of Copper, 16 oz)' finishes-house
says "the house" "$T/house.txt" 'asphalt shingles, charcoal (the line "Laminated shingles, charcoal"); also priced on it and not drawn: membrane' finishes-house
says "the house's courses" "$T/house.txt" '5 5/8 in to the weather, Assumed' finishes-house
says "the garage's courses" "$T/garage.txt" '5 in to the weather, Assumed' finishes
cp "$H" "$T/before.json"; cp "$G" "$T/before-garage.json"

echo
echo "== The two sessions: the house whole and near, on plan and inside; the garage whole and near =="
session() { # $1 the job, $2 the middle of its roof on plan, $3 the steps; the pictures come out numbered on from those before
  cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$4" ICD="$ICD" JOB="$1"
. "$PWD/demos/window.sh"
export MODEL_ORIGIN="$2"
. "$T/kit.sh"
open_window "$1"
sleep 5
$3
close_window
SESSION
  chmod +x "$T/session.sh"; mkdir -p "$OUT/$4"
  timeout 1800 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
  if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; sed -n 1,4p "$T/missing.txt"; exit 1; fi
  if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | sed -n 1,8p; exit 1; fi
}
cat > "$T/kit.sh" <<'KIT'
kept() { view_rest; grep '^view' "$BUILDOS_MAP.view" | tail -1 > "$T/view-$1.txt"; }
whole() { on "Zoom to fit"; view_rest; turn_to "$2"; park; kept "$1"; shot; }   # $1 the picture, $2 the way the view is turned
near() { # $1 the picture, $2 the turn, $3 to $5 the place, $6 how many steps of the wheel
  on "Zoom to fit"; view_rest; turn_to "$2"; model_to "$3" "$4" "$5"; drawn_for 2 1
  for i in $(seq 1 "$6"); do xdotool click 4; drawn_for 2 0.6; done; sleep 3; park; kept "$1"; shot
}
KIT
session "$H" "14 10" '
whole h01 -30                                # house/01 the house from the southwest: shingles and copper
near h02 0 14 4 11.5 4                       # house/02 its south plane
near h03 90 25 10 11 4                      # house/03 its east hip plane
near h04 -90 3 10 11 4                        # house/04 its west plane, copper
on "Zoom to fit"; view_rest; on "Plan"; sleep 6; park; plan_line > "$T/plan-h05.txt"; shot      # house/05 the plan
xdotool mousemove $(plan_px 10 1); drawn_for 2 1
for i in 1 2 3 4 5; do xdotool click 4; drawn_for 2 0.6; done; sleep 4; park; sleep 3; plan_line > "$T/plan-h06.txt"; shot   # house/06 the window and the door near
on "3D"; sleep 5; on "Show Roof"; sleep 3
# house/07 the water closet over the south wall, the roof off: the view tilted to look down at 50 degrees or more, the Up arrow held a little at a time.
on "Zoom to fit"; view_rest; turn_to 0; focus
for i in $(seq 1 30); do
  view_rest; [ "$(tail -1 "$BUILDOS_MAP.view" | cut -f6 | cut -d. -f1)" -lt 50 ] || break
  xdotool keydown Up; sleep 0.4; xdotool keyup Up
done
model_to 22 17 1.5; drawn_for 2 1
for i in 1 2 3 4 5 6 7; do xdotool click 4; drawn_for 2 0.6; done; sleep 3; park; shot
' house
session "$G" "8 7" '
whole g01 0                                  # garage/01 the garage from the south
near g02 0 8 3 11 3                          # garage/02 its south plane
near g03 180 8 11 11 3                       # garage/03 its north plane
' garage
for n in house/01 house/02 house/03 house/04 house/05 house/06 house/07 garage/01 garage/02 garage/03; do [ "$OUT/$n-model.png" -nt "$T/before.json" ] || { echo "FAIL: no picture $n from this run"; exit 1; }; done
cmp -s "$H" "$T/before.json" && cmp -s "$G" "$T/before-garage.json" || { echo "FAIL: the job was changed by looking at it"; FAILS=$((FAILS + 1)); }
echo "  pictures in $OUT"

echo
echo "== The pictures, at places asked of the program =="
( export T OUT ICD MODEL_ORIGIN="14 10"; bash -c '. demos/window.sh; place_lib' > "$T/place_lib.py" )
cat > "$T/read.py" <<'PY'
import math, sys
import numpy as np
from PIL import Image
T, OUT = sys.argv[1], sys.argv[2]
sys.path.insert(0, T)
from place_lib import project, last
MIDDLE = {"h": (14, 10), "g": (8, 7)}   # the middle of each job on plan, which its view is about
def view_of(n, x, y, z): return (x - MIDDLE[n[0]][0], z, -(y - MIDDLE[n[0]][1]))
bad = 0
def check(n, ok, said):
    global bad; bad += not ok; print("PASS" if ok else "FAIL", f"{n}: {said}")
FOLDER = {"h": "house", "g": "garage"}
def picture(n): return np.asarray(Image.open(f"{OUT}/{FOLDER[n[0]]}/{n[1:]}-model.png").convert("RGB")).astype(float)
SLOPE = math.atan(6 / 12)
def patch(n, foot, along, uphill, wide, low, high, step=1 / 24):
    """The plane read at places `step` ft apart: a row for each place up the slope (feet of slope from the eave), a column along it."""
    im, v = picture(n), last(f"{T}/view-{n}.txt")
    rows, cols = np.arange(low, high, step), np.arange(-wide / 2, wide / 2, step)
    out = np.zeros((len(rows), len(cols), 3))
    for i, s in enumerate(rows):
        run, z = s * math.cos(SLOPE), 9 + s * math.sin(SLOPE)
        for j, a in enumerate(cols):
            p = project(v, view_of(n, foot[0] + along[0] * a + uphill[0] * run, foot[1] + along[1] * a + uphill[1] * run, z))
            if p is None or not (0 <= p[0] < im.shape[1] - 1 and 0 <= p[1] < im.shape[0] - 1): return None
            x, y = int(p[0]), int(p[1]); fx, fy = p[0] - x, p[1] - y
            out[i, j] = (im[y, x] * (1 - fx) + im[y, x + 1] * fx) * (1 - fy) + (im[y + 1, x] * (1 - fx) + im[y + 1, x + 1] * fx) * fy
    return out
def plain(line, step=1 / 24):
    """A line of means with its slow change (the light across the plane, over 2 ft) taken off."""
    n = int(2 / step) | 1
    return line - np.convolve(np.pad(line, n // 2, mode="reflect"), np.ones(n) / n, mode="valid")
def courses(name, n, foot, along, uphill, wide, low, high, exposure=None):
    g = patch(n, foot, along, uphill, wide, low, high)
    if g is None: check(f"3 {name} ({n})", False, "the patch is off the picture"); return
    g = g.mean(axis=2)
    rows, cols = plain(g.mean(axis=1)), plain(g.mean(axis=0))
    r, c = rows.std(), cols.std()
    check(f"3 {name} ({n})", r >= 1.5 * c and r >= 1.5, f"rows along the eave differ by {r:.2f}, columns up the slope by {c:.2f} (rows 1.5 times the columns wanted, and 1.5 of 255 or more)")
    if exposure:
        at = np.arange(len(rows)) / 24 * 12
        tries = np.arange(3.5, 9.0, 0.02)
        got = tries[int(np.argmax([abs(np.sum(rows * np.exp(-2j * np.pi * at / p))) for p in tries]))]
        check(f"3 {name} ({n}), the exposure", abs(got - exposure) <= 0.06 * exposure, f"a course every {got:.2f} in ({exposure} wanted)")
E, N, W, S = (1, 0), (0, 1), (-1, 0), (0, -1)
g = patch("h04", (-1, 10), S, E, 3, 1.5, 4)
copper = g.mean(axis=(0, 1)) if g is not None else [0, 0, 0]
check("2 the copper plane (h04)", copper[0] - copper[2] >= 40, f"red {copper[0]:.0f}, green {copper[1]:.0f}, blue {copper[2]:.0f} (red over blue by 40 or more)")
courses("the house's south plane, the whole house in view", "h01", (14, -1), E, N, 8, 2, 8)
courses("the garage's south plane, the whole garage in view", "g01", (8, -1), E, N, 8, 1.5, 7)
courses("the house's south plane", "h02", (14, -1), E, N, 6, 3, 8, 5.625)
courses("the house's east plane", "h03", (29, 10), N, W, 5, 1.5, 6, 5.625)
courses("the garage's south plane", "g02", (8, -1), E, N, 6, 2, 7, 5.0)
courses("the garage's north plane", "g03", (8, 15), W, S, 6, 2, 7, 5.0)
def lines(cut):
    """The lines met along a cut, two dark dots a dot apart being one line (a line is two of them near by): how much ink each has over the paper."""
    out, on, clear = [], 0.0, 9
    for v in np.clip(np.median(cut) - cut, 0, None):
        if v < 10: clear += 1; continue
        if clear > 1 and on: out.append(round(on)); on = 0.0
        on += v; clear = 0
    return out + ([round(on)] if on else [])
for n in ("h05", "h06"):
    x0, y0, k = map(float, open(f"{T}/plan-{n}.txt").read().split())
    im = picture(n).mean(axis=2)
    across = lambda east: lines(im[round(y0 - 0.45 * k) - 2:round(y0 + 0.45 * k) + 3, round(x0 + east * k) - 2:round(x0 + east * k) + 3].mean(axis=1))
    window, wall = across(6.7), across(9.5)   # clear of the middle, where a mark can stand
    check(f"4 the window on plan ({n}, {k:.1f} dots to the foot)", len(window) == 3 and len(wall) == 2 and max(window) <= 0.8 * min(wall),
          f"cut across the wall in the window, lines of {window} ink; in the wall beside it, {wall} (three wanted, each 0.8 or less of the wall's two)")
# Near, 1 1/4 in is 7 dots: a cut along the wall, 1 1/2 in off its middle, from 4 ft to 8 ft.
y = round(y0 - 0.125 * k)
jambs = lines(im[y - 1:y + 2, round(x0 + 4 * k):round(x0 + 8 * k)].mean(axis=0))
check("4 the window's frame on plan (h06)", len(jambs) == 4, f"cut along the wall, lines of {jambs} ink (four wanted: a jamb and its frame at each side)")
sys.exit(1 if bad else 0)
PY
MODEL_ORIGIN="14 10" python3 "$T/read.py" "$T" "$OUT" || FAILS=$((FAILS + 1))
[ "$FAILS" = 0 ] || { echo "drawnw: not all of it is so"; exit 1; }
echo "  PASS: the copper plane is copper, shingles lie in level courses at their exposure, and the window on plan is a window. Read the pictures."
