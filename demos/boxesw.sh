#!/usr/bin/env bash
# Boxes typed by hand before a run is started (DECISIONS.md call 305; demos/boxesw.md has the steps and what has to be so).
# Run from the root through tools/window-run.sh:  [BUILDOS_BIN=<folder>] demos/boxesw.sh [pictures]
#
# It drives the real program with a real pointer and keyboard on a virtual display. The job is made up (no real job data).
# Every line of the check is printed; the script fails at its end if any is red.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/boxesw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/boxesw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/boxes}"; mkdir -p "$OUT"; rm -f "$OUT"/*.png
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up survey")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
A="No run is started yet, so the boxes typed were not set. Click the wall's face where the run starts, on the room's side, then type the boxes, like B18 SB36 B24."

echo "== The room: 14 ft by 10 ft, walls 6 in, a Kitchen; nothing priced =="
J="$T/room.json"
"$P" new "$J" "A room (not a real job)" >/dev/null
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
"$P" wall "$J" "$S" "$WT" --points "0,0 14,0 14,10 0,10" --closed --height "9 ft" "${K[@]}" >/dev/null
"$P" room "$J" "$S" "Kitchen" --at "7,5" "${K[@]}" >/dev/null
"$P" import assemblies "$J" starter >/dev/null
"$P" import items "$J" starter >/dev/null
"$P" check "$J" >/dev/null
"$P" estimate "$J" > "$T/before.txt"

echo
echo "== The session: the south wall picked, Cabinets taken, S B 3 6 struck as a hand strikes them, Enter =="
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
keep() { sleep 3; cp "\$T/map.txt" "\$T/map-\$1.txt"; cp "\$T/map.txt.said" "\$T/said-\$1.txt" 2>/dev/null || : > "\$T/said-\$1.txt"; }
open_window "$J"
on "Plan"; sleep 8; park
at 7 0; sleep 4; park                    # the south wall, 7 ft along it: selected
keep 1; shot                             # 01 the wall picked
on "Cabinets"; sleep 10; park
keep 2; plan_line > "\$T/plan-2.txt"
xdotool keydown S; drawn_for 2 1; xdotool keyup S; drawn_for 3 2   # S held as a finger holds a key: down across two frames (a tap inside one slow frame is never seen held, and would not walk the view on any program)
strike B 2; strike 3 2; strike 6 2               # a hand: one key, three frames and two seconds, the next
keep 3; plan_line > "\$T/plan-3.txt"; shot      # 02 what a hand typing SB36 is told
strike Return 3
keep 4; shot                             # 03 after Enter
esc; esc; park
strike F2 3; sleep 8
keep 5
close_window
SESSION
chmod +x "$T/session.sh"
rm -f "$T/missing.txt"
timeout 900 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
for n in 1 2 3 4 5; do [ -e "$T/map-$n.txt" ] || { echo "FAIL: the session did not reach step $n"; exit 1; }; done
"$P" estimate "$J" > "$T/after.txt"

echo
echo "== What has to be so (demos/boxesw.md) =="
red=""
line() { if [ "$3" = yes ]; then echo "LINE $1 PASS: $2: $4"; else echo "LINE $1 FAIL: $2: $4"; red="$red $1"; fi; }
sel="$(awk -F'\t' '$1=="selected" {print $2}' "$T/map-1.txt")"
line B0 "the south wall is selected before the tool is taken" "$([ -n "$sel" ] && echo yes || echo no)" "${sel:-nothing selected}"
new3="$(tail -n +"$(( $(wc -l < "$T/said-2.txt") + 1 ))" "$T/said-3.txt")"
n3="$(grep -cF -- "$A" <<<"$new3" || true)"
line B1 "S, B, 3, 6 struck by hand: the cabinet line is said, once" "$([ "$n3" = 1 ] && echo yes || echo no)" "said $n3 time(s); said since the tool was taken: $(tr '\n' '|' <<<"$new3" | cut -c1-300)"
fields="$(grep -c "Allowance for" "$T/map-3.txt" || true)"
line B2 "no value is open to be typed after the four keys (nothing on the map reads Allowance for)" "$([ "$fields" = 0 ] && echo yes || echo no)" "$fields row(s): $(grep "Allowance for" "$T/map-3.txt" | head -2 | tr '\t\n' ' |' | cut -c1-200)"
bad="$(grep -icE "allowance|A number typed now is not another tool" "$T/said-5.txt" || true)"
line B3 "nothing said holds an allowance or the tool-key line" "$([ "$bad" = 0 ] && echo yes || echo no)" "$bad line(s): $(grep -iE "allowance|A number typed now" "$T/said-5.txt" | head -3 | tr '\n' '|' | cut -c1-300)"
last4="$(tail -1 "$T/said-4.txt")"; all4="$(grep -cF -- "$A" "$T/said-4.txt" || true)"
line B4 "after Enter the cabinet line still stands, said once in all" "$([ "$last4" = "$A" ] && [ "$all4" = 1 ] && echo yes || echo no)" "said $all4 time(s); last: $(cut -c1-160 <<<"$last4")"
same=no; cmp -s "$T/before.txt" "$T/after.txt" && "$P" check "$J" >/dev/null && same=yes
line B5 "the saved job's estimate is the estimate of before, and the job checks" "$same" "$(diff "$T/before.txt" "$T/after.txt" | head -4 | tr '\n' '|' | cut -c1-300)"
p2="$(cat "$T/plan-2.txt")"; p3="$(cat "$T/plan-3.txt")"
line B6 "the plan lies where it lay before the keys" "$([ -n "$p2" ] && [ "$p2" = "$p3" ] && echo yes || echo no)" "before: ${p2:-not on the map}; after: ${p3:-not on the map}"
# (Contract 472S: what was said, and the stacked panels at the foot, leave the picked wall in view.)
# (Call 524: a tool that draws lets go of what was picked, 490S. The work is the house on the plan, 14 by 10 ft: what was said lies off it,
# and nothing is picked under the tool.)
for n in 3 4; do
  python3 demos/onscreen.py "$T/map-$n.txt" --off-plan 0 0 14 10 "No run is started yet" || line B7 "what was said lies off the house on the plan at step $n" no "see above"
  picked="$(awk -F'\t' '$1=="selected" {print $2}' "$T/map-$n.txt")"
  [ -z "$picked" ] || line B7 "nothing is picked under the tool at step $n" no "picked: $picked"
done
ls "$OUT"/*.png >/dev/null 2>&1 || { echo "FAIL: no pictures from this run"; exit 1; }
if [ -n "$red" ]; then echo "FAIL: red:$red"; exit 1; fi
echo "PASS boxesw"
