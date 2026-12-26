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
  typed "B18"; sleep 2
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
if [ "$1" = r ]; then roof_steps; else session_steps ${1^^} $3; fi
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
cat "$T/w.log" "$T/f.log" "$T/t.log" "$T/s.log" "$T/r.log" > "$OUT/sessions.log"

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
# The strip: its box, and its lines, top down (the lettering at 13 inside the box of "Last message").
def strip(m):
    if m is None: return None, []
    b = m["rect"].get("Last message")
    if b is None: return None, []
    rows = sorted([t for t in m["types"] if t[0] == 13.0 and inside(b, t[2], 1.0)], key=lambda t: t[2][1])
    return b, [t[3] for t in rows]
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
lines = []
def line(name, what, ok, seen): lines.append((name, ok)); print(f"LINE {name} {'PASS' if ok else 'FAIL'}: {what}: {seen}")
A = ["No run is started yet, so the boxes typed were not set. Click the wall's face",
     "where the run starts, on the room's side, then type the boxes, like B18 SB36",
     "B24."]
B = ["Added the item \"Base cabinet\": its sizes are Assumed, as typed, until they are",
     "checked against its spec sheet. Its trade is not said yet: pick it under",
     "Trade, on the right. It is under Items, on the left: click it there, then",
     "click where one stands."]
REST = "More in Activity log."
LONG = "Base cabinet with two drawers over one door, soft maple, for the west island end"
seen_lines = []
heights = []
for S, s, size, step_row in (("W", "w", "1600 960", "0 1.00 0"), ("F", "f", "1024 696", "3 1.50 3"), ("T", "t", "1024 696", "2 1.30 2"), ("S", "s", "720 520", "0 1.00 0")):
    line(f"{s}0", f"the window is {size}, the lettering {step_row}", got(f"{S} WINDOW") == size and got(f"{S} ROW") == step_row, f"window {got(S + ' WINDOW')}; row {got(S + ' ROW')}")
    m1, mA, mB = (load(os.path.join(out, s, f"m-{S}-{n}.txt")) for n in ("one", "A", "B"))
    (b1, l1), (bA, lA), (bB, lB) = strip(m1), strip(mA), strip(mB)
    seen_lines += lA + lB
    line(f"{s}-S1", "message A: the strip's lines are the three of the hand figures, letter for letter", lA == A, " | ".join(lA) or "no strip")
    line(f"{s}-S2", "message B: four lines as the hand figures; the last is \"click where one stands.\"", lB == B, " | ".join(lB) or "no strip")
    k = (m1 or mA or mB or {}).get("step") or 1.0
    # The strip's height (S4, call 296): 28, 58 and 74 units with one, three and four lines (10 and 16 a line, never under 28), each to within
    # one dot of the window (1/step units).
    if b1 and bA and bB:
        hs = (b1[3] / k, bA[3] / k, bB[3] / k)
        heights.append(f"{s}: one line {hs[0]:.1f}, three {hs[1]:.1f}, four {hs[2]:.1f} units (step x{k:.2f})")
        ok = len(l1) == 1 and len(lA) == 3 and len(lB) == 4 and all(abs(h - w) <= 1.0 / k + 1e-6 for h, w in zip(hs, (28.0, 58.0, 74.0)))
        line(f"{s}-S4h", "the strip 28, 58 and 74 units high with one, three and four lines, each to within one dot", ok,
             f"{hs[0]:.2f}, {hs[1]:.2f}, {hs[2]:.2f} units (one dot {1.0 / k:.2f}); lines {len(l1)}, {len(lA)}, {len(lB)}")
    else:
        line(f"{s}-S4h", "the strip 28, 58 and 74 units high with one, three and four lines, each to within one dot", False, f"strip boxes: one {box(b1)}, A {box(bA)}, B {box(bB)}")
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
     on_bench and whole_c and bC is not None and lC == broken(c[-1]) and inside(mC["win"], bC) and not under,
     f"on the bench: {on_bench}; strip {box(bC) if bC else 'none'}: {' | '.join(lC)}; glass over it: {'; '.join(under) or 'none'}; said: {c[-1] if c else 'not said'}")
# S5: a name of 80 letters: the fourth line is where the rest is; Activity log holds the whole message.
bL, lL = strip(load(os.path.join(out, "w", "m-W-L.txt")))
seen_lines += lL
whole = [l for l in said if l.startswith(f"Added the item \"{LONG}\"")]
line("w-S5", "a name of 80 letters: four lines, the fourth \"More in Activity log.\"", len(lL) == 4 and lL[-1] == REST and whole and lL == broken(whole[-1]),
     f"{len(lL)} lines: {' | '.join(lL) or 'no strip'}; said: {len(whole[-1]) if whole else 'not'} letters")
