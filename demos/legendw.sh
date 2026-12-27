#!/usr/bin/env bash
# The legend of what is drawn now (contract 495K; demos/legendw.md, which is the standard and has the figures by hand). Four
# sessions: n (an empty job), d (a wall to demolish), r (a hip roof), h (the made-up whole house, and a plan in the second window).
# Every line of the check is printed (LINE A1 PASS ...); the script fails at its end if any is red.
# Run from the root through tools/window-run.sh:  [BUILDOS_BIN=<folder>] demos/legendw.sh [pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/legend}"; mkdir -p "$OUT"; rm -f "$OUT"/m-*.txt
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up survey")

echo "== The jobs =="
"$P" new "$T/n.json" "Empty (not a real job)" >/dev/null
"$P" new "$T/d.json" "Renovation (not a real job)" >/dev/null
S="$("$P" level "$T/d.json" ground --elevation "0 ft" --height "9 ft" "${K[@]}" | grep -oE 'level-[0-9]+|storey-[0-9]+' | head -1)"
WT="$("$P" type "$T/d.json" wall "wall 6 in" --thickness "6 in" "${K[@]}" | grep -oE 'type-[0-9]+' | head -1)"
SOUTH="$("$P" wall "$T/d.json" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | head -1)"
PART="$("$P" wall "$T/d.json" "$S" "$WT" --points "12,0 12,16" --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | head -1)"
cp "$T/d.json" "$T/d0.json"
"$P" mark "$T/d.json" "$SOUTH" existing "${K[@]}" >/dev/null
"$P" mark "$T/d.json" "$PART" demolish "${K[@]}" >/dev/null
"$P" new "$T/r.json" "Roof (not a real job)" >/dev/null
"$P" roof "$T/r.json" "Main roof" --points "0,0 24,0 24,16 0,16" --pitch 6:12 --eave-height "9 ft" "${K[@]}" >/dev/null
"$P" sixteen "$T/h.json" >/dev/null
"$P" takeoff "$T/h.json" > "$T/takeoff.txt"; cp "$T/takeoff.txt" "$OUT/takeoff.txt"
WALL="$("$P" show "$T/h.json" | awk '/\[wall\]/ {print $1; exit}')"; echo "  the wall picked in session h is $WALL"

cat > "$T/kit.sh" <<'KIT'
export BUILDOS_SETTINGS="$T/settings.txt"
. "$REPO/demos/window.sh"
keep_map() { drawn_for 3 2; cp "$BUILDOS_MAP" "$OUT/m-$1.txt"; }
# The Legend, where there is one: on the program of before there is none, and the check says so.
there() { [ -n "$(where model "$1")" ] || [ -n "$(way_of "$1")" ] || [ -n "$(away "$1")" ]; }
legend() { if there Legend; then on Legend; park; else echo "no control named Legend at $1"; fi; keep_map "$1"; shot; }
legend_shut() { if [ -n "$(awk -F'\t' '$1=="legend" && $2=="model"' "$BUILDOS_MAP")" ]; then on Legend; park; fi; keep_map "$1"; }
KIT
export REPO="$PWD" APP T ICD
session() { local n="$1" shots="$OUT/$1"; mkdir -p "$shots"; cat > "$T/$n.sh"; chmod +x "$T/$n.sh"
  timeout 1500 xvfb-run -a -s "-screen 0 2560x1440x24" env OUT="$OUT" SHOTS="$shots" bash "$T/$n.sh" || true; }
HEAD='. "$T/kit.sh"; export BUILDOS_SHOTS="$SHOTS"; rm -f "$BUILDOS_SETTINGS"'

session n <<S1
$HEAD
open_window "$T/n.json"; park; keep_map n-rest; shot
close_window
S1
session d <<S2
$HEAD
export MODEL_ORIGIN="12 8"
open_window "$T/d0.json"; on "Plan"; sleep 6; park; keep_map d-unmarked; shot
close_window
open_window "$T/d.json"; park
turn_to 0; park
place_box south 0.6 -0.25 1 23.4 -0.25 7.5; cp "$T/box-south" "$OUT/m-box-south.txt"
shot
on "Plan"; sleep 6; park; keep_map d-shut
legend d-open
legend_shut d-again
on "3D"; sleep 6; park
legend d-3d
close_window
S2
session r <<S3
$HEAD
open_window "$T/r.json"; park; keep_map r-shut
legend r-open
on "Plan"; sleep 6; park; keep_map r-plan; shot
close_window
S3
session h <<S4
$HEAD
open_window "$T/h.json"; park; keep_map h-rest; shot
on "Plan"; sleep 8; park
legend h-plan
on "Show Mechanical"; sleep 6; park; legend h-nomech
on "Show Mechanical"; sleep 6; on "Show Known, Assumed, Unknown"; sleep 6; park; legend h-sure
on "Show Known, Assumed, Unknown"; sleep 6
esc; esc; park
at 34 10; sleep 4; keep_map h-picked
read -r MX MY <<<"\$(awk -F'\t' '\$1=="mark" && \$2=="model" && \$3=="Assumed" && \$5 > 70 {print int(\$4 + \$6 / 2), int(\$5 + \$7 / 2); exit}' "\$BUILDOS_MAP")"
if [ -n "\${MX:-}" ]; then xdotool mousemove "\$MX" "\$MY"; drawn_for 4 3; keep_map h-tip; shot; park; keep_map h-notip; fi
esc; esc; park
on "Show Clashes"; sleep 6; esc; park; drawn_for 4 3
xdotool mousemove \$(plan_px 11 27.5292); drawn_for 5 4; keep_map h-clash; shot; park; keep_map h-noclash
on "Show Clashes"; sleep 6; esc; park
sheet "Window Plan"; sleep 10
if [ -n "\$(where sheet 'Plan 1 legend')" ]; then sheet "Plan 1 legend"; fi
park; keep_map h-second; shot
close_window
S4
[ ! -s "$T/missing.txt" ] || { echo "a control was not on screen:"; cat "$T/missing.txt"; }

