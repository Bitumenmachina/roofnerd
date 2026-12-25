#!/usr/bin/env bash
# Every sheet opens whole (call 264, piece 3d; demos/sheetsw.md is this demonstration written first). Ten sheets, each pressed by the word on
# its control, checked on the map and pictured; then a wall moved part way. Two views: 1600 by 960 at the default lettering, and 1366 by 696 at
# the largest. Run from the repository root:  [BUILDOS_BIN=<folder>] demos/sheetsw.sh [folder for the pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/sheetsw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/sheetsw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/sheets}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/house.json"; "$P" sixteen "$J" >/dev/null

cat > "$T/steps.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-$NAME.txt"; rm -f "$BUILDOS_SETTINGS"
park() { xdotool mousemove 900 330; drawn_for 2 1; }
keep() { cp "$BUILDOS_MAP" "$T/m-$NAME-$1.txt"; }
WANT=0
bigger() {
  xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1
  WANT=$((WANT + 1)); on "Larger text"
  local n=0
  while [ "$n" -lt 60 ] && ! awk -F'\t' -v w="$WANT" '$1=="lettering" && $2==w {f=1} END {exit !f}' "$BUILDOS_MAP"; do sleep 3; n=$((n + 1)); done
  drawn_for 4 6
}
open_window "$JOB"
park
if [ "$STEPS_LARGEST" = 1 ]; then bigger; bigger; bigger; fi
xdotool key Escape; drawn_for 3 4   # "Larger text" is a row of the job's menu, and the menu is left open
park; keep rest
# key, the control's name, the sheet's name on the map
while IFS='|' read -r key opener; do
  on "$opener"; drawn_for 3 6; park; keep "$key-open"; shot
  xdotool key Escape; drawn_for 3 4; keep "$key-shut"
done <<'LIST'
job|Job menu
bring|Import
write|Export
chest|All items
keys|Shortcuts
said|Activity log
steps|Getting started
layers|Layers
view|View
levels|Levels
LIST
# A wall of the house picked, Move taken, the pointer pressed on it and drawn part way along a move.
read -r HX HY < <(awk -F'\t' '$1=="house" {printf "%d %d\n", $2, $3; exit}' "$BUILDOS_MAP")
if [ -z "${HX:-}" ]; then echo "no house line in the map: no wall to pick" >> "$T/missing.txt"; fi
xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1
for off in "130 -90" "-130 -90" "60 -60" "-60 -60" "200 -120"; do
  set -- $off
  click $((HX + $1)) $((HY + $2)); park
  awk -F'\t' '$1=="selected" {f=1} END {exit !f}' "$BUILDOS_MAP" && break
done
read -r SX SY SW SH < <(awk -F'\t' '$1=="selected" {printf "%d %d %d %d\n", $3, $4, $5, $6; exit}' "$BUILDOS_MAP")
on "Move"
xdotool mousemove $((SX + SW / 2)) $((SY + SH / 2)); drawn_for 2 1.5; xdotool mousedown 1; drawn_for 2 1
for i in 1 2 3 4; do xdotool mousemove $((SX + SW / 2 + 12 * i)) $((SY + SH / 2)); drawn_for 2 1; done
keep move; shot
xdotool mouseup 1; drawn_for 2 3
close_window
STEPS

session() {   # $1 name, $2 screen, $3 whether the lettering goes to the largest
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" NAME="$1" JOB="$J" P="$P" STEPS_LARGEST="$3"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png
. "$PWD/demos/window.sh"
bash -n "$T/steps.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 2400 xvfb-run -a -s "-screen 0 ${2}x24" "$T/session-$1.sh" || true
  if [ -s "$T/missing.txt" ]; then echo "FAIL: session $1 stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
  if grep -q "panicked" "$T/app.log" 2>/dev/null; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
  [ -e "$T/end-$1" ] || { echo "FAIL: session $1 did not reach its end"; exit 1; }
  echo "  session $1 done"
}
session 1600 2560x1440 0
session 1366 1366x768 1

cat > "$T/check.py" <<'PY'
import os, sys

T = sys.argv[1]
SHEETS = [  # key, the sheet's name on the map, the lettering of its title
    ("job", "Job menu sheet", "Text size: {step}"), ("bring", "Import sheet", "Import"), ("write", "Export sheet", "Export"),
    ("chest", "Tool chest sheet", "Tool chest"), ("keys", "Shortcuts sheet", "Keyboard shortcuts"), ("said", "Activity log sheet", "Activity log"),
    ("steps", "Getting started sheet", "Getting started"), ("layers", "Layers sheet", "Layers"), ("view", "View sheet", "View"),
    ("levels", "Levels sheet", "Levels")]