mM = load(os.path.join(out, "w", "m-W-M.txt"))
texts = [t[3] for t in mM["types"]] if mM else []
held = bool(whole) and (whole[-1] in texts or whole[-1] in " ".join(texts))
line("w-S5m", "Activity log, opened, holds the whole message", held, f"{'held whole' if held else 'not whole'} ({len(texts)} pieces of lettering on the window)")
# S6: nothing on the strip ends in dots.
dots = [l for l in seen_lines if l.endswith("...") or l.endswith("…")]
line("S6", "no line of the strip ends in dots", not dots, f"{len(seen_lines)} lines read; " + ("; ".join(dots) or "none in dots"))

# S7 (call 296): the whole house, Clashes on: the Clashes tab has eleven rows, by pair 2, 3, 3, 2, 1; every mark that stands reads the pair of
# its row and nothing else (no comma, no room). Since call 490 marks that fall on one another are one mark with a count, so what is counted is
# what a person is shown: the marks stand for at least five clashes from far and seven from near, and are three marks from each (demos/saidw.md).
KINDS = ["duct", "pipe", "conduit", "cable", "equipment", "fixture", "furnishing", "wall", "floor", "door", "window", "footing", "beam", "post", "pad footing", "roof plane", "fitting"]
PLURAL = ["ducts", "pipes", "conduits", "cables", "pieces of equipment", "fixtures", "furnishings", "walls", "floors", "doors", "windows", "footings", "beams", "posts", "pad footings", "roof planes", "fittings"]
pair_re = re.compile(r"^(two (" + "|".join(PLURAL) + r")|(" + "|".join(KINDS) + r") and (" + "|".join(KINDS) + r"))$")
def marks(m):
    out = []
    for n in (m or {}).get("names", []):
        if not n.startswith("Tag clash "): continue
        out.append(re.sub(r" #\d+$", "", n[len("Tag clash "):]))
    return out
WANT = Counter({"duct and pipe": 2, "fixture and pipe": 3, "equipment and pipe": 3, "two pipes": 2, "pipe and cable": 1})
mK = load(os.path.join(out, "w", "m-W-K.txt"))
ts = (mK or {}).get("texts", [])
top = min((t[2] for t in ts if t[0] == "Hard clashes"), default=None)
end = min((t[2] for t in ts if t[0].startswith("Within tolerance") and top is not None and t[2] > top), default=1e9)
rows = Counter(t[0] for t in ts if top is not None and top < t[2] < end and pair_re.match(t[0]))
line("w-S7", "the Clashes tab has eleven rows, by pair 2, 3, 3, 2, 1 as the table", rows == WANT, f"{sum(rows.values())} rows: " + "; ".join(f"{k} {v}" for k, v in sorted(rows.items())))
def counts(m): return [int(c.group(1)) for c in (re.match(r"^Tag clashes (\d+)( #\d+)?$", n) for n in (m or {}).get("names", [])) if c]
for tag, least, stand, where in (("K", 5, 3, "far"), ("Kn", 7, 3, "near")):
    m = load(os.path.join(out, "w", f"m-W-{tag}.txt"))
    ms, many = marks(m), counts(m)
    shown = len(ms) + sum(many)
    bad = [w for w in ms if not pair_re.match(w) or w not in rows]
    over = [w for w, n in Counter(ms).items() if n > rows.get(w, 0)]
    line(f"w-S7{where}", f"from {where}: {stand} marks stand, for at least {least} clashes, each mark of one its row's pair and nothing else", shown >= least and len(ms) + len(many) == stand and not bad and not over,
         f"{len(ms) + len(many)} marks for {shown} clashes: {'; '.join(ms + [str(n) + ' clashes' for n in many]) or 'none'}; not a row's pair: {'; '.join(bad) or 'none'}; more than the rows: {'; '.join(over) or 'none'}")
# S8: the roof sample, two runs crossing above the ridge where no room is: the mark is the pair alone.
mR = load(os.path.join(out, "r", "m-R.txt"))
ms = marks(mR)
line("r-S8", "the roof sample's clash, where no room is: the mark is the pair alone (\"duct and pipe\")", ms == ["duct and pipe"], "; ".join(ms) or "no marks")
print("HEIGHTS: " + " || ".join(heights))
for s in "wftsr":
    if f"END: session {s} reached its end" not in log: line(f"{s}-end", f"session {s} reached its end", False, "it did not")
red = [n for n, ok in lines if not ok]
print(f"lines: {len(lines)}, red: {', '.join(red) or 'none'}")
sys.exit(1 if red else 0)
PY
echo "PASS: what was said is never cut and a clash says what meets what (demos/saidw.md, every line)"
