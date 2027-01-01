#!/usr/bin/env bash
# Quiet, with room (DECISIONS.md calls 239 and 240; VISUAL.md section G; demos/quietw.md, which is this
# demonstration written first). The window's own account of itself is measured, so that "busy" and "cramped" are figures:
# what floats over the model and how much of the window it covers, how many things can be pressed, every piece of lettering
# with its size and colour, each tool's box and word and the gaps between them, the keys, what lies over the selected wall,
# and whether anything runs past its card or the window, on four screens and at every step of lettering.
#
# The program writes that account to the map when BUILDOS_MAP is set (crates/app/src/map.rs): `float`, `type`, `tool`,
# `toolword`, `keyof`, `keylabel` lines beside the ones that were there.
# A line that does not reach its figure fails the script (G16, the estimate window's tabs, among them since contract 473L2). Lines 8 and 9 are not on the screen: they are the test in crates/app/src/theme.rs.
#
# Sessions (each on its own virtual display):
#   r  2560x1440: the model window is 1600 by 960; the job at rest; then a wall selected and the Wall tool in hand
#   w  1366x768: the same at work
#   a  2560x1440: the box house entered Assumed, its east wall selected on the plan (call 248, M1 to M3)
#   n  2560x1440: a job whose file is not there yet
#   s  1366x768: at rest, and at each step of lettering
#   l  2560x1440: 1600 by 960 at each step of lettering (and the estimate window's row of tabs at the largest)
#   m  1920x1080: at rest and at the largest lettering
#   x  2560x1440 with the model window drawn out to 2560 wide: at rest and at the largest lettering
#   e  1024x792 and f 720x792: the window at a small size, 1024 by 720 and 720 by 720 (contract 498S): as it opens, after F, on the plan, after F there
#   p  2560x1440 with the estimate window made 880 by 420, the least it is: at each step of lettering
# Run from the repository root:  [BUILDOS_BIN=<folder>] [ONLY="r n s l m x"] demos/quietw.sh [pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/quietw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/quietw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/quiet}"; mkdir -p "$OUT"
ONLY="${ONLY:-r a w n s l m x e f p}"
if [ -n "${STATE:-}" ]; then T="$STATE"; mkdir -p "$T"; else T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT; fi
wants() { case " $ONLY " in *" $1 "*) return 0;; *) return 1;; esac; }
J="$T/house.json"
[ -s "$J" ] || "$P" sixteen "$J" >/dev/null
NEW="$T/Elm Court house.json"; rm -f "$NEW"
# The box house of demos/movew.sh, entered Assumed (call 248, M1 to M3): the east wall is 16 ft long and 9 ft tall; its face is 144.00 SF, its
# length 16.00 LF, its cost on its outside face (call 511) 16.5 x 9 x $3 = $445.50, each Assumed; no overhead is set, so the price needs overhead and profit.
BOX="$T/box.json"
if [ ! -s "$BOX" ]; then
  K=(--status Assumed --source "made-up plan")
  made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
  "$P" new "$BOX" "Box house, made up" >/dev/null
  BS="$(made "$("$P" level "$BOX" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
  BWT="$(made "$("$P" type "$BOX" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
  read -r BSOUTH BEAST BNORTH BWEST <<<"$("$P" wall "$BOX" "$BS" "$BWT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | tr '\n' ' ')"
  for w in $BSOUTH $BEAST $BNORTH $BWEST; do
    "$P" line "$BOX" "$w" "Wall" face_area --cost-type subcontract >/dev/null
    "$P" set "$BOX" "$w" unit_cost '$3/SF' --line "Wall" "${K[@]}" >/dev/null
  done
  "$P" show "$BOX" "$BEAST" > "$T/box-east.txt" 2>&1 || true
  "$P" vif "$J" | head -3 > "$T/vif-sample.txt" 2>&1 || true
fi

cat > "$T/kit.sh" <<'KIT'
geom() {
  local id; id="$(xdotool search --name "BuildOS: ${1/sheet/estimate}" | head -1)"
  eval "$(xdotool getwindowgeometry --shell "$id")"; echo "$X $Y $WIDTH $HEIGHT"
}
# The pointer parked on the model, inside the window at every size (the kit's park is at 1000 800, outside a window 696 high).
park() { xdotool mousemove 900 330; drawn_for 2 1; }
settle() { sleep "${1:-8}"; }
keep_map() { cp "$BUILDOS_MAP" "$T/m-$NAME-$1.txt"; geom model > "$T/gm-$NAME-$1.txt"; geom sheet > "$T/gs-$NAME-$1.txt" 2>/dev/null || true; }
resize_model() { xdotool windowsize "$(xdotool search --name 'BuildOS: model' | head -1)" "$1" "$2"; settle 10; }
# The lettering a step larger, then the map and a picture of it.
# It waits until the program says the lettering is the step wanted (a step is a redraw of everything, and slow).
WANT=0
bigger() {
  xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1
  WANT=$((WANT + 1)); on "Larger text"
  local n=0
  while [ "$n" -lt 60 ] && ! awk -F'\t' -v w="$WANT" '$1=="lettering" && $2==w {f=1} END {exit !f}' "$BUILDOS_MAP"; do sleep 3; n=$((n + 1)); done
  drawn_for 4 6; park; keep_map "$1"; shot
}
KIT

session() {   # $1 name, $2 screen WxH; the steps are in $T/steps-$1.sh
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" NAME="$1" JOB="$J" NEWJOB="$NEW" BOX="$BOX" P="$P"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png
. "$PWD/demos/window.sh"
. "$T/kit.sh"
bash -n "$T/steps-$1.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps-$1.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 1500 xvfb-run -a -s "-screen 0 ${2}x24" "$T/session-$1.sh" || true
  if [ -s "$T/missing.txt" ]; then echo "FAIL: session $1 stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
  if grep -q "panicked" "$T/app.log" 2>/dev/null; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
  [ -e "$T/end-$1" ] || { echo "FAIL: session $1 did not reach its end"; exit 1; }
  echo "  session $1 done"
}

cat > "$T/steps-r.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-r.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park; keep_map rest; shot
# At work: a wall of the house selected (clicked on the face above the house's near corner, which the map gives), then the Wall tool in hand.
read -r HX HY < <(awk -F'\t' '$1=="house" {printf "%d %d\n", $2, $3; exit}' "$BUILDOS_MAP")
if [ -z "${HX:-}" ]; then echo "no house line in the map: no wall to select" >> "$T/missing.txt"; fi
xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1
for off in "130 -90" "-130 -90" "60 -60" "-60 -60" "200 -120"; do
  set -- $off
  click $((HX + $1)) $((HY + $2)); park
  awk -F'\t' '$1=="selected" {f=1} END {exit !f}' "$BUILDOS_MAP" && break
done
keep_map picked; shot
on "Wall"; park; keep_map work; shot
close_window
STEPS
cat > "$T/steps-w.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-w.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park; keep_map rest; shot
# At work: a wall of the house selected (clicked on the face above the house's near corner, which the map gives), then the Wall tool in hand.
read -r HX HY < <(awk -F'\t' '$1=="house" {printf "%d %d\n", $2, $3; exit}' "$BUILDOS_MAP")
if [ -z "${HX:-}" ]; then echo "no house line in the map: no wall to select" >> "$T/missing.txt"; fi
xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1
for off in "130 -90" "-130 -90" "60 -60" "-60 -60" "200 -120"; do
  set -- $off
  click $((HX + $1)) $((HY + $2)); park
  awk -F'\t' '$1=="selected" {f=1} END {exit !f}' "$BUILDOS_MAP" && break
done
keep_map picked; shot
on "Wall"; park; keep_map work; shot
close_window
STEPS
cat > "$T/steps-a.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-a.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$BOX"
xdotool key t; drawn_for 3 6
park
at 24 8                                 # the east wall, selected
park; keep_map work; shot
close_window
STEPS
cat > "$T/steps-n.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-n.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$NEWJOB"
park; keep_map rest; shot
close_window
STEPS
cat > "$T/steps-s.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-s.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park; keep_map rest; shot
bigger l1; bigger l2; bigger l3
close_window
STEPS
cat > "$T/steps-l.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-l.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park; keep_map rest; shot
bigger l1; bigger l2; bigger l3
close_window
STEPS
cat > "$T/steps-m.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-m.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park; keep_map rest; shot
bigger l1; bigger l2; bigger l3
close_window
STEPS
cat > "$T/steps-x.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-x.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
resize_model 2560 1380
park; keep_map rest; shot
bigger l1; bigger l2; bigger l3
close_window
STEPS
# Contract 498S: the window at a small size. The maps are kept as k-*, not m-*: the lines above are read from every m-*.
cat > "$T/steps-e.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-$NAME.txt" MODEL_ORIGIN="20 14"; rm -f "$BUILDOS_SETTINGS"
park() { xdotool mousemove 5 5; drawn_for 2 1; }
small() { view_rest; park; drawn_for 2 2; cp "$BUILDOS_MAP" "$T/k-$NAME-$1.txt"; tail -1 "$BUILDOS_MAP.view" > "$T/kv-$NAME-$1.txt"; shot; }
open_window "$JOB"
small open
focus; strike f 4; small fit
focus; strike t 4; small plan
focus; strike f 4; small planfit
close_window
STEPS
cp "$T/steps-e.sh" "$T/steps-f.sh"
cat > "$T/steps-p.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-p.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
xdotool windowsize "$(xdotool search --name 'BuildOS: estimate' | head -1)" 880 420; settle 10
for i in 0 1 2 3; do
  if [ "$i" -gt 0 ]; then
    xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1; on "Larger text"
    n=0; while [ "$n" -lt 60 ] && ! awk -F'\t' -v w="$i" '$1=="lettering" && $2==w {f=1} END {exit !f}' "$BUILDOS_MAP"; do sleep 3; n=$((n + 1)); done
    drawn_for 4 6
  fi
  xdotool windowraise "$(xdotool search --name 'BuildOS: estimate' | head -1)"; park; drawn_for 2 2
  cp "$BUILDOS_MAP" "$T/k-p-$i.txt"; shot
done
# The recap's own Price line brought into view with the wheel: the line at the foot has gone.
read -r SX SY SW SH < <(geom sheet)
xdotool mousemove $((SX + SW / 2)) $((SY + SH / 2)); drawn_for 2 1
# (A notch at a time, until Price stands above the place it had at the foot: twelve notches went past the whole recap, on the program before too.)
price_at() { awk -F'\t' '$1=="text" && $2=="sheet" && ($3=="Price" || $3=="Price so far") {print $5; exit}' "$BUILDOS_MAP"; }
P0="$(price_at)"
for i in $(seq 1 14); do
  at="$(price_at)"; [ -n "$at" ] && [ -n "$P0" ] && [ "$at" -lt $((P0 - 10)) ] && break
  xdotool click 5; drawn_for 3 2
done
drawn_for 3 3; cp "$BUILDOS_MAP" "$T/k-p-down.txt"; shot
close_window
STEPS

wants r && session r 2560x1440
wants a && session a 2560x1440
wants n && session n 2560x1440
wants w && session w 1366x768
wants s && session s 1366x768
wants l && session l 2560x1440
wants m && session m 1920x1080
wants x && session x 2560x1440
wants e && session e 1024x792
wants f && session f 720x792
wants p && session p 2560x1440

cat > "$T/measure.py" <<'PY'
import glob, os, re, sys

T = sys.argv[1]
OUT = sys.argv[2] if len(sys.argv) > 2 else None
EASTTXT = sys.argv[3] if len(sys.argv) > 3 else None
VIFTXT = sys.argv[4] if len(sys.argv) > 4 else None
FAILED = []
RED = {"A82B20"}

def load(path):
    m = {"win": None, "floats": [], "types": [], "ctl": {}, "size": {}, "rect": {}, "tools": {}, "toolwords": [], "keyof": [], "keylabels": [], "selected": None, "marks": [], "messages": [], "tabs": None, "lettering": None, "sheetwin": None}
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        k = f[0]
        try:
            if k == "window" and f[1] == "model": m["win"] = tuple(float(v) for v in f[2:6])
            elif k == "window" and f[1] == "sheet": m["sheetwin"] = tuple(float(v) for v in f[2:6])
            elif k == "float": m["floats"].append(tuple(float(v) for v in f[2:6]))
            elif k == "type": m["types"].append((float(f[2]), f[3], float(f[4]), float(f[5]), float(f[6]), float(f[7]), f[8]))
            elif k == "model": m["ctl"][f[1]] = (float(f[2]), float(f[3]))
            elif k == "size" and f[1] == "model": m["size"][f[2]] = (float(f[3]), float(f[4]))
            elif k == "rect" and f[1] == "model": m["rect"][f[2]] = tuple(float(v) for v in f[3:7])
            elif k == "tool": m["tools"][f[1]] = f[2]
            elif k == "toolword": m["toolwords"].append((f[1], float(f[2]), float(f[3]), float(f[4]), float(f[5])))
            elif k == "keyof": m["keyof"].append((f[1], f[2]))
            elif k == "keylabel": m["keylabels"].append((f[1], float(f[2]), float(f[3])))
            elif k == "selected": m["selected"] = (f[1],) + tuple(float(v) for v in f[2:6])
            elif k == "mark": m["marks"].append((f[2],) + tuple(float(v) for v in f[3:7]))
            elif k == "message": m["messages"].append(tuple(float(v) for v in f[2:6]))
            elif k == "tabs": m["tabs"] = (int(f[1]), int(f[2]))
            elif k == "lettering": m["lettering"] = (f[1], float(f[2]))
        except (ValueError, IndexError):
            pass
    return m

def rel(m, b):
    wx, wy = m["win"][0], m["win"][1]
    return (b[0] - wx, b[1] - wy, b[2], b[3])

def union_area(boxes, W, H):
    boxes = [(max(0, x), max(0, y), min(W, x + w), min(H, y + h)) for x, y, w, h in boxes]
    boxes = [b for b in boxes if b[2] > b[0] and b[3] > b[1]]
    xs = sorted({b[0] for b in boxes} | {b[2] for b in boxes})
    total = 0.0
    for a, b in zip(xs, xs[1:]):
        iv = sorted((y0, y1) for x0, y0, x1, y1 in boxes if x0 <= a and x1 >= b)
        cover, end = 0.0, -1e9
        for y0, y1 in iv:
            y0 = max(y0, end)
            if y1 > y0: cover += y1 - y0; end = y1
        total += cover * (b - a)
    return total

def controls(m):
    """Every pressable control as a box (left, top, w, h), in window dots. Cards and the panel switches' boxes included."""
    out = []
    wx, wy = m["win"][0], m["win"][1]
    for name in m["ctl"]:
        left, top, w, h = m["rect"][name]      # the box as the program laid it out, not a centre and a size each rounded to a dot (call 263)
        out.append((name, left - wx, top - wy, w, h))
    return out

def inside(b, f, slack=0, vertical=True):
    ok = b[0] >= f[0] - slack and b[0] + b[2] <= f[0] + f[2] + slack
    if vertical: ok = ok and b[1] >= f[1] - slack and b[1] + b[3] <= f[1] + f[3] + slack
    return ok

def report(n, what, figure, passed, note=""):
    if passed:
        state = "PASS"
    else:
        state = "FAIL"; FAILED.append(n)
    print(f"  G{n:<2} {state:<16} {what}: {figure}{(' ' + note) if note else ''}")

def view(name):
    p = os.path.join(T, name)
    return load(p) if os.path.exists(p) else None

def at_rest(label, m, narrow=False):   # narrow (contract 498S): the dock folded to its opener, which reads "Tools", with Move and Delete
    W, H = m["win"][2], m["win"][3]
    s = m["lettering"][1] if m["lettering"] else 1.0
    floats = [rel(m, f) for f in m["floats"]]
    print(f"{label}: window {W:.0f} by {H:.0f}, lettering x{s:.2f}")
    # G1
    covered = union_area(floats, W, H)
    free = 100.0 * (1 - covered / (W * H))
    need = 90.0 if W >= 1600 and W < 1700 else 85.0
    report(1, "the window not covered by what floats", f"{free:.1f} % free ({len(floats)} floating boxes)", free >= need, f"(at least {need:.0f} %: 90 at 1600 by 960, 85 at 1366 by 768)")
    # G2
    pressable = [c for c in controls(m) if not c[0].endswith(" card")]
    ntools = len(m["tools"])
    report(2, "things that can be pressed in view", f"{len(pressable)} ({ntools} of them tools)", len(pressable) <= 24, "(at most 24; 16 on a new job)")
    # G3 and G4
    tools_words = {w[0] for w in m["toolwords"]} | ({"Tools"} if narrow else set())
    sizes = sorted({t[0] for t in m["types"]})
    key_text = {k[0] for k in m["keylabels"]}
    smallest = min((t[0] for t in m["types"]), default=0)
    only = []
    small_only = []
    for name, x, y, w, h in pressable:
        wx0, wy0 = m["win"][0], m["win"][1]
        inner = [(t[0], t[6]) for t in m["types"] if x <= t[2] - wx0 + t[4] / 2 <= x + w and y <= t[3] - wy0 + t[5] / 2 <= y + h]
        if len(inner) == 1:
            only.append((inner[0][0], name, name.split(" #")[0] in m["tools"]))
            if inner[0][0] < (12 if name.split(" #")[0] in m["tools"] else 13): small_only.append(f"{name} {inner[0][0]:g}")
    min_only = min((o[0] for o in only if not o[2]), default=0)
    min_tool = min((o[0] for o in only if o[2]), default=0)
    ok3 = smallest >= 11 and min_only >= 13 and (min_tool >= 12 or not any(o[2] for o in only))
    report(3, "smallest lettering in view; smallest control's only word; a tool's", f"{smallest:g}; {min_only:g}; {min_tool:g}" + (" [" + "; ".join(small_only[:6]) + "]" if small_only else ""), ok3, "(at least 11; 13; 12)")
    plain = sorted({t[0] for t in m["types"] if t[6] not in tools_words and t[0] <= 30})
    allowed = {11.0, 13.0, 15.0, 20.0}
    odd = [x for x in plain if x not in allowed]
    report(4, "different sizes of lettering in view (not a tool's word)", f"{len(plain)}: {', '.join(f'{x:g}' for x in plain)}", len(plain) <= 4 and not odd, "(at most 4, of 11 13 15 20; a tool's word 12)")
    # G5 to G7 (the tools)
    boxes = {}
    for word, wx0, wy0, ww, wh in m["toolwords"]:
        best = None
        for name, x, y, w, h in controls(m):
            if name.split(" #")[0] != word or not w: continue
            d = abs(x + w / 2 - (wx0 - m["win"][0] + ww / 2)) + abs(y + h / 2 - (wy0 - m["win"][1] + wh / 2))
            if best is None or d < best[0]: best = (d, name, x, y, w, h)
        if best and best[0] < 60: boxes[word] = (best[2], best[3], best[4], best[5], ww)
    small = [(n, round(b[2]), round(b[3])) for n, b in boxes.items() if b[2] < 56 or b[3] < 52]
    tight = [(n, round(b[4]), round(b[2])) for n, b in boxes.items() if b[4] + 12 > b[2]]
    mn_w = min((b[2] for b in boxes.values()), default=0); mn_h = min((b[3] for b in boxes.values()), default=0)
    report(5, "smallest tool box; words wider than box less 12", f"{mn_w:.0f} by {mn_h:.0f}; {len(tight)} too wide" + (f" ({', '.join(f'{n} {w}>{b - 12}' for n, w, b in tight[:4])})" if tight else ""), not small and not tight and len(boxes) >= (2 if narrow else 5), f"({len(boxes)} tools found; at least 56 by 52, word inside by 6 each side)")
    rows = {}
    for n, b in boxes.items(): rows.setdefault(round(b[1] / 8), []).append((b[0], b[0] + b[2], n))
    within, between = [], []
    for row in rows.values():
        row.sort()
        for a, b in zip(row, row[1:]):
            gap = b[0] - a[1]
            (within if m["tools"].get(a[2]) == m["tools"].get(b[2]) else between).append(gap)
    wmin = min(within) if within else 0; bmin = min(between) if between else 99
    report(6, "gap between tools in a group; between groups", f"{wmin:.0f}; {bmin:.0f}", wmin >= 6 and bmin >= 16, "(at least 6; 16)")
    groups = sorted({g for g in m["tools"].values()})
    report(7, "groups of tools", f"{len(groups)} ({', '.join(groups)})", len(groups) <= 3, "(at most 3)")
    # G10
    tall = max((f[3] for f in floats), default=0)
    report(10, "tallest floating thing", f"{tall:.0f}", tall <= 64, "(at most 64)")
    # G13
    report(13, "key labels drawn at rest", f"{len(m['keylabels'])} (and {len(m['keyof'])} keys held on controls for the map)", len(m["keylabels"]) == 0, "(0)")
    # G15
    cut = []
    for name, x, y, w, h in controls(m):
        if name.endswith(" card"): continue
        if x < 0 or y < 0 or x + w > W + 0 or y + h > H + 0: cut.append(name + " (window)")
        else:
            home = [f for f in floats if f[0] - 1 <= x + w / 2 <= f[0] + f[2] + 1 and f[1] - 1 <= y + h / 2 <= f[1] + f[3] + 1]
            if home:
                f = min(home, key=lambda f: f[2] * f[3])
                if not inside((x, y, w, h), f, 0, f[3] <= 140): cut.append(f"{name} [{x:.0f},{y:.0f},{w:.0f}x{h:.0f} in {f[0]:.0f},{f[1]:.0f},{f[2]:.0f}x{f[3]:.0f}]")
    for t in m["types"]:
        x, y, w, h = t[2] - m["win"][0], t[3] - m["win"][1], t[4], t[5]
        # the text's own box: the map gives its top left
        if x < 0 or x + w > W + 0 or y + h > H + 0: cut.append("'" + t[6][:24] + "' (window)"); continue
        home = [f for f in floats if f[0] <= x + w / 2 <= f[0] + f[2] and f[1] <= y + h / 2 <= f[1] + f[3]]
        if home:
            f = min(home, key=lambda f: f[2] * f[3])
            if not inside((x, y, w, h), f, 0, f[3] <= 140): cut.append("'" + t[6][:24] + "'")
    report(15, "controls or figures running past their card or the window", f"{len(cut)}" + (": " + "; ".join(cut[:8]) if cut else ""), not cut, "(0)")
    # G11 the price
    price = None
    for t in sorted(m["types"], key=lambda t: t[3]):
        if re.fullmatch(r"\$[\d,]+(\.\d\d)?", t[6]) and t[3] - m["win"][1] < 80: price = t[6]; break
    if price:
        n = sum(1 for t in m["types"] if price in t[6])
        report(11, f"places the price {price} is written", f"{n}", n == 1, "(1)")
    else:
        report(11, "places the price is written", "no price figure found at the top", False)
    # G12 red words
    worst, where = 0, ""
    for f in floats:
        words = sum(len(t[6].split()) for t in m["types"] if t[1] in RED and f[0] <= t[2] - m["win"][0] + t[4] / 2 <= f[0] + f[2] and f[1] <= t[3] - m["win"][1] + t[5] / 2 <= f[1] + f[3])
        if words > worst: worst, where = words, f"at {f[0]:.0f},{f[1]:.0f} {f[2]:.0f}x{f[3]:.0f}"
    report(12, "most red words in one panel or card", f"{worst} {where}", worst <= 2, "(at most 2)")
    return m

def work(m, picked):
    W, H = m["win"][2], m["win"][3]
    floats = [rel(m, f) for f in m["floats"]]
    covered = union_area(floats, W, H)
    print(f"at work: window {W:.0f} by {H:.0f}")
    free = 100.0 * (1 - covered / (W * H))
    report(1, "at work, the window not covered by what floats", f"{free:.1f} % free", free >= 75.0, "(at least 75 %)")
    # Call 265: what floats is measured over the thing selected in a view where a thing is selected and drawn. That is the view taken when it
    # was picked, its panel standing; and the view with the tool in hand too, where the thing is still drawn there and so still selected. A
    # thing the tool's plan does not draw is let go (call 264, point 7), and that view has no thing to measure over.
    if not picked or not picked["selected"]:
        report(14, "area of any floating thing over the selected wall's box", "nothing is selected (the script could not select a wall)", False); return
    worst = 0.0; said = []
    for label, v in [("when picked", picked)] + ([("with the tool in hand", m)] if m["selected"] else []):
        sel = v["selected"]
        cx, cy, w, h = sel[1] - v["win"][0], sel[2] - v["win"][1], sel[3], sel[4]
        box = (cx - w / 2, cy - h / 2, w, h)
        over = 0.0; which = ""
        for f in [rel(v, f) for f in v["floats"]]:
            ix = min(box[0] + box[2], f[0] + f[2]) - max(box[0], f[0]); iy = min(box[1] + box[3], f[1] + f[3]) - max(box[1], f[1])
            if ix > 0 and iy > 0 and ix * iy > over: over = ix * iy; which = f"{f[2]:.0f}x{f[3]:.0f} at {f[0]:.0f},{f[1]:.0f}"
        worst = max(worst, over)
        said.append(f"{label}: {over:.0f} px2 ({which or 'none'}; the thing's box {box[2]:.0f}x{box[3]:.0f} at {box[0]:.0f},{box[1]:.0f})")
    report(14, "area of any floating thing over the selected wall's box", "; ".join(said), worst == 0, "(0)")

def steps(prefix, label):
    for tag in ("l1", "l2", "l3"):
        m = view(f"m-{prefix}-{tag}.txt")
        if not m: continue
        W, H = m["win"][2], m["win"][3]
        s = m["lettering"][1] if m["lettering"] else 1.0
        floats = [rel(m, f) for f in m["floats"]]
        cut = []
        for name, x, y, w, h in controls(m):
            if name.endswith(" card"): continue
            if x < 0 or y < 0 or x + w > W + 0 or y + h > H + 0: cut.append(name + " (window)")
            else:
                home = [f for f in floats if f[0] - 1 <= x + w / 2 <= f[0] + f[2] + 1 and f[1] - 1 <= y + h / 2 <= f[1] + f[3] + 1]
                if home:
                    f = min(home, key=lambda f: f[2] * f[3])
                    if not inside((x, y, w, h), f, 0, f[3] <= 140): cut.append(name)
        for t in m["types"]:
            x, y, w, h = t[2] - m["win"][0], t[3] - m["win"][1], t[4], t[5]
            if x < 0 or x + w > W + 0 or y + h > H + 0: cut.append("'" + t[6][:24] + "' (window)"); continue
            home = [f for f in floats if f[0] <= x + w / 2 <= f[0] + f[2] and f[1] <= y + h / 2 <= f[1] + f[3]]
            if home:
                f = min(home, key=lambda f: f[2] * f[3])
                if not inside((x, y, w, h), f, 0, f[3] <= 140): cut.append("'" + t[6][:24] + "'")
        report(15, f"{label}, lettering x{s:.2f}: controls or figures cut", f"{len(cut)}" + (": " + "; ".join(cut[:6]) if cut else ""), not cut, "(0)")
        if m["tabs"]:
            tabs, lines = m["tabs"]
            report(16, f"{label}, lettering x{s:.2f}: the estimate window's tabs and the lines they take", f"{tabs} tabs on {lines} lines (sheet {m['sheetwin'][2]:.0f} wide)" if m["sheetwin"] else f"{tabs} tabs on {lines} lines", tabs <= 5 and lines == 1, "(at most 5, on 1 line)")

print("== Quiet, with room: the window measured ==")
for name, label in (("r", "1600x960"), ("s", "1366x768"), ("m", "1920x1080"), ("x", "2560-wide")):
    m = view(f"m-{name}-rest.txt")
    if m:
        print()
        at_rest(f"At rest, {label} (session {name})", m)
# The same held at a small size (contract 498S).
for s, size in (("e", "1024x720"), ("f", "720x720")):
    if view(f"k-{s}-open.txt"):
        print(); at_rest(f"At rest, {size} (session {s})", view(f"k-{s}-open.txt"), s == "f")
for tag in ("r", "w"):
    m = view(f"m-{tag}-work.txt")
    if m:
        print(); print("(session " + tag + ")"); work(m, view(f"m-{tag}-picked.txt"))
m = view("m-n-rest.txt")
if m:
    print()
    print("A new job:")
    pressable = [c for c in controls(m) if not c[0].endswith(" card")]
    report(2, "things that can be pressed in view on the new job", f"{len(pressable)}", len(pressable) <= 16, "(at most 16)")
    W, H = m["win"][2], m["win"][3]
    floats = [rel(m, f) for f in m["floats"]]
    worst, where = 0, ""
    for f in floats:
        words = sum(len(t[6].split()) for t in m["types"] if t[1] in RED and f[0] <= t[2] - m["win"][0] + t[4] / 2 <= f[0] + f[2] and f[1] <= t[3] - m["win"][1] + t[5] / 2 <= f[1] + f[3])
        if words > worst: worst, where = words, f"at {f[0]:.0f},{f[1]:.0f} {f[2]:.0f}x{f[3]:.0f}"
    report(12, "most red words in one panel or card, on the new job", f"{worst} {where}", worst <= 2, "(at most 2)")
    sizes = sorted({t[0] for t in m["types"] if t[0] <= 30})
    report(4, "sizes of lettering on the new job", ", ".join(f"{x:g}" for x in sizes), True)
for prefix, label in (("s", "1366x768"), ("l", "1600x960"), ("m", "1920x1080"), ("x", "2560 wide")):
    steps(prefix, label)

# ---------------------------------------------------------------- call 248: M1 to M8 (part A owes every one)
def reportM(n, what, figure, passed, note=""):
    state = "PASS" if passed else "FAIL"
    if not passed: FAILED.append(n)
    print(f"  {n:<3} {state:<5} {what}: {figure}{(' ' + note) if note else ''}")

def pic(session, number):
    try:
        from PIL import Image
        return Image.open(os.path.join(OUT, session, f"{number:02d}-model.png")).convert("RGB")
    except Exception as e:
        return None

def rel_type(m, t):
    return (t[2] - m["win"][0], t[3] - m["win"][1], t[4], t[5])

def near(c, d, tol=60):
    return abs(c[0] - d[0]) + abs(c[1] - d[1]) + abs(c[2] - d[2]) <= tol

def lum(c):
    f = lambda v: (v / 12.92) if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    r, g, b = [f(v / 255.0) for v in c[:3]]
    return 0.2126 * r + 0.7152 * g + 0.0722 * b

def ratio(a, b):
    x, y = lum(a), lum(b)
    return (max(x, y) + 0.05) / (min(x, y) + 0.05)

print()
print("== Call 248: marks, the price, one message, the name, the contrast (M1 to M8) ==")
m = view("m-a-work.txt")
if m:
    img = pic("a", 1)
    wx, wy = m["win"][0], m["win"][1]
    marks = [(st, x - wx, y - wy, w, h) for st, x, y, w, h in m["marks"]]
    figures = [t for t in m["types"] if re.search(r"\d", t[6]) and re.search(r"(SF|LF|EA|\$|ft|in\b)", t[6])]
    rows = []
    for t in figures:
        x, y, w, h = rel_type(m, t)
        for st, mx, my, mw, mh in marks:
            gap = x - (mx + mw)
            if 0 <= gap <= 16 and abs((y + h / 2) - (my + mh / 2)) <= 10:
                rows.append((t[6], st, gap, (mx, my, mw, mh), (x, y, w, h)))
    shown = "; ".join(f"{w} <- {st} ({g:.0f} px)" for w, st, g, *_ in rows[:8])
    print("  the model's own statuses for the east wall (buildos show):")
    try:
        for line in open(EASTTXT):
            if re.match(r"\s+[=~?]", line) or re.match(r"\s+(=\s+)?[~?]", line): print("    " + line.rstrip())
    except Exception: pass
    print("  every figure in the picture's panels with a mark before it: " + (shown or "none"))
    n_assumed = sum(1 for r in rows if r[1] == "Assumed")
    reportM("M1", "marks before figures in the wall's panel (Assumed, within 16 px left of the figure)", f"{n_assumed} ({len(marks)} marks in view)", n_assumed >= 3, "(at least 3)")
    # M2: the picture's own dots
    if img:
        dots_in = []; dots_out = []
        for w, st, g, (mx, my, mw, mh), (fx, fy, fw, fh) in rows:
            colour = (217, 160, 43) if st == "Assumed" else (214, 88, 76)
            c = sum(1 for yy in range(int(my), int(my + mh)) for xx in range(int(mx), int(mx + mw)) if 0 <= xx < img.width and 0 <= yy < img.height and near(img.getpixel((xx, yy)), colour, 90))
            dots_in.append(c)
            bad = sum(1 for yy in range(int(fy), int(fy + fh)) for xx in range(int(fx), int(fx + fw)) if 0 <= xx < img.width and 0 <= yy < img.height and (near(img.getpixel((xx, yy)), (217, 160, 43), 50) or near(img.getpixel((xx, yy)), (214, 88, 76), 50) or near(img.getpixel((xx, yy)), (138, 85, 8), 40) or near(img.getpixel((xx, yy)), (185, 50, 39), 40)))
            dots_out.append(bad)
        reportM("M2", "dots of the mark's colour in each mark; amber or red dots in each figure's lettering", f"{dots_in}; {dots_out}", bool(dots_in) and all(c > 0 for c in dots_in) and all(c == 0 for c in dots_out), "(more than 0 in every mark; 0 in every figure)")
    else:
        reportM("M2", "the picture", "not found", False)
    # M3: what stands before "needs overhead and profit" in the top bar (call 290: it read "no figure")
    nof = [t for t in m["types"] if t[6].strip() == "needs overhead and profit" and t[3] - wy < 60]
    ok3 = False; said3 = "no 'needs overhead and profit' in the top bar"
    if nof:
        x, y, w, h = rel_type(m, nof[0])
        before = [st for st, mx, my, mw, mh in marks if 0 <= x - (mx + mw) <= 16 and abs((y + h / 2) - (my + mh / 2)) <= 10]
        ok3 = before == ["Unknown"]; said3 = f"before 'needs overhead and profit': {before or 'nothing'}"
    reportM("M3", "the top bar's 'needs overhead and profit' on the job entered Assumed", said3, ok3, "(the open red circle: Unknown)")
else:
    reportM("M1", "the box house entered Assumed", "session a did not run", False)

m = view("m-r-rest.txt")
if m:
    top = sorted([t for t in m["types"] if t[3] - m["win"][1] < 60 and t[2] - m["win"][0] > m["win"][2] / 2], key=lambda t: t[2])
    said = " | ".join(t[6] for t in top)
    want = "90 VIF, $29,586.20 cost impact"  # $30,546.20 before call 564 (a door's hand carries its unit and hardware), $26,766.89 before call 550 (36 lines on things in doubt joined their types' rows), 93 and $27,003.44 before contract 488F2, 84 and $17,683.44 before call 485: nine doors are asked their hand
    reportM("M4", "the top bar beside the price on the sample house", said, any(t[6] == want for t in top) and any(t[6].strip().lower() == "price" for t in top), f"(the word Price, then the price, then \"{want}\")")
    nm = [t for t in m["types"] if t[3] - m["win"][1] < 60 and t[2] - m["win"][0] < 400 and t[0] == 15.0]
    name = nm[0][6] if nm else ""
    wide = nm[0][4] if nm else 0
    reportM("M7", "the job's name in the top bar", f"'{name}' ({wide:.0f} px of {m['win'][2] * 0.4:.0f})", bool(nm) and (("\u2026" not in name) == (wide <= m["win"][2] * 0.4)) , "(whole where narrower than two fifths of the window; an ellipsis past that)")

def places(m):
    cards = len(m["messages"])
    last = sum(1 for t in m["types"] if t[3] - m["win"][1] > m["win"][3] - 40 and t[2] - m["win"][0] < m["win"][2] / 2 and len(t[6].split()) >= 2)
    return cards, last

def twice(m):
    seen = {}
    for t in m["types"]:
        words = t[6].split()
        if len(words) >= 4: seen.setdefault(" ".join(words), []).append(t)
    # a run of four words or more written in two places (a sentence written wholly in two texts, or one inside another)
    out = []
    keys = list(seen)
    for i, a in enumerate(keys):
        if len(seen[a]) > 1: out.append(a)
        for b in keys[i + 1:]:
            if a in b or b in a: out.append(min(a, b, key=len))
    return out

for tag, label in (("r-rest", "at rest, 1600"), ("r-work", "at work, 1600"), ("n-rest", "on the new job")):
    m = view(f"m-{tag}.txt")
    if not m: continue
    cards, last = places(m)
    dup = twice(m)
    reportM("M5", f"places a message stands, {label}: card, status line; runs of four words written twice", f"{cards} + {last} = {cards + last}; {len(dup)}" + (": " + "; ".join(d[:50] for d in dup[:3]) if dup else ""), cards + last <= 1 and not dup, "(1 at most; 0)")

m = view("m-w-work.txt")
if m and m["selected"]:
    reportM("M6", "at work at 1366 by 768: see G14 above", "as G14", "G14" not in FAILED)

for tag, label, session in (("r-rest", "at rest", "r"), ("n-rest", "on the new job", "n")):
    m = view(f"m-{tag}.txt"); img = pic(session, 1)
    if not (m and img): continue
    worst = (99, ""); green = 0
    floats = [rel(m, f) for f in m["floats"]]
    for t in m["types"]:
        x, y, w, h = rel_type(m, t)
        if t[0] > 30 or not any(f[0] <= x + w / 2 <= f[0] + f[2] and f[1] <= y + h / 2 <= f[1] + f[3] for f in floats): continue
        box = [img.getpixel((xx, yy)) for yy in range(max(0, int(y)), min(img.height, int(y + h))) for xx in range(max(0, int(x)), min(img.width, int(x + w)))]
        if not box: continue
        bg = tuple(sorted(c[i] for c in box)[len(box) // 2] for i in range(3))
        fg = tuple(int(t[1][i:i + 2], 16) for i in (0, 2, 4))
        c = ratio(fg, bg)
        if c < worst[0]: worst = (c, f"'{t[6][:24]}' {t[1]}")
        green += sum(1 for p in box if p[1] > p[0] + 25 and p[1] > p[2] + 10 and p[0] < 110)
    reportM("M8", f"contrast of each piece of lettering against the glass beside it ({label}): the least; dots of green", f"{worst[0]:.2f} to 1 at {worst[1]}; {green}", worst[0] >= 4.5 and green == 0, "(4.5 to 1 at the least; 0)")
# ---------------------------------------------------------------- call 264: the dock is one line; the dollars riding stay; one wording
def sized(tags=("rest", "l1", "l2", "l3")):
    for prefix in ("s", "l", "m", "x"):
        for tag in tags:
            m = view(f"m-{prefix}-{tag}.txt")
            if m and m["win"]: yield prefix, tag, m

# N1: every tool on the dock has the same top, exactly, and the dock's box is one tool high (52 + 5 + 5 + 2 = 64 units, times the lettering).
checked, bad = 0, []
for path in sorted(glob.glob(os.path.join(T, "m-*-rest.txt")) + glob.glob(os.path.join(T, "m-*-l[123].txt"))):
    m = load(path)
    if not m["tools"] or not m["win"] or not m["rect"]: continue
    s = m["lettering"][1] if m["lettering"] else 1.0
    tops = {n: m["rect"][n][1] for n in m["tools"] if n in m["rect"]}
    if not tops: continue
    checked += 1
    tag = os.path.basename(path)[2:-4]
    if len(set(tops.values())) != 1:
        bad.append(f"{tag}: {len(set(tops.values()))} different tops ({', '.join(f'{n} {t:.2f}' for n, t in list(tops.items())[:4])} ...)")
    first = m["rect"][next(iter(tops))]
    cx, cy = first[0] + first[2] / 2, first[1] + first[3] / 2
    home = [f for f in m["floats"] if f[0] <= cx <= f[0] + f[2] and f[1] <= cy <= f[1] + f[3]]
    dock = min(home, key=lambda f: f[2] * f[3]) if home else None
    if dock and dock[3] > 64.0 * s + 0.01:
        bad.append(f"{tag}: the dock's box is {dock[3]:.2f} high (one tool is {64.0 * s:.2f})")
reportM("N1", "the dock is one line: every tool has the same top and the dock's box is one tool high, at every screen and step of lettering", f"{checked} views; " + ("; ".join(bad[:4]) if bad else "all one line"), checked >= 8 and not bad, "(same top, exactly; one tool high)")

# N2: the cost impact at the default lettering are in the price cluster at every step of lettering.
riding = re.compile(r"\$[\d,]+\.\d\d cost impact")
def riding_in(m):
    return sorted({mm.group(0) for t in m["types"] for mm in [riding.search(t[6])] if mm})
lost = []; held = 0
for prefix in ("s", "l", "m", "x"):
    base = view(f"m-{prefix}-rest.txt")
    if not base: continue
    want = riding_in(base)
    if not want: continue
    held += 1
    for tag in ("l1", "l2", "l3"):
        m = view(f"m-{prefix}-{tag}.txt")
        if m and riding_in(m) != want:
            lost.append(f"{prefix} {tag} x{m['lettering'][1] if m['lettering'] else 1:.2f}: " + (", ".join(riding_in(m)) or "no figure of dollars of cost impact"))
reportM("N2", "the cost impact stays in the price cluster at every step of lettering", f"{held} screens hold a figure at the default" + ("; gone at " + "; ".join(lost[:4]) if lost else "; the same figure at every step"), held >= 3 and not lost, "(the same figure)")

# N3: the words of the level control and of the layers control are the same at every screen and step for the same state of the job.
def words_of(m, control):
    r = m["rect"].get(control)
    if not r: return None
    inside_ = [t for t in m["types"] if r[0] <= t[2] + t[4] / 2 <= r[0] + r[2] and r[1] <= t[3] + t[5] / 2 <= r[1] + r[3]]
    return " ".join(t[6] for t in sorted(inside_, key=lambda t: t[2]))
said = {"Levels": {}, "Layers": {}}
for prefix, tag, m in sized():
    for control in said:
        w = words_of(m, control)
        if w is not None: said[control].setdefault(w, []).append(f"{prefix}-{tag}")
wrong = [f"{c}: " + "; ".join(f"'{w}' at {', '.join(at[:3])}{' ...' if len(at) > 3 else ''}" for w, at in ws.items()) for c, ws in said.items() if len(ws) != 1]
reportM("N3", "one wording in the view cluster: the level control and the layers control read the same at every screen and step", ("; ".join(wrong) if wrong else "; ".join(f"{c} '{next(iter(ws))}'" for c, ws in said.items() if ws)), not wrong and all(said.values()), "(one word each)")

# N4: the job's menu shows every row: where quietw has it open, no "more below" strip, and the last row (Text size) whole inside the sheet. Exact.
opened, short = 0, []
for path in sorted(glob.glob(os.path.join(T, "m-*.txt"))):
    m = load(path)
    sheet = m["rect"].get("Job menu sheet")
    if not sheet or not m["win"]: continue
    opened += 1
    tag = os.path.basename(path)[2:-4]
    if "More below" in m["rect"]: short.append(f"{tag}: a 'more below' strip stands in the menu")
    last = [t for t in m["types"] if t[6].startswith("Text size: ")]   # the row says its step (call 281)
    if not last: short.append(f"{tag}: the Text size row is not on screen (the sheet is {sheet[2]:.0f} by {sheet[3]:.0f})")
    elif not (last[0][2] >= sheet[0] and last[0][3] >= sheet[1] and last[0][2] + last[0][4] <= sheet[0] + sheet[2] and last[0][3] + last[0][5] <= sheet[1] + sheet[3]):
        short.append(f"{tag}: the Text size row runs past the sheet")
reportM("N4", "the job's menu shows every row: no 'more below' strip, and its last row (Text size) whole inside the sheet", f"{opened} views with the menu open; " + ("; ".join(short[:4]) if short else "every row whole"), opened >= 8 and not short, "(exact)")

# N5: no word of the card of what was said, of the control that brings it back, or of the next-step line ends in dots.
dotted, seen = [], 0
for path in sorted(glob.glob(os.path.join(T, "m-*.txt"))):
    m = load(path)
    if not m["win"]: continue
    homes = [tuple(b) for b in m["messages"]]
    if "Last message" in m["rect"]: homes.append(m["rect"]["Last message"])
    nexts = [t for t in m["types"] if t[6].startswith("Next:")]
    for t in m["types"]:
        inside_ = any(h[0] <= t[2] + t[4] / 2 <= h[0] + h[2] and h[1] <= t[3] + t[5] / 2 <= h[1] + h[3] for h in homes) or any(abs(t[3] - n[3]) < 12 and t[2] >= n[2] - 20 and t[2] <= n[2] + n[4] + 60 for n in nexts)
        if inside_:
            seen += 1
            if t[6].rstrip().endswith("...") or t[6].rstrip().endswith("\u2026"): dotted.append(f"{os.path.basename(path)[2:-4]}: '{t[6][-40:]}'")
reportM("N5", "no word of a message, or of the next-step line, ends in dots", f"{seen} pieces of lettering read; " + ("; ".join(dotted[:4]) if dotted else "none cut"), seen >= 10 and not dotted, "(exact)")

print()
# N6: no panel stands for a thing that is not drawn (call 264, point 7; the judge's L13). The west window is selected and the Wall tool taken from All
# levels, which lets go of what was picked (before contract 490S it put the plan at the foundation, where the window is not drawn): nothing is
# selected and the panel with Copy it and Delete it is not up.
m = view("m-r-work.txt")
if m:
    standing = [n for n in ("Copy it", "Delete it") if n in m["rect"]]
    held = m["selected"][0] if m["selected"] else None
    reportM("N6", "no panel stands for a thing that is not drawn: with the west window selected and then the Wall tool in hand, nothing is selected and no thing's panel stands",
            "nothing selected, no panel" if held is None and not standing else f"'{held}' is selected; the panel's {', '.join(standing) or 'rows'} stand", held is None and not standing, "(exact)")
else:
    reportM("N6", "no panel stands for a thing that is not drawn", "the work view was not taken", False, "(exact)")

# N7: no two floating things lie over each other (call 267, point 1). At every view taken, the boxes of the floating things (the map's float rows)
# are pairwise apart: no area in common (boxes that only share an edge do not overlap). Not counted: a sheet against the cluster it opens from.
def float_names(m):
    boxes = []
    sheets = {n: b for n, b in m["rect"].items() if n.endswith(" sheet")}
    for f in m["floats"]:
        f = rel(m, f)
        name = None
        for n, b in sheets.items():
            if all(abs(f[i] - b[i]) < 1.5 for i in range(4)): name = n
        if name is None:
            for n, label in (("Job menu", "job cluster"), ("VIF", "price cluster"), ("Getting started", "next-step line"), ("Copy it", "thing's panel"), ("Source", "thing's panel"),
                             ("Levels", "view cluster"), ("Layers", "view cluster"), ("Hide message", "card of what was said"), ("Last message", "last message"),
                             ("Wall", "dock"), ("More tools", "dock"), ("Move", "dock")):
                b = m["rect"].get(n)
                if b and f[0] - 0.5 <= b[0] + b[2] / 2 <= f[0] + f[2] + 0.5 and f[1] - 0.5 <= b[1] + b[3] / 2 <= f[1] + f[3] + 0.5: name = label; break
        boxes.append((name or f"float at {f[0]:.0f},{f[1]:.0f}", f))
    return boxes

def own(a, b):   # a sheet and the cluster it opens from are not counted against each other
    jobs = ("Job menu sheet", "Import sheet", "Export sheet", "Getting started sheet", "Activity log sheet", "Shortcuts sheet", "Catalog sheet")
    views = ("Layers sheet", "Levels sheet", "View sheet")
    for x, y in ((a, b), (b, a)):
        if (x in jobs and y == "job cluster") or (x in views and y == "view cluster"): return True
    return False

crossed, seen7 = [], 0
for path in sorted(glob.glob(os.path.join(T, "m-*.txt"))):
    m = load(path)
    if not m["win"]: continue
    boxes = float_names(m); seen7 += 1
    for i in range(len(boxes)):
        for j in range(i + 1, len(boxes)):
            (na, a_), (nb, b_) = boxes[i], boxes[j]
            w = min(a_[0] + a_[2], b_[0] + b_[2]) - max(a_[0], b_[0]); h = min(a_[1] + a_[3], b_[1] + b_[3]) - max(a_[1], b_[1])
            if w > 0.005 and h > 0.005 and not own(na, nb):
                crossed.append(f"{os.path.basename(path)[2:-4]}: {na} and {nb} by {w:.2f} x {h:.2f}")
reportM("N7", "no two floating things lie over each other, at every screen and step", f"{seen7} views; " + ("; ".join(crossed) if crossed else "none"), seen7 >= 20 and not crossed, "(exact)")

# N8: the dock keeps its drawing tools before the view's cluster keeps its extras (call 278; demos/quietw.md, "What call 278 added"). At both screens
# (1366 by 768, 1600 by 960) and every step of lettering, the sample house at rest. The cluster's box is the float that holds Layers; the dock's the
# float that holds Move. (a) Wall, Door and Window each have a model row inside the dock's box, not a way row: 3 of 3 in each of the eight views.
# (b) where fewer than six building tools stand by name, no Walk, Zoom to fit or North arrow inside the cluster's box, and each has a way row through View.
# (c) at 1600 by 960 at rest and at the first step of lettering: Walk, Zoom to fit and North arrow inside the cluster, none through View, and the six on the dock.
def ways_of(path):
    out = {}
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        if f[0] == "way" and len(f) >= 3: out[f[1]] = f[2]
    return out

def box_holding(m, name):
    b = m["rect"].get(name)
    if not b: return None
    cx, cy = b[0] + b[2] / 2, b[1] + b[3] / 2
    home = [f for f in m["floats"] if f[0] <= cx <= f[0] + f[2] and f[1] <= cy <= f[1] + f[3]]
    return min(home, key=lambda f: f[2] * f[3]) if home else None

def inside(b, box):
    return bool(b and box) and box[0] <= b[0] and box[1] <= b[1] and b[0] + b[2] <= box[0] + box[2] and b[1] + b[3] <= box[1] + box[3]

SIX = ("Wall", "Door", "Window", "Floor", "Room", "Roof")
EXTRAS = ("Walk", "Zoom to fit", "North arrow")
short8, unfolded8, changed8, seen8, said8 = [], [], [], 0, []
for prefix, label in (("s", "1366"), ("l", "1600")):
    for tag in ("rest", "l1", "l2", "l3"):
        path = os.path.join(T, f"m-{prefix}-{tag}.txt")
        if not os.path.exists(path): continue
        m = load(path); ways = ways_of(path)
        if not m["win"]: continue
        seen8 += 1
        dock, cluster = box_holding(m, "Move"), box_holding(m, "Layers")
        on_dock = [n for n in SIX if inside(m["rect"].get(n), dock) and n not in ways]
        three = [n for n in ("Wall", "Door", "Window") if n in on_dock]
        shown = [n for n in EXTRAS if inside(m["rect"].get(n), cluster)]
        through = [n for n in EXTRAS if ways.get(n) == "View"]
        said8.append(f"{label} {tag}: {len(three)} of 3, {len(on_dock)} of 6 on the dock; cluster {cluster[2]:.0f} wide with {', '.join(shown) or 'none of the three'}" if cluster else f"{label} {tag}: no cluster")
        if len(three) < 3: short8.append(f"{label} {tag}: {len(three)} of 3 ({', '.join(three) or 'none'})")
        if len(on_dock) < 6 and (shown or len(through) < 3):
            unfolded8.append(f"{label} {tag}: {len(on_dock)} of 6 on the dock while the cluster shows {', '.join(shown) or 'none'} and View holds {', '.join(through) or 'none'}")
        if prefix == "l" and tag in ("rest", "l1") and (len(shown) < 3 or through or len(on_dock) < 6):
            changed8.append(f"{label} {tag}: the cluster shows {', '.join(shown) or 'none'}, View holds {', '.join(through) or 'none'}, the dock {len(on_dock)} of 6")
print("  N8 by view: " + "; ".join(said8))
reportM("N8", "(a) Wall, Door and Window stand on the dock by name, at both screens and every step", f"{seen8} views; " + ("; ".join(short8) if short8 else "3 of 3 in each"), seen8 >= 8 and not short8, "(3 of 3 in each of the eight views)")
reportM("N8", "(b) where fewer than six building tools stand by name, the cluster is folded: no Walk, Zoom to fit or north arrow on its line, each through View", "; ".join(unfolded8) if unfolded8 else "none", seen8 >= 8 and not unfolded8, "(none)")
reportM("N8", "(c) at 1600 by 960 at rest and at the first step of lettering nothing is folded: the cluster shows all three, the dock all six", "; ".join(changed8) if changed8 else "as before", seen8 >= 8 and not changed8, "(as before)")

# Contract 473L (call 473, point 2; docs/VISUAL.md G15): the same "nothing is cut" on the estimate window, at every screen and step of
# lettering this demonstration runs. The program's own account says what is cut: a `cut sheet` row is a word or a figure whose side is
# outside what holds it; a control's box past the window's side is one too; and a table whose column heading "Sub, general" is not in the
# text while "Material" is, has columns pushed off its side. The job's name in the title card and the foot line are contract 472S's.
def sheet_cuts(T):
    seen, out = 0, []
    for path in sorted(glob.glob(os.path.join(T, "m-*.txt"))):
        rows = [l.rstrip("\n").split("\t") for l in open(path)]
        win = next((r for r in rows if len(r) >= 6 and r[0] == "window" and r[1] == "sheet"), None)
        if not win or float(win[4]) <= 0: continue
        seen += 1
        wx, wy, ww, wh = (float(v) for v in win[2:6])
        s = next((float(r[2]) for r in rows if r[0] == "lettering"), 1.0)
        tag = os.path.basename(path)[2:-4]
        here = []
        for r in rows:
            if len(r) >= 5 and r[0] == "cut" and r[1] == "sheet":
                word, y = r[2], float(r[4])
                if word.startswith("Sample whole house") or y > wy + wh - 42 * s: continue
                here.append("'" + word[:28] + "'")
            if len(r) >= 7 and r[0] == "rect" and r[1] == "sheet":
                left, w = float(r[3]), float(r[5])
                if left < wx - 1 or left + w > wx + ww + 1: here.append(r[2][:40])
        words = [r[2] for r in rows if len(r) >= 5 and r[0] == "text" and r[1] == "sheet"]
        if "MATERIAL" in words and "SUB, GENERAL" not in words: here.append("the Sub, general column is off the window")
        # A word whose middle is past the edge is in no `text` row at all: the title card's "unknown" tag is asked for by name where the sample
        # house's "assumed" tag stands.
        if any(w.endswith(" assumed") for w in words) and not any(w.endswith(" unknown") for w in words): here.append("the unknown tag is off the window")
        if here: out.append(f"{tag} ({ww:.0f} wide, x{s:.2f}): {len(here)}: " + ", ".join(dict.fromkeys(here[:8])))
    return seen, out

seenS, cutS = sheet_cuts(T)
reportM("S15", "nothing is cut on the estimate window, at any screen or lettering", f"{seenS} views; " + (" | ".join(cutS) if cutS else "none"), seenS >= 8 and not cutS, "(exact)")

# Contract 473L2 (call 487, point 5): the title card's marks ("values known", "assumed", "unknown") stand on one line together at every screen and
# step of lettering. The map gives the box of the three together: one line of them is under 26 units high, two lines over 28.
def title_marks(T):
    seen, out = 0, []
    for path in sorted(glob.glob(os.path.join(T, "m-*.txt"))):
        rows = [l.rstrip("\n").split("\t") for l in open(path)]
        s = next((float(r[2]) for r in rows if r[0] == "lettering"), 1.0)
        box = next((r for r in rows if len(r) >= 7 and r[0] == "rect" and r[1] == "sheet" and r[2] == "Title marks"), None)
        if not box: continue
        seen += 1
        if float(box[6]) > 26 * s: out.append(f"{os.path.basename(path)[2:-4]} (x{s:.2f}): {float(box[6]):.0f} high")
    return seen, out

seenT, tallT = title_marks(T)
reportM("N9", "the title card's marks stand on one line", f"{seenT} views; " + (" | ".join(tallT) if tallT else "one line in each"), seenT >= 8 and not tallT, "(one line: 26 units or less)")

# ---------------------------------------------------------------- contract 498S: the window at a small size (quietw.md, F1 to F3)
def small_sizes(T):
    import math
    HOUSE = [(x, y, 0.0) for x in (0.0, 40.0) for y in (0.0, 28.0)] + [(x, y, 19.0) for x in (-1.0, 41.0) for y in (-1.0, 29.0)] + [(14.0, 14.0, 26.5), (26.0, 14.0, 26.5)]
    PLAN = [(x, y, 0.0) for x in (0.0, 40.0) for y in (0.0, 28.0)]
    def rows_of(path): return [l.rstrip("\n").split("\t") for l in open(path)]
    def dots(view, W, H, p):          # a place of the job (ft east, north, up) through the view the program says it has
        eye, at = view["eye"], view["at"]
        f = norm(sub(at, eye)); up = (0, 0, -1) if view["tilt"] > 85.9 else (0, 1, 0)
        r = norm(cross(f, up)); u = cross(r, f); d = sub((p[0] - 20.0, p[2], -(p[1] - 14.0)), eye); z = dot(d, f)
        t = math.tan(0.698_131_7 / 2)
        return ((dot(d, r) / (z * t * W / H) + 1) / 2 * W, (1 - dot(d, u) / (z * t)) / 2 * H)
    def sub(a, b): return tuple(a[i] - b[i] for i in range(3))
    def dot(a, b): return sum(a[i] * b[i] for i in range(3))
    def cross(a, b): return (a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0])
    def norm(a): l = math.sqrt(dot(a, a)); return tuple(x / l for x in a)
    for s, W, H in (("e", 1024.0, 720.0), ("f", 720.0, 720.0)):
        for tag, said in (("open", "as the job opens"), ("fit", "after F"), ("plan", "on the plan"), ("planfit", "on the plan, after F")):
            path = os.path.join(T, f"k-{s}-{tag}.txt")
            if not os.path.exists(path): continue
            rows, m = rows_of(path), load(path)
            k = m["lettering"][1]
            if (m["win"][2], m["win"][3]) != (W, H):
                reportM("F1", f"{W:.0f} by {H:.0f}, {said}", f"the window is {m['win'][2]:.0f} by {m['win'][3]:.0f}", False); continue
            # The boxes of what stands always: the card of what was said, its strip and the pointer's chip come and go.
            comes = [rel(m, b) for b in m["messages"]] + [rel(m, tuple(float(v) for v in r[3:7])) for r in rows if r[0] == "rect" and r[1] == "model" and r[2] == "Last message"]
            chips = [t for t in m["types"] if t[0] == 11.0 and t[6] in ("Plan", "3D")]
            def gone(b):
                if any(abs(b[i] - c[i]) <= 1.5 for c in comes for i in (0,)) and any(abs(b[1] - c[1]) <= 1.5 and abs(b[3] - c[3]) <= 1.5 for c in comes): return True
                return 26 * k <= b[3] <= 31 * k and any(b[0] <= t[2] - m["win"][0] <= b[0] + 40 * k and b[1] <= t[3] - m["win"][1] <= b[1] + b[3] for t in chips)
            boxes = [b for b in (rel(m, f) for f in m["floats"]) if not gone(b)]
            top = max([b[1] + b[3] for b in boxes if b[1] + b[3] / 2 < H / 2], default=0.0) ; bottom = min([b[1] for b in boxes if b[1] + b[3] / 2 >= H / 2], default=H)
            on_plan = tag.startswith("plan")
            if on_plan: bottom -= (104 + 8) * k        # the card of a tool's fields: its room is kept, with a tool in hand or not
            left, right = 16 * k, W - 16 * k
            if on_plan:
                zero = next((tuple(float(v) for v in r[1:4]) for r in rows if r[0] == "plan"), None)
                if zero is None: reportM("F1", f"{W:.0f} by {H:.0f}, {said}", "the plan is not on the map", False); continue
                seen = [(zero[0] - m["win"][0] + p[0] * zero[2], zero[1] - m["win"][1] - p[1] * zero[2]) for p in PLAN]
            else:
                f = open(os.path.join(T, f"kv-{s}-{tag}.txt")).read().rstrip("\n").split("\t")
                v = {"eye": tuple(map(float, f[2].split())), "at": tuple(map(float, f[3].split())), "tilt": float(f[5])}
                seen = [dots(v, W, H, p) for p in HOUSE]
            x0, x1 = min(p[0] for p in seen), max(p[0] for p in seen); y0, y1 = min(p[1] for p in seen), max(p[1] for p in seen)
            dx, dy = (x0 + x1 - left - right) / 2, (y0 + y1 - top - bottom) / 2
            whole = x0 >= left and x1 <= right and y0 >= top and y1 <= bottom
            reportM("F1", f"{W:.0f} by {H:.0f}, {said}: the house in the room the panels leave", f"room {left:.0f} to {right:.0f} by {top:.0f} to {bottom:.0f}; the house {x0:.0f} to {x1:.0f} by {y0:.0f} to {y1:.0f}; its middle off by {dx:.1f}, {dy:.1f}",
                    whole and abs(dx) <= 0.05 * (right - left) and abs(dy) <= 0.05 * (bottom - top), f"(whole, and off by no more than {0.05 * (right - left):.1f}, {0.05 * (bottom - top):.1f})")
    # F2: the price's word and its figure, on one line of the price's cluster, in every small view.
    seen, bad = 0, []
    for path in sorted(glob.glob(os.path.join(T, "k-*.txt"))):
        m = load(path); seen += 1; tag = os.path.basename(path)[2:-4]
        k = m["lettering"][1]
        top = [t for t in m["types"] if t[3] - m["win"][1] < 60 * k]
        fig = next((t for t in top if re.fullmatch(r"\$[\d,]+(\.\d\d)?", t[6])), None)
        word = fig and next((t for t in top if t[6] in ("Price", "Price so far") and abs(t[3] + t[5] / 2 - fig[3] - fig[5] / 2) <= 4 * k and t[2] + t[4] <= fig[2]), None)
        want = r"\$\d{1,3}(,\d{3})*\.\d\d"  # to the cent at every width (call 548); whole dollars under 900 units wide before it
        if not fig: bad.append(f"{tag}: no figure in dollars")
        elif not word: bad.append(f"{tag}: {fig[6]} with no word Price")
        elif not re.fullmatch(want, fig[6]): bad.append(f"{tag}: {fig[6]} at {m['win'][2] / k:.0f} units wide")
    if seen: reportM("F2", "the price has its word and its dollars", f"{seen} views; " + ("; ".join(bad) if bad else "Price in each"), not bad)
    # F3: the price on the first screen of the estimate window.
    names = ["0", "1", "2", "3", "down"]
    for n in names:
        path = os.path.join(T, f"k-p-{n}.txt")
        if not os.path.exists(path): continue
        rows, m = rows_of(path), load(path)
        k = m["lettering"][1]; wx, wy, ww, wh = m["sheetwin"]
        text = [(r[2], float(r[3]), float(r[4])) for r in rows if r[0] == "text" and r[1] == "sheet"]
        words = [t for t in text if t[0] in ("Price", "Price so far")]
        good = [(t, f) for t in words for f in text if re.fullmatch(r"\$[\d,]+\.\d\d", f[0]) and abs(f[2] - t[2]) <= 12 * k and f[1] > t[1] and t[2] + 9 * k <= wy + wh - 38 * k]
        what = "with the recap's own Price line scrolled to" if n == "down" else f"lettering x{k:.2f}"
        size = (ww, wh) == (880.0, 420.0)
        reportM("F3", f"the estimate window {ww:.0f} by {wh:.0f}, {what}: the price on the screen, once", ", ".join(f"{t[0]} {f[0]} at {t[2] - wy:.0f} of {wh:.0f}" for t, f in good) or f"no Price ({len(words)} words Price)", size and len(good) == 1)
small_sizes(T)
# No floating thing over another in any view at a small size.
crossed, small = [], sorted(glob.glob(os.path.join(T, "k-[ef]-*.txt")))
for path in small:
    m = load(path); fs = m["floats"]
    for i in range(len(fs)):
        for j in range(i + 1, len(fs)):
            a, b = fs[i], fs[j]
            w, h = min(a[0] + a[2], b[0] + b[2]) - max(a[0], b[0]), min(a[1] + a[3], b[1] + b[3]) - max(a[1], b[1])
            if w > 0.005 and h > 0.005: crossed.append(f"{os.path.basename(path)[2:-4]}: {w:.0f} by {h:.0f}")
if small: reportM("N7", "at 1024 and 720 no floating thing lies over another", f"{len(small)} views; " + ("; ".join(crossed) or "none"), not crossed, "(exact)")

print("Lines 8 and 9 (colour) are the test in crates/app/src/theme.rs; run `cargo test -p buildos-app contrast`.")
if FAILED:
    print("FAILED lines:", ", ".join((f"G{n}" if isinstance(n, int) else n) for n in sorted(set(FAILED), key=str)))
    sys.exit(1)
print("every line reached its figure")
PY
echo
# The pictures a second pass would wipe: kept where KEEP says, when it is set.
if [ -n "${KEEP:-}" ]; then mkdir -p "$KEEP"; cp -r "$OUT"/. "$KEEP"/; fi
python3 -I "$T/measure.py" "$T" "$OUT" "$T/box-east.txt" "$T/vif-sample.txt"