MOVE = "Click a point on it, then where that point goes; or press on it and drag."
bad = 0

def load(path):
    m = {"win": None, "rect": {}, "types": []}
    if not os.path.exists(path):
        return None
    for line in open(path, encoding="utf-8", errors="replace"):
        f = line.rstrip("\n").split("\t")
        if f[0] == "window" and f[1] == "model":
            m["win"] = tuple(float(v) for v in f[2:6])
        elif f[0] == "rect" and f[1] == "model":
            m["rect"].setdefault(f[2], tuple(float(v) for v in f[3:7]))
        elif f[0] == "type" and f[1] == "model" and len(f) >= 9:
            m["types"].append((tuple(float(v) for v in f[4:8]), f[8]))
    return m

def inside(b, r, slack=0.01):
    return b[0] >= r[0] - slack and b[1] >= r[1] - slack and b[0] + b[2] <= r[0] + r[2] + slack and b[1] + b[3] <= r[1] + r[3] + slack

def line(ok, text):
    global bad
    print(("  PASS " if ok else "  FAIL ") + text)
    if not ok:
        bad += 1

for view, label, strip in (("1600", "1600 by 960, default lettering", True), ("1366", "1366 by 696, largest lettering", False)):
    print(label)
    for key, sheet, title in SHEETS:
        o, s = load(os.path.join(T, f"m-{view}-{key}-open.txt")), load(os.path.join(T, f"m-{view}-{key}-shut.txt"))
        if not o or sheet not in o["rect"]:
            line(False, f"{key} ({view}): not opened (no '{sheet}' on the map)")
            continue
        box, win, wrong = o["rect"][sheet], (0.0, 0.0, o["win"][2], o["win"][3]), []
        title = title.replace("{step}", "1 of 4" if view == "1600" else "4 of 4")   # the Text size row says its step (call 281)
        if not any(inside(b, box) and t == title for b, t in o["types"]):
            wrong.append(f"title '{title}' not drawn inside the sheet")
        for name, b in o["rect"].items():
            if name == sheet or not (box[0] <= b[0] + b[2] / 2 <= box[0] + box[2] and box[1] <= b[1] + b[3] / 2 <= box[1] + box[3]):
                continue
            if not inside(b, win):
                wrong.append(f"'{name}' at {b[0]:.2f},{b[1]:.2f} {b[2]:.2f}x{b[3]:.2f} is not whole in the window {win[2]:.0f}x{win[3]:.0f}")
        if strip and "More below" in o["rect"]:
            wrong.append("a 'more below' strip stands in it")
        if s is None or sheet in s["rect"]:
            wrong.append("it is not gone after Escape")
        line(not wrong, f"{key} ({view}): " + ("title drawn, every control whole in the window" + (", no 'more below' strip" if strip else "") + ", gone on Escape" if not wrong else "; ".join(wrong[:3])))
    # Call 267, point 5: the tool chest has no button named Close in its list; the sheet is put away by its mark, which stands in it.
    o = load(os.path.join(T, f"m-{view}-chest-open.txt"))
    if o and "Tool chest sheet" in o["rect"]:
        box = o["rect"]["Tool chest sheet"]
        stands = lambda n: n in o["rect"] and box[0] <= o["rect"][n][0] + o["rect"][n][2] / 2 <= box[0] + box[2] and box[1] <= o["rect"][n][1] + o["rect"][n][3] / 2 <= box[1] + box[3]
        wrong = (["a button named Close stands in it"] if stands("Close") or stands("Close tool chest") else []) + ([] if stands("Put the tool chest away") else ["its put-away mark does not stand in it"])
        line(not wrong, f"tool chest ({view}): " + ("no button named Close stands in it; its put-away mark does" if not wrong else "; ".join(wrong)))
    else:
        line(False, f"tool chest ({view}): not opened")
    m = load(os.path.join(T, f"m-{view}-move.txt"))
    line(bool(m) and any(t == MOVE for _, t in m["types"]), f"a move part way ({view}): " + ("the Move tool's card is up" if m and any(t == MOVE for _, t in m["types"]) else "the map does not say a move is in hand"))
print()
print("sheetsw: " + ("PASS" if not bad else f"FAIL ({bad} lines)"))
sys.exit(1 if bad else 0)
PY
python3 -I "$T/check.py" "$T"