echo
echo "== The check =="
OUT="$OUT" python3 -I - <<'PY'
import os, re, sys
out = os.environ["OUT"]; failed = []
def line(n, ok, said):
    print(f"LINE {n} {'PASS' if ok else 'FAIL'} {said}")
    if not ok: failed.append(n)
def m(name):
    try: return [l.rstrip("\n").split("\t") for l in open(f"{out}/m-{name}.txt")]
    except OSError: return None
def control(rows, name="Legend", win="model"):
    return rows is not None and any((r[0] == win and r[1] == name) or (r[0] == "way" and r[1] == name) for r in rows if len(r) > 1)
def legend(rows, win="model"):
    return [(r[2], r[3], int(r[4]), r[5], r[6]) for r in rows or [] if r[0] == "legend" and r[1] == win]
def group(rows, g, win="model"): return [(w, n) for (gg, w, n, _, _) in legend(rows, win) if gg == g]
r = m("n-rest"); line("A1", r is not None and not control(r), "an empty job: no Legend")
r = m("d-unmarked"); line("B1", r is not None and not control(r), "five walls, none marked: no Legend")
r = m("d-shut"); line("B2", control(r) and not legend(r), "marked: the Legend is there, and shut")
want = [("New", 3), ("Existing to remain", 1), ("Demolish", 1)]
for n, name in (("B3", "d-open"), ("B3-3D", "d-3d")):
    got = group(m(name), "Work"); line(n, got == want, f"{got}, by hand {want}")
r = m("d-again"); line("B4", control(r) and not legend(r), "pressed again: put away")
try:
    from PIL import Image
    x0, y0, x1, y1 = map(int, open(f"{out}/m-box-south.txt").read().split())
    im = Image.open(f"{out}/d/01-model.png").convert("RGB"); red = 0
    for x in range(x0, x1):
        for y in range(y0, y1):
            p = im.getpixel((x, y)); red += p[0] > 120 and p[0] - max(p[1], p[2]) > 60
    whole = max(1, (x1 - x0) * (y1 - y0)); line("B5", whole > 5000 and red < 20, f"{red} red dots of {whole} on the face of the south wall (none belongs there: under 20)")
except Exception as e: line("B5", False, f"no picture: {e}")
want = [("Eave", 4), ("Hip", 4), ("Ridge", 1)]
r = m("r-shut"); line("C0", control(r) and not legend(r), "a roof: the Legend is there as it opens, and shut")
r = m("r-open"); line("C1", group(r, "Roof") == want, f"{group(r, 'Roof')}, by hand {want}")
got = {w: c for (_, w, _, _, c) in legend(r)}; line("C2", got == {"Eave": "1B8A5A", "Hip": "E07B00", "Ridge": "C026D3"}, f"{got}")
line("C3", group(m("r-plan"), "Roof") == want, f"on the plan {group(m('r-plan'), 'Roof')}")
# What is on each system, by the command line: its runs and its fittings.
r = m("h-rest"); line("D1", bool(r) and ["way", "Legend", "View"] in [x[:3] for x in r] and not any(x[0] == "model" and x[1] == "Legend" for x in r), "as the house opens, shut up, it is a row of the View list")
r = m("h-plan"); sys_plan = group(r, "Systems")
words = [w for w, _ in sys_plan]; line("D2", len(words) >= 6 and len(set(words)) == len(words), f"{sys_plan}")
air = {"Supply air", "Return air", "Exhaust air", "Refrigerant"}
r = group(m("h-nomech"), "Systems"); line("D3", bool(r) and r == [x for x in sys_plan if x[0] not in air], f"{r}")
r = m("h-sure"); got = [w for w, _ in group(r, "Systems")]; line("D4", bool(group(r, "How sure")) and got == ["Supply air", "Return air", "Sanitary", "No size"], f"{group(r, 'How sure')}; edged in their system's colour: {got}")
def tip(rows, word): return any(r[0] == "type" and r[1] == "model" and r[-1] == word for r in rows or [])
line("D5", tip(m("h-tip"), "Assumed") and not tip(m("h-notip"), "Assumed"), "the word is up while the pointer rests on the mark, and goes")
line("D7", tip(m("h-clash"), "In a clash") and not tip(m("h-noclash"), "In a clash"), "the word is up while the pointer rests on the kitchen's clash, and goes")
r = m("h-second"); got = group(r, "Systems", "plan 1"); line("D6", control(r, "Plan 1 legend", "sheet") and len(got) >= 4, f"{got}")
print(f"{len(failed)} red: {' '.join(failed)}" if failed else "every line is green")
sys.exit(1 if failed else 0)
PY
