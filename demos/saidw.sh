#!/usr/bin/env bash
# What was said is never cut, and a clash says what meets what (call 290, points 5 and 6; calls 293 and 294; demos/saidw.md, which is the
# standard and has the figures by hand).
# Five sessions. Four on screens of their own size, as demos/cardw.sh has them: w (2560 by 1440, the window 1600 by 960, the first step),
# f (1024 by 768, the fourth step), t (1024 by 768, the third step) and s (720 by 520, the first step). In each, on the made-up whole house:
# F2 (one line, "Saved."), the Cabinets tool taken and boxes typed before a run is started (message A, three lines), and a new item typed in
# (message B, four lines); the map is kept with each standing on the strip. In w besides: the Clashes tab and the marks on the house, far
# and near (S7); a new item with a name of 80 letters (S5) and Activity log opened; the bench opened on "Vanity, 36 in" (message C).
# And r (2560 by 1440): the made-up roof sample with two runs crossing above its ridge, where no room is (S8).
# Every line of the check is printed (LINE w-S1 PASS ...); the script fails at its end if any line is red, so that the red proof on the
# programs of before reads line by line.
# Run from the root through tools/window-run.sh:  [BUILDOS_BIN=<folder>] demos/saidw.sh [pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/said}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
"$P" sixteen "$T/house.json" >/dev/null
for s in w f t s; do mkdir -p "$T/$s"; cp "$T/house.json" "$T/$s/house.json"; done

# S8's job: the made-up roof sample (a hip roof over 40 by 30 ft, its ridge from 15 to 25 ft east at 15 ft north and 17 ft 6 in up), a
# level, and a duct and a pipe crossing at 19 ft up over the middle of the ridge. No room is drawn: the clash is outside any room.
R="$T/r/roof.json"; mkdir -p "$T/r"; "$P" sample "$R" >/dev/null
K=(--status Assumed --source "made up for the demonstration")
made() { sed -n 's/^\([a-z]*-[0-9]*\):.*/\1/p' <<<"$1" | head -1; }
last() { grep -o '[a-z]*-[0-9]\{4\}' <<<"$1" | tail -1; }
LV="$(made "$("$P" level "$R" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
DT="$(made "$("$P" type "$R" duct "8 in round" --round "8 in" "${K[@]}")")"
PT="$(made "$("$P" type "$R" pipe "2 in" --round "2 in" "${K[@]}")")"
"$P" run "$R" "$LV" duct "$DT" --points "15,15 25,15" --height "19 ft" "${K[@]}" >/dev/null
"$P" run "$R" "$LV" pipe "$PT" --points "20,10 20,20" --height "19 ft" "${K[@]}" >/dev/null
"$P" clashes "$R" | head -2 | sed 's/^/    roof sample: /'

# What every session has beside the kit.
cat > "$T/kit.sh" <<'KIT'
win() { xdotool search --name 'BuildOS: model' | head -1; }
row() { grep $'^lettering\t' "$BUILDOS_MAP" 2>/dev/null | head -1 | cut -f2- | tr '\t' ' '; }
window_size() { awk -F'\t' '$1=="window" && $2=="model" {print $5, $6}' "$BUILDOS_MAP"; }
keep_map() { sleep 2; cp "$BUILDOS_MAP" "$OUT/m-$1.txt"; }
wait_row() { local n=0; while [ "$n" -lt 60 ] && [ "$(row | cut -d' ' -f1)" != "$1" ]; do sleep 3; n=$((n + 1)); done; drawn_for 4 6; }
press() { xdotool windowraise "$(win)"; drawn_for 2 1; on "$1"; }
larger_to() { press "Larger text"; wait_row "$1"; }
shut_menu() { local n=0; while [ -n "$(where model 'Smaller text')" ] && [ "$n" -lt 3 ]; do esc; n=$((n + 1)); done; }
# A list of the tool chest left open (it is a sheet of the job's menu, and what was said stands aside while one is open): one Esc puts it away.
# (Its sheet is named on the map; "New item" alone is not enough to tell it is open: the list scrolled to an item leaves it out.)
# One Esc, and the map waited on (up to 12 s) before a second is thought of: a second Esc, sent while the map still shows the sheet, lets go of
# the selection, or leaves the bench.
items_open() { [ -n "$(where model 'New item')" ] || [ -n "$(where model 'Tool chest sheet')" ]; }
shut_items() { local n=0 k; while items_open && [ "$n" -lt 2 ]; do esc; n=$((n + 1)); k=0; while items_open && [ "$k" -lt 6 ]; do sleep 2; k=$((k + 1)); done; done; }
# The card of what was said put away by its mark, as a person does, where it is up.
card_away() { if [ -n "$(where model 'Put the message away')" ]; then on "Put the message away"; fi; park; }
# Until the strip stands (the card has gone by itself, or was put away), at most 40 s.
strip_up() { local n=0; while [ -z "$(where model 'Last message')" ] && [ "$n" -lt 20 ]; do sleep 2; n=$((n + 1)); done; drawn_for 3 2; }
field() { xdotool type --delay 250 -- "$1"; drawn_for 3 1; xdotool key "${2:-Tab}"; drawn_for 3 2; }
new_item() { press "New item"; sleep 3; field "$1"; field "furnishing"; field "36 in"; field "24 in"; field "34 1/2 in" Return; sleep 4; shut_items; park; }
# One line: F2 saves, and "Saved." goes by itself.
one_line() { xdotool windowraise "$(win)"; focus; strike F2 3; sleep 10; strip_up; park; keep_map "$1-one"; shot; }
# Message A: the Cabinets tool in hand and boxes typed before a run is started; the card put away; the map kept with the tool in hand.
message_a() {
  press "Cabinets"; sleep 3; park
  typed "B18"; sleep 2; park
  keep_map "$1-A0"
  card_away; strip_up
  keep_map "$1-A"; shot
  local n=0; while [ -n "$(where model 'Cabinets card')" ] && [ "$n" -lt 3 ]; do esc; n=$((n + 1)); done
  park
}
# Message B: a new item typed in, named "Base cabinet"; it is selected and its panel stands on the right.
message_b() { new_item "Base cabinet"; sleep 8; strip_up; keep_map "$1-B"; shot; }
session_steps() {   # $1 the letter, capital; $2 how many presses of Larger
  export BUILDOS_SETTINGS="$T/settings-$1.txt"; rm -f "$BUILDOS_SETTINGS"
  open_window "$JOB"
  park
  echo "$1 WINDOW: $(window_size)"
  local i; for i in $(seq 1 "$2"); do larger_to "$i"; done
  echo "$1 ROW: $(row)"
  shut_menu; park
  if [ "$1" = W ]; then
    # S7: the Clashes tab, the house whole (far), then dived at the utility room (near).
    sheet "Clashes"; sleep 4
    strike f 4; view_rest; park; drawn_for 4 4
    keep_map W-K; shot
    export MODEL_ORIGIN="20 14"
    model_to 16.5 24 2; drawn_for 2 1
    local k; for k in 1 2 3 4 5 6; do xdotool click 4; drawn_for 2 1; done
    view_rest; park; drawn_for 4 4
    keep_map W-Kn; shot
    strike f 4; view_rest
    sheet "Estimate"; sleep 3; park
  fi
  one_line "$1"
  message_a "$1"
  message_b "$1"
  if [ "$1" = W ]; then
    # S5: a name of 80 letters; then Activity log, opened from the job's menu.
    esc; park
    new_item "Base cabinet with two drawers over one door, soft maple, for the west island end"; sleep 8; strip_up
    keep_map W-L; shot
    press "Activity log"; sleep 5; park
    keep_map W-M; shot
    esc; park
    # Message C: the sample catalog in, the vanity put on the bench.
    esc; park
    press "Sample catalog"; sleep 6; park
    on_at "Change item Vanity, 36 in"; sleep 5
    # On the bench the tool chest stays open beside the item (clusters::open_menu, call 195, 268): it is not put away, and Esc there would
    # leave the bench. Whether the strip stands there is what S3 reads.
    on_right "Bench"; sleep 12
    park; sleep 8; strip_up
    keep_map W-C; shot
  fi
  close_window
}
# Contract 473M: a new job, points 1 to 6 and the nine steps (T1 to T8 of demos/saidw.md), each through its control.
card_up() { [ -n "$(where model 'Put the message away')" ]; }
step_to() {   # $1 the map's name, $2 the step as the list says it: its row pressed, and the map kept with what that brought into view
  press "Step: $2"; sleep 3; park; keep_map "$1"; esc; sleep 1; if card_up; then card_away; fi
}
ten_steps() {   # $1 the letter of the maps; the rows are read off the list itself
  press "Getting started"; sleep 3; keep_map "$1-list"
  local i=0 what; grep $'^model\tStep: ' "$OUT/m-$1-list.txt" | sort -t $'\t' -k4,4n | cut -f2 | sed 's/^Step: //' > "$OUT/$1-steps.txt"; esc
  while IFS= read -r what <&7; do i=$((i + 1)); step_to "$1-$i" "$what"; done 7< "$OUT/$1-steps.txt"
}
new_steps() {
  export BUILDOS_SETTINGS="$T/settings-n.txt"; rm -f "$BUILDOS_SETTINGS"
  open_window "$JOB"
  sleep 6; park; keep_map N-new; shot                  # 01 a new job: Next names its control
  ten_steps E
  press "Next step: Add level"; sleep 3; keep_map N-next; shot   # 02 the control beside Next brings Add level into view
  on "Add level"; sleep 2; typed "Ground, 0 ft, 9 ft"; park
  # T1: what a tool said goes with the tool.
  press "Cabinets"; sleep 3; park; typed "B18"; sleep 2; keep_map N-tool; shot   # 03
  press "Door"; sleep 3; park; keep_map N-tool-gone; shot      # 04 another tool taken: what was said of the first is gone
  esc; sleep 2
  # T5: a file written out.
  press "Catalog (CSV)"; sleep 6; park; keep_map N-file; shot    # 05
  # T6: a plan, and its scale.
  press "Drawing"; sleep 3; on "File made-up-plan.pdf"; sleep 2; xdotool key Return; drawn_for 3 3; sleep 8; park
  on "Set scale"; park; at 13.02 8.78; at 66.18 8.78; typed "30 ft"; sleep 4; park; keep_map N-scale; shot    # 06
  # The first job: a house brought in, its walls, floor, room and runs.
  press "IFC model"; sleep 3; on "File made-up-house.ifc"; sleep 2; xdotool key Return; drawn_for 3 3; sleep 10; park; keep_map N-house; shot  # 07
  # T2 and T3: two refusals one after the other, nothing done between: one card, and how many came before it.
  if card_up; then card_away; fi
  xdotool windowraise "$(win)"; focus; strike q 3; keep_map N-first; strike c 3; park; keep_map N-second; shot   # 08
  press "Card More"; sleep 3; park; keep_map N-more; shot        # 09
  press "Earlier messages"; sleep 3; park; keep_map N-log; shot  # 10
  esc; park
  # T1: what names the view goes when the view moves.
  xdotool windowraise "$(win)"; focus; strike f 3; view_rest; park; keep_map N-view; shot     # 11
  xdotool mousemove 700 420; drawn_for 2 1; local k; for k in 1 2 3; do xdotool click 4; drawn_for 2 1; done; view_rest; park; sleep 2; keep_map N-view-gone; shot  # 12
  ten_steps D
  close_window
}
# T7: the slab clicked on the plan, its edge moved to the center lines of its walls on its panel and back, saved after each.
edge_steps() {
  export BUILDOS_SETTINGS="$T/settings-k.txt"; rm -f "$BUILDOS_SETTINGS"
  open_window "$JOB"
  sleep 6; press "Plan"; view_rest; park; at 16 8; sleep 4; park; keep_map K-picked; shot                         # 01 the slab's panel
  press "Centerline"; sleep 4; park; keep_map K-center; strike F2 3; sleep 4; cp "$JOB" "$OUT/K-center.json"; shot   # 02
  press "Outside face"; sleep 4; park; keep_map K-outside; strike F2 3; sleep 4; cp "$JOB" "$OUT/K-outside.json"; shot  # 03
  close_window
}
# T9: a job with only its foundation, saved; the sample assemblies brought in.
foundation_steps() {
  export BUILDOS_SETTINGS="$T/settings-g.txt"; rm -f "$BUILDOS_SETTINGS"
  open_window "$JOB"
  sleep 6; park; keep_map G-saved; shot                                # 01 what comes next over a foundation
  press "Sample assemblies"; sleep 6; park; keep_map G-added; shot     # 02 the count after
  close_window
}
# Contract 490S: a house on a foundation, drawn without a drawing and with no boxes to set (U1 to U5 of demos/saidw.md).
house_steps() {
  export BUILDOS_SETTINGS="$T/settings-h.txt"; rm -f "$BUILDOS_SETTINGS"
  open_window "$JOB"
  sleep 6; park; keep_map H-open
  press "Cabinets"; sleep 5; park; keep_map H-cabinets; shot          # 01 one card, and the level is not the foundation's
  press "Import sample catalog"; sleep 6; park; keep_map H-catalog; shot   # 02 the step pressed: the boxes are listed
  if card_up; then card_away; fi; strip_up; keep_map H-foot         # the tool still in hand: Esc says its own
  sheet_at "Message More"; sleep 3; park; keep_map H-foot-open; shot   # 03 the estimate window's strip, opened
  esc; park; press "Layers"; sleep 3; park; keep_map H-layers; shot               # 04 no drawing, and none asked for
  esc; park
  close_window
}
roof_steps() {
  export BUILDOS_SETTINGS="$T/settings-r.txt"; rm -f "$BUILDOS_SETTINGS"
  open_window "$JOB"
  park; shut_menu; park
  sheet "Clashes"; sleep 4
  strike f 4; view_rest; park; drawn_for 4 4
  keep_map R; shot
  close_window
}
KIT

session_at() {   # $1 name, $2 screen WxH, $3 presses of Larger, $4 the job
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="$4"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png "\$OUT"/m-*.txt "\$OUT"/said.txt
. "$PWD/demos/window.sh"
. "$T/kit.sh"
if [ "$1" = r ]; then roof_steps; elif [ "$1" = n ]; then new_steps; elif [ "$1" = k ]; then edge_steps; elif [ "$1" = g ]; then foundation_steps; elif [ "$1" = h ]; then house_steps; else session_steps ${1^^} $3; fi
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 2400 xvfb-run -a -s "-screen 0 ${2}x24" "$T/session-$1.sh" || true
  cp "$T/map.txt.said" "$OUT/$1/said.txt" 2>/dev/null || true
  [ ! -s "$T/missing.txt" ] || { echo "MISSING ($1):"; head -8 "$T/missing.txt"; }
  if grep -q "panicked" "$T/app.log" 2>/dev/null; then echo "PANIC ($1):"; grep -A3 panicked "$T/app.log" | head; fi
  [ -e "$T/end-$1" ] && echo "END: session $1 reached its end" || echo "END: session $1 did not reach its end"
}

echo "---- session w (2560 by 1440, the window 1600 by 960, the first step)"; session_at w 2560x1440 0 "$T/w/house.json" | tee "$T/w.log"
echo "---- session f (1024 by 768, the fourth step)"; session_at f 1024x768 3 "$T/f/house.json" | tee "$T/f.log"
echo "---- session t (1024 by 768, the third step)"; session_at t 1024x768 2 "$T/t/house.json" | tee "$T/t.log"
echo "---- session s (720 by 520, the first step)"; session_at s 720x520 0 "$T/s/house.json" | tee "$T/s.log"
echo "---- session r (2560 by 1440: the roof sample, two runs crossing above its ridge)"; session_at r 2560x1440 0 "$R" | tee "$T/r.log"
mkdir -p "$T/n/Downloads"; cp demos/plans/made-up-plan.pdf demos/ifc/made-up-house.ifc "$T/n/Downloads/"
echo "---- session n (2500 by 980: a new job, contract 473M)"; session_at n 2500x980 0 "$T/n/Downloads/house.json" | tee "$T/n.log"
# T7's job: four 6 in walls on center lines 32 by 24 ft and the slab they make, on its own level.
E="$T/k/slab.json"; mkdir -p "$T/k"; "$P" new "$E" "A slab (not a real job)" >/dev/null
EL="$(made "$("$P" level "$E" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
EW="$(made "$("$P" type "$E" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"; EF="$(made "$("$P" type "$E" floor "slab 4 in" --thickness "4 in" "${K[@]}")")"
"$P" wall "$E" "$EL" "$EW" --points "0,0 32,0 32,24 0,24" --closed --height "9 ft" "${K[@]}" >/dev/null
"$P" floor "$E" "$EL" "$EF" --walls "${K[@]}" >/dev/null
echo "---- session k (2500 by 980: a slab and its edge, contract 473M)"; session_at k 2500x980 0 "$E" | tee "$T/k.log"
# T9's job: four 8 in foundation walls 4 ft high on a level 4 ft down, and nothing over them.
G="$T/g/foundation.json"; mkdir -p "$T/g"; "$P" new "$G" "A foundation (not a real job)" >/dev/null
GL="$(made "$("$P" level "$G" foundation --elevation "-4 ft" --height "4 ft" "${K[@]}")")"; GW="$(made "$("$P" type "$G" wall "foundation wall, 8 in" --thickness "8 in" "${K[@]}")")"
"$P" wall "$G" "$GL" "$GW" --points "0,0 40,0 40,28 0,28" --closed --height "4 ft" "${K[@]}" >/dev/null
echo "---- session g (2500 by 980: a foundation by itself, call 490)"; session_at g 2500x980 0 "$G" | tee "$T/g.log"
# U1's job: the same foundation, and over it a level with its own four walls; no drawing under either.
H="$T/h/house.json"; mkdir -p "$T/h"; cp "$G" "$H"
HL="$(made "$("$P" level "$H" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"; HW="$(made "$("$P" type "$H" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
"$P" wall "$H" "$HL" "$HW" --points "0,0 40,0 40,28 0,28" --closed --height "9 ft" "${K[@]}" >/dev/null
echo "---- session h (2500 by 980: a house drawn without a drawing, contract 490S)"; session_at h 2500x980 0 "$H" | tee "$T/h.log"
cat "$T/w.log" "$T/f.log" "$T/t.log" "$T/s.log" "$T/r.log" "$T/n.log" "$T/k.log" "$T/g.log" "$T/h.log" > "$OUT/sessions.log"

# What is asserted, line by line of demos/saidw.md (the lines above are the evidence).
python3 -I - "$OUT" <<'PY'
import os, re, sys
from collections import Counter
out = sys.argv[1]
log = open(os.path.join(out, "sessions.log")).read().splitlines()
def got(key):
    for l in log:
        if l.startswith(key + ": "): return l[len(key) + 2:].strip()
    return None
def load(path):
    m = {"win": None, "floats": [], "rect": {}, "types": [], "step": None, "names": [], "texts": []}
    if not os.path.exists(path): return None
    for line in open(path):
        f = line.rstrip("\n").split("\t")
        if f[0] == "window" and f[1] == "model": m["win"] = tuple(float(v) for v in f[2:6])
        elif f[0] == "float": m["floats"].append(tuple(float(v) for v in f[2:6]))
        elif f[0] == "rect" and f[1] == "model": m["rect"].setdefault(f[2], tuple(float(v) for v in f[3:7]))
        elif f[0] == "type" and f[1] == "model": m["types"].append((float(f[2]), f[3], tuple(float(v) for v in f[4:8]), f[8] if len(f) > 8 else ""))
        elif f[0] == "lettering": m["step"] = float(f[2])
        elif f[0] == "model" and len(f) >= 4: m["names"].append(f[1])
        elif f[0] == "text" and f[1] == "sheet" and len(f) >= 5: m["texts"].append((f[2], float(f[3]), float(f[4])))
    return m
def holds(b, r):
    return b[0] - 0.5 <= r[0] + r[2] / 2 <= b[0] + b[2] + 0.5 and b[1] - 0.5 <= r[1] + r[3] / 2 <= b[1] + b[3] + 0.5
def inside(b, r, slack=0.5):
    return r[0] >= b[0] - slack and r[1] >= b[1] - slack and r[0] + r[2] <= b[0] + b[2] + slack and r[1] + r[3] <= b[1] + b[3] + slack
def smallest(boxes): return min(boxes, key=lambda b: b[2] * b[3]) if boxes else None
def same(a, b, d=1.0): return a is not None and b is not None and all(abs(a[i] - b[i]) <= d for i in range(4))
def box(b): return "none" if b is None else f"{b[0]:.1f},{b[1]:.1f} {b[2]:.1f}x{b[3]:.1f}"
def over(a, b):
    w = min(a[0] + a[2], b[0] + b[2]) - max(a[0], b[0]); h = min(a[1] + a[3], b[1] + b[3]) - max(a[1], b[1])
    return (w, h) if w > 0.005 and h > 0.005 else None
def dock_of(m):
    for n in ("Move", "Delete", "More tools", "Cabinets and items", "Systems"):
        r = m["rect"].get(n)
        if r:
            f = smallest([f for f in m["floats"] if holds(f, r)])
            if f: return f
    return None
# The strip: its box, and its lines, top down (the lettering at 13 inside the box of "Last message"). "More", which says there is more of it than
# its line, is not a line of the message (contract 473M).
def strip(m):
    if m is None: return None, []
    b = m["rect"].get("Last message")
    if b is None: return None, []
    rows = sorted([t for t in m["types"] if t[0] == 13.0 and inside(b, t[2], 1.0)], key=lambda t: t[2][1])
    return b, [t[3] for t in rows if t[3] != "More"]
def more_of(m): return any(t[3] == "More" and inside(m["rect"]["Last message"], t[2], 1.0) for t in m["types"]) if m and "Last message" in m["rect"] else False
# The rule of the strip, in Python: lines of 78 letters at most, broken between words; four at most, a fifth and more is "More in Activity
# log." in place of the fourth.
def broken(said, per=78, most=4):
    lines, now = [], ""
    for w in said.split():
        g = len(w) if not now else len(now) + 1 + len(w)
        if g > per and now: lines.append(now); now = ""
        now = w if not now else now + " " + w
    if now: lines.append(now)
    return lines if len(lines) <= most else lines[:most - 1] + ["More in Activity log."]
# The one line of a message (contract 473M point 3, `said_split`): as many whole sentences of its first line as 78 letters hold; a first sentence
# longer than that is whole, and goes on to a second line.
def one_line(said, per=78):
    first = said.split(" | ")[0]
    parts, start = [], 0
    for k in re.finditer(r"(?<!\b[A-Z])[.!?] (?=[A-Z\"\u201c])", first):
        parts.append(first[start:k.start() + 1]); start = k.end()
    parts.append(first[start:])
    head = parts[0]
    for p in parts[1:]:
        if len(head) + 1 + len(p) > per: break
        head += " " + p
    return head
lines = []
def line(name, what, ok, seen): lines.append((name, ok)); print(f"LINE {name} {'PASS' if ok else 'FAIL'}: {what}: {seen}")
A = ["No run is started yet, so the boxes typed were not set."]
B = ["Added the item \"Base cabinet\"."]
LONG = "Base cabinet with two drawers over one door, soft maple, for the west island end"
seen_lines = []
heights = []
for S, s, size, step_row in (("W", "w", "1600 960", "0 1.00 0"), ("F", "f", "1024 696", "3 1.50 3"), ("T", "t", "1024 696", "2 1.30 2"), ("S", "s", "720 520", "0 1.00 0")):
    line(f"{s}0", f"the window is {size}, the lettering {step_row}", got(f"{S} WINDOW") == size and got(f"{S} ROW") == step_row, f"window {got(S + ' WINDOW')}; row {got(S + ' ROW')}")
    m1, mA, mB = (load(os.path.join(out, s, f"m-{S}-{n}.txt")) for n in ("one", "A", "B"))
    (b1, l1), (bA, lA), (bB, lB) = strip(m1), strip(mA), strip(mB)
    seen_lines += lA + lB
    line(f"{s}-S1", "message A: the strip's one line is the hand figure, letter for letter, and says there is more", lA == A and more_of(mA), (" | ".join(lA) or "no strip") + (" [More]" if more_of(mA) else ""))
    line(f"{s}-S2", "message B: one line, the hand figure, and says there is more", lB == B and more_of(mB), (" | ".join(lB) or "no strip") + (" [More]" if more_of(mB) else ""))
    k = (m1 or mA or mB or {}).get("step") or 1.0
    # The strip's height (S4, call 296): 28, 58 and 74 units with one, three and four lines (10 and 16 a line, never under 28), each to within
    # one dot of the window (1/step units).
    if b1 and bA and bB:
        hs = (b1[3] / k, bA[3] / k, bB[3] / k)
        heights.append(f"{s}: {hs[0]:.1f}, A {hs[1]:.1f}, B {hs[2]:.1f} units (step x{k:.2f})")
        ok = len(l1) == 1 and len(lA) == 1 and len(lB) == 1 and all(abs(h - w) <= 1.0 / k + 1e-6 for h, w in zip(hs, (28.0, 28.0, 28.0)))
        line(f"{s}-S4h", "the strip 28 units high whatever was said, one line, to within one dot", ok,
             f"{hs[0]:.2f}, {hs[1]:.2f}, {hs[2]:.2f} units (one dot {1.0 / k:.2f}); lines {len(l1)}, {len(lA)}, {len(lB)}")
    else:
        line(f"{s}-S4h", "the strip 28 units high whatever was said, one line, to within one dot", False, f"strip boxes: one {box(b1)}, A {box(bA)}, B {box(bB)}")
    # S4: with B standing, the strip is whole inside the window and overlaps no other glass; the dock and the Getting started line are where they
    # were with one line standing. The same with A standing (the Cabinets card over the dock).
    for tag, m, b in (("A", mA, bA), ("B", mB, bB)):
        if m is None or b is None or m["win"] is None:
            line(f"{s}-S4{tag}", f"with {tag} standing: the strip whole in the window, over no other glass", False, f"strip {box(b)}"); continue
        mine = [f for f in m["floats"] if same(f, b, 1.5)]
        others = [f for f in m["floats"] if not same(f, b, 1.5)]
        bad = [f"{box(f)} by {o[0]:.0f}x{o[1]:.0f}" for f in others for o in [over(f, b)] if o]
        line(f"{s}-S4{tag}", f"with {tag} standing: the strip whole in the window, over no other glass", inside(m["win"], b) and not bad,
             f"strip {box(b)} in window {box(m['win'])}; glass over it: {'; '.join(bad) or 'none'}")
    if m1 and mB:
        d1, dB = dock_of(m1), dock_of(mB)
        n1, nB = m1["rect"].get("Getting started"), mB["rect"].get("Getting started")
        # To within one dot of the window (call 296: at x1.30 the dock's row moves one dot as the strip's height changes, before this piece too).
        ok = d1 is not None and same(d1, dB, 1.0) and (n1 is None and nB is None or same(n1, nB, 1.0))
        line(f"{s}-S4d", "with B standing, the dock and the Getting started line where they were with one line, to within one dot", ok, f"dock {box(d1)} then {box(dB)}; Getting started {box(n1)} then {box(nB)}")
    else:
        line(f"{s}-S4d", "with B standing, the dock and the Getting started line where they were with one line, to within one dot", False, "a map is missing")

# S3: message C, on the bench: the tool chest stands open there, and what was just said is read all the same (call 472 point 3, contract 472S;
# before it the strip stood aside for the open list, call 268): the strip holds C by the rule above, whole in the window and over no other glass;
# Activity log holds C whole, as map.txt.said has it (from "On the bench: Vanity, 36 in" to its last sentence).
said = open(os.path.join(out, "w", "said.txt")).read().splitlines() if os.path.exists(os.path.join(out, "w", "said.txt")) else []
c = [l for l in said if l.startswith("On the bench: Vanity, 36 in")]
mC = load(os.path.join(out, "w", "m-W-C.txt"))
bC, lC = strip(mC)
on_bench = mC is not None and "Back to the house" in mC["rect"]
whole_c = bool(c) and c[-1].endswith("Back to the house, or Esc, goes back to where you were.") and "Nothing of the house is drawn here." in c[-1]
under = [box(f) for f in (mC or {}).get("floats", []) if bC and not same(f, bC, 1.5) and over(f, bC)]
line("w-S3", "message C on the bench: the strip holds it, whole in the window, over no other glass; Activity log holds C whole",
     on_bench and whole_c and bC is not None and lC == broken(one_line(c[-1])) and inside(mC["win"], bC) and not under,
     f"on the bench: {on_bench}; strip {box(bC) if bC else 'none'}: {' | '.join(lC)}; glass over it: {'; '.join(under) or 'none'}; said: {c[-1] if c else 'not said'}")
# S5: a name of 80 letters: the fourth line is where the rest is; Activity log holds the whole message.
mL = load(os.path.join(out, "w", "m-W-L.txt"))
bL, lL = strip(mL)
seen_lines += lL
whole = [l for l in said if l.startswith(f"Added the item \"{LONG}\"")]
line("w-S5", "a name of 80 letters: its sentence whole on two lines, the strip 42 units high, and it says there is more", len(lL) == 2 and more_of(mL) and whole and lL == broken(one_line(whole[-1])) and abs(bL[3] / (mL["step"] or 1.0) - 42.0) <= 1.01,
     f"{len(lL)} lines, {box(bL)}: {' | '.join(lL) or 'no strip'}; said: {len(whole[-1]) if whole else 'not'} letters")
mM = load(os.path.join(out, "w", "m-W-M.txt"))
texts = [t[3] for t in mM["types"]] if mM else []
held = bool(whole) and (whole[-1] in texts or whole[-1] in " ".join(texts))
line("w-S5m", "Activity log, opened, holds the whole message", held, f"{'held whole' if held else 'not whole'} ({len(texts)} pieces of lettering on the window)")
# S6: nothing on the strip ends in dots.
dots = [l for l in seen_lines if l.endswith("...") or l.endswith("…")]
line("S6", "no line of the strip ends in dots", not dots, f"{len(seen_lines)} lines read; " + ("; ".join(dots) or "none in dots"))

# S7 (call 296): the whole house, Clashes on: the Clashes tab has five rows, by pair 2, 1, 1, 1 (eleven until call 531 left the sample the
# clashes it means to show; call 535 brought this table to it); every mark that stands reads the pair of its row and nothing else (no comma,
# no room). Since call 490 marks that fall on one another are one mark with a count, so what is counted is what a person is shown: the marks
# stand for all five clashes from far and from near, three marks from far and four from near (demos/saidw.md).
KINDS = ["duct", "pipe", "conduit", "cable", "equipment", "fixture", "furnishing", "wall", "floor", "door", "window", "footing", "beam", "post", "pad footing", "roof plane", "fitting"]
PLURAL = ["ducts", "pipes", "conduits", "cables", "pieces of equipment", "fixtures", "furnishings", "walls", "floors", "doors", "windows", "footings", "beams", "posts", "pad footings", "roof planes", "fittings"]
pair_re = re.compile(r"^(two (" + "|".join(PLURAL) + r")|(" + "|".join(KINDS) + r") and (" + "|".join(KINDS) + r"))$")
def marks(m):
    out = []
    for n in (m or {}).get("names", []):
        if not n.startswith("Tag clash "): continue
        out.append(re.sub(r" #\d+$", "", n[len("Tag clash "):]))
    return out
WANT = Counter({"duct and pipe": 2, "fixture and pipe": 1, "two pipes": 1, "pipe and cable": 1})
mK = load(os.path.join(out, "w", "m-W-K.txt"))
ts = (mK or {}).get("texts", [])
top = min((t[2] for t in ts if t[0] == "Hard clashes"), default=None)
end = min((t[2] for t in ts if t[0].startswith("Within tolerance") and top is not None and t[2] > top), default=1e9)
rows = Counter(t[0] for t in ts if top is not None and top < t[2] < end and pair_re.match(t[0]))
line("w-S7", "the Clashes tab has five rows, by pair 2, 1, 1, 1 as the table", rows == WANT, f"{sum(rows.values())} rows: " + "; ".join(f"{k} {v}" for k, v in sorted(rows.items())))
def counts(m): return [int(c.group(1)) for c in (re.match(r"^Tag clashes (\d+)( #\d+)?$", n) for n in (m or {}).get("names", [])) if c]
for tag, least, stand, where in (("K", 5, 3, "far"), ("Kn", 5, 4, "near")):
    m = load(os.path.join(out, "w", f"m-W-{tag}.txt"))
    ms, many = marks(m), counts(m)
    shown = len(ms) + sum(many)
    bad = [w for w in ms if not pair_re.match(w) or w not in rows]
    over = [w for w, n in Counter(ms).items() if n > rows.get(w, 0)]
    line(f"w-S7{where}", f"from {where}: {stand} marks stand, for all {least} clashes, each mark of one its row's pair and nothing else", shown == least and len(ms) + len(many) == stand and not bad and not over,
         f"{len(ms) + len(many)} marks for {shown} clashes: {'; '.join(ms + [str(n) + ' clashes' for n in many]) or 'none'}; not a row's pair: {'; '.join(bad) or 'none'}; more than the rows: {'; '.join(over) or 'none'}")
# S8: the roof sample, two runs crossing above the ridge where no room is: the mark is the pair alone.
mR = load(os.path.join(out, "r", "m-R.txt"))
ms = marks(mR)
line("r-S8", "the roof sample's clash, where no room is: the mark is the pair alone (\"duct and pipe\")", ms == ["duct and pipe"], "; ".join(ms) or "no marks")
print("HEIGHTS: " + " || ".join(heights))
# T1 to T8 (contract 473M): the new job.
def N(name): return load(os.path.join(out, "n", f"m-{name}.txt"))
def names(m): return set((m or {}).get("names", [])) | set((m or {}).get("rect", {}))
def sheet_words(m): return [t[0] for t in (m or {}).get("texts", [])]
def card(m):
    """The words on the card of messages, top down: the smallest glass that holds the mark that puts it away."""
    if not m or "Put the message away" not in m["rect"]: return []
    box_ = smallest([f for f in m["floats"] if holds(f, m["rect"]["Put the message away"])])
    return [t[3] for t in sorted(m["types"], key=lambda t: t[2][1]) if box_ and inside(box_, t[2], 1.0) and t[3] != "\u00d7"]
def shown(m): return card(m) or strip(m)[1]
told = open(os.path.join(out, "n", "said.txt")).read().splitlines() if os.path.exists(os.path.join(out, "n", "said.txt")) else []
a, b = N("N-tool"), N("N-tool-gone")
line("n-T1a", "what a tool in hand said is taken down when another is taken in its place", A[0] in shown(a) and b is not None and A[0] not in shown(b), f"in hand: {shown(a)[:1]}; put away: {shown(b) or 'nothing'}")
a, b = N("N-view"), N("N-view-gone")
line("n-T1b", "\"The whole job, in view.\" goes when the view moves", "The whole job, in view." in shown(a) and b is not None and not shown(b), f"at rest: {shown(a)[:1]}; moved: {shown(b) or 'nothing'}")
a, b = N("N-first"), N("N-second")
line("n-T2", "one card at a time; the newer takes the older's place and says one came before it", len(card(a)) >= 1 and card(b)[:1] == ["Can't give an assembly: nothing is selected."] and "1 earlier" in card(b) and card(a)[0] not in card(b), f"first: {card(a)}; second: {card(b)}")
m = N("N-log"); ts_ = [t[3] for t in (m or {}).get("types", [])]
line("n-T2l", "the count opens the Activity log, which has both", any(t.startswith("Can't turn it") for t in ts_) and any(t.startswith("Can't give an assembly") for t in ts_), "; ".join(t for t in ts_ if t.startswith("Can't"))[:200] or "neither")
m = N("N-more")
line("n-T3", "the card is one line; More opens the rest and says Less", b is not None and "More" in card(b) and "Click a wall, a floor, a room, a roof plane, a door or a window first." not in " ".join(card(b)) and "Click a wall" in " ".join(card(m)) and "Less" in card(m), f"{card(b)} then {card(m)}")
long_ = [one_line(t) for t in told if len(one_line(t)) > 78]
line("n-T3l", "every message of the session has a line of 78 letters or fewer", len(told) > 6 and not long_, f"{len(told)} messages; longer: {long_ or 'none'}")
sides = [t for t in told if re.search(r"on the (left|right)\b", t)]
new = N("N-new")
gs = new["rect"].get("Getting started") if new else None
line("n-T4", "no message says left or right of a thing; the new job's \"Next, at the top left\" is there", bool(told) and not sides and "at the top left" in told[0] and gs is not None and gs[0] < 100 and gs[1] < 140, f"{sides or 'none'}; Getting started at {box(gs)}")
f_ = [t for t in told if "house items.csv" in t]
line("n-T5", "a file written says its name and where, on its line", bool(f_) and one_line(f_[-1]) == "house items.csv written to Downloads." and "house items.csv written to Downloads." in shown(N("N-file")), (f_ or ["not said"])[-1][:160])
g = [t for t in told if t.startswith("Scale set")]
line("n-T6", "a scale is said as the drawing says it", bool(g) and one_line(g[-1]) == "Scale set: 1/4\" = 1'-0\"." and shown(N("N-scale"))[:1] == [one_line(g[-1])], (g or ["not said"])[-1][:160])
line("n-T6r", "\"no price\" says its reason once", not any("(no price entered)" in t for t in told), "never said twice")
# T8: each step's control, by the words of the step; what may stand in its place as the job grows.
CONTROL = [("Add level", ["Add level"]), ("Import a drawing", ["Drawing", "Set scale"]), ("Set the drawing", ["Set scale"]), ("Draw the walls", ["Wall"]), ("Add doors", ["Door", "Window"]), ("Add the floor", ["Floor", "Room"]), ("Add the roof", ["Roof"]), ("Run the ducts", ["Duct"]), ("Price it", ["Sample assemblies", "Assembly", "Not priced"]), ("Clear the VIF", ["VIF list"])]
for S, which in (("E", "an empty job"), ("D", "a first job")):
    try: steps = open(os.path.join(out, "n", f"{S}-steps.txt")).read().splitlines()
    except OSError: steps = []
    bad = []
    for i, what in enumerate(steps, 1):
        m = N(f"{S}-{i}"); want = next((c for w, c in CONTROL if what.startswith(w)), [])
        if not (names(m) | set(sheet_words(m))) & set(want): bad.append(f"{what}: none of {want}")
    line(f"n-T8{S}", f"{which}: each of the nine steps, pressed, brings the control it names into view", len(steps) == 9 and not bad, f"{len(steps)} steps; " + ("; ".join(bad) or "all in view"))
line("n-T8n", "the control stands beside Next by its own word, and pressing it brings Add level into view", new is not None and "Next step: Add level" in names(new) and "Add level" not in new["rect"] and "Add level" in names(N("N-next")), "it does" if new and "Next step: Add level" in names(new) else "no such control")
# T7: 32.5 by 24.5 ft is 796.25 SF to the outside face; 32 by 24 ft is 768 SF to the center lines.
import json
def slab(name):
    try: e = next(x for x in json.load(open(os.path.join(out, "k", name)))["data"] if "plan_area" in x["attributes"].get("pl::measure", {}) and x["attributes"].get("pl::class") == "Floor")
    except (OSError, StopIteration): return None
    return round(e["attributes"]["pl::measure"]["plan_area"]["value"], 2)
k0, k1, k2 = (load(os.path.join(out, "k", f"m-{n}.txt")) for n in ("K-picked", "K-center", "K-outside"))
line("n-T7", "a slab's panel has Outside face and Centerline; each, pressed, moves its edge", k0 is not None and {"Outside face", "Centerline"} <= names(k1) and slab("K-center.json") == 768.0 and slab("K-outside.json") == 796.25, f"center lines {slab('K-center.json')} SF by hand 768; outside face {slab('K-outside.json')} SF by hand 796.25")
# T9: the level and the drawing (walls are drawn without one) are 2 of the 9, before and after.
def next_line(name):
    m = load(os.path.join(out, "g", f"m-{name}.txt"))
    return next((t[3] for t in (m or {}).get("types", []) if t[3].startswith("Next:")), None)
g0, g1 = next_line("G-saved"), next_line("G-added")
line("n-T9", "a foundation by itself is told to draw the walls, and the count stands when assemblies are brought in", g0 == g1 == "Next: Draw the walls \u00b7 2 of 9", f"saved: {g0}; after: {g1}")
# U1 to U6 (contract 490S).
def cards(m):
    """The cards standing over the foot: the list of boxes or what is missing, the tool's own, the message's."""
    lettered = [t[3] for t in (m or {}).get("types", [])]
    return [w for w, up in (("Cabinets card", "Cabinets card" in names(m)), ("the tool's card", "Countertop" in lettered), ("the message", "Put the message away" in names(m))) if up]
for S, s in (("W", "w"), ("F", "f"), ("T", "t"), ("S", "s")):
    m = load(os.path.join(out, s, f"m-{S}-A0.txt"))
    line(f"{s}-U1", "Cabinets with no boxes in the job: one card, with the step that mends it, and what was said in the strip", cards(m) == ["Cabinets card"] and "Import sample catalog" in names(m) and strip(m)[1] == A, f"{cards(m)}; strip {strip(m)[1] or 'none'}")
def pressed(name):
    """The names of what can be pressed in the estimate window (the map's own rows for it)."""
    path = os.path.join(out, "h", f"m-H-{name}.txt")
    return {l.split("\t")[1] for l in open(path) if l.startswith("sheet\t")} if os.path.exists(path) else set()
def H(name): return load(os.path.join(out, "h", f"m-H-{name}.txt"))
def level(name):
    try: return next(l.rstrip("\n").split("\t")[2] for l in open(os.path.join(out, "h", f"m-H-{name}.txt")) if l.startswith("state\tLevel\t"))
    except (OSError, StopIteration): return None
line("h-U1", "Cabinets taken from All levels: one card, on the ground and not on the foundation", level("open") == "all" and level("cabinets") == "ground" and cards(H("cabinets")) == ["Cabinets card"], f"level {level('open')}, then {level('cabinets')}; {cards(H('cabinets'))}")
c_ = [t[3] for t in (H("catalog") or {}).get("types", [])]
line("h-U2", "the step pressed brings the boxes in, and the tool's card is back", "Boxes" in c_ and "Countertop" in c_, f"Boxes {'Boxes' in c_}, Countertop {'Countertop' in c_}")
said_h = open(os.path.join(out, "h", "said.txt")).read().splitlines() if os.path.exists(os.path.join(out, "h", "said.txt")) else []
cat = next((t for t in said_h if t.startswith("Imported") and "sample items" in t), "")
rest_ = cat[len(one_line(cat)):].strip(" |")
shut, opened = " ".join(sheet_words(H("foot"))), " ".join(sheet_words(H("foot-open")))
# The rest stands under the line, not beside it: its middle is lower.
at_ = {t[0]: t[2] for t in (H("foot-open") or {}).get("texts", [])}
under_ = one_line(cat) in at_ and rest_ in at_ and at_[rest_] >= at_[one_line(cat)] + 12
line("h-U3", "the estimate window's strip says a message's line and has More beside it; pressed, the rest is there", bool(rest_) and "Message More" in pressed("foot") and one_line(cat) in shut and rest_ not in shut and rest_ in opened and "Message Less" in pressed("foot-open") and under_, f"{one_line(cat) or 'not said'}; More {'Message More' in pressed('foot')}; the rest {'read' if rest_ and rest_ in opened else 'not read'}{' under it' if under_ else ', not under it'}")
line("h-U4", "every message drawn is on the map: the strip under its own name, its words in what was said", "Last message" in (H("foot") or {}).get("rect", {}) and strip(H("foot"))[1] == broken(one_line(cat)), f"{strip(H('foot'))[1] or 'no strip'}")
v_ = [t[3] for t in (H("layers") or {}).get("types", [])]
line("h-U5", "a house built without a drawing is not asked for one", "No drawing under this level." in v_ and not any("Import one" in t for t in v_), "; ".join(t for t in v_ if "rawing" in t) or "nothing of a drawing")
for s in "wftsrnkgh":
    if f"END: session {s} reached its end" not in log: line(f"{s}-end", f"session {s} reached its end", False, "it did not")
red = [n for n, ok in lines if not ok]
print(f"lines: {len(lines)}, red: {', '.join(red) or 'none'}")
sys.exit(1 if red else 0)
PY
echo "PASS: what was said is never cut and a clash says what meets what (demos/saidw.md, every line)"
