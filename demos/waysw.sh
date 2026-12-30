#!/usr/bin/env bash
# The way on the map (call 242, point 3; demos/waysw.md; contract 240B1, before any code, point 2), and the kit's `on` following it, shown on one control.
# With the job's menu shut, `on "Larger text"` presses the opener "Job menu", waits for a drawn frame, presses the control.
# The red proof: a control with no way that is not in view still fails with the kit's present message.
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/ways}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/house.json"; "$P" sixteen "$J" >/dev/null
session() {
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="$J"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png
. "$PWD/demos/window.sh"
bash -n "$T/steps-$1.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps-$1.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 1500 xvfb-run -a -s "-screen 0 2560x1440x24" "$T/session-$1.sh" || true
}
cat > "$T/steps-a.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-a.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park
echo "WAYROWS: $(grep -c $'^way\t' "$BUILDOS_MAP")"; grep $'^way\t' "$BUILDOS_MAP" | head -5
[ -z "$(where model 'Larger text')" ] && echo "SHUT: Larger text is not in view, the menu is shut"
shot
on "Larger text"; drawn_for 4 6; park
echo "LETTERING after Larger: $(awk -F'\t' '$1=="lettering" {print $2}' "$BUILDOS_MAP")"
shot
on "Smaller text"; drawn_for 4 6; park
echo "LETTERING after Smaller: $(awk -F'\t' '$1=="lettering" {print $2}' "$BUILDOS_MAP")"
close_window
STEPS
cat > "$T/steps-b.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-b.txt"; rm -f "$BUILDOS_SETTINGS"
open_window "$JOB"
park
on "No such control"
echo "UNREACHED"
close_window
STEPS
session a | tee "$T/a.log"
echo "---- session b (the red proof: a control with no way, not in view)"
session b || true
echo "MISSING:"; cat "$T/missing.txt" 2>/dev/null | head -8
grep -q "not on screen in the model window: No such control" "$T/missing.txt" && echo "RED PROOF: fails with the kit's present message" || echo "RED PROOF NOT SHOWN"
# Call 278 (demos/waysw.md points 4 and 5): the view's cluster folded, its three pressed through View as a person presses them; the dock at 1024 by 768.
# A session on a screen of its own size (the window takes the screen it is given, as demos/quietw.sh's sessions do).
session_at() {   # $1 name, $2 screen WxH; the steps are in $T/steps-$1.sh
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="$J"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png
. "$PWD/demos/window.sh"
bash -n "$T/steps-$1.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps-$1.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 1500 xvfb-run -a -s "-screen 0 ${2}x24" "$T/session-$1.sh" || true
  [ ! -s "$T/missing.txt" ] || { echo "MISSING ($1):"; head -8 "$T/missing.txt"; cp "$T/missing.txt" "$T/missing-$1.txt"; }
  [ -e "$T/end-$1" ] && echo "END: session $1 reached its end" || echo "END: session $1 did not reach its end"
}
cat > "$T/steps-c.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-c.txt"; rm -f "$BUILDOS_SETTINGS"
said() { tail -1 "$BUILDOS_MAP.said" 2>/dev/null; }
# The lettering a step larger, waited for until the program says it is that step (a step is a redraw of everything, and slow).
larger() {
  xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1
  on "Larger text"
  local n=0
  while [ "$n" -lt 60 ] && ! awk -F'\t' -v w="$1" '$1=="lettering" && $2==w {f=1} END {exit !f}' "$BUILDOS_MAP"; do sleep 3; n=$((n + 1)); done
  drawn_for 4 6
}
open_window "$JOB"
park
focus; strike f 4; view_rest; park
echo "F SAID: $(said)"
larger 1; larger 2; larger 3
[ -z "$(where model 'Smaller text')" ] || esc
park
echo "WINDOW: $(awk -F'\t' '$1=="window" && $2=="model" {print $5, $6}' "$BUILDOS_MAP"); LETTERING: $(awk -F'\t' '$1=="lettering" {print $2, $3}' "$BUILDOS_MAP")"
echo "VIEWWAYS: $(grep -cE $'^way\t(Walk|Zoom to fit|North arrow)\tView$' "$BUILDOS_MAP") of 3"; grep -E $'^way\t(Walk|Zoom to fit|North arrow)\t' "$BUILDOS_MAP"
for n in "Walk" "Zoom to fit" "North arrow"; do [ -z "$(where model "$n")" ] || echo "IN VIEW WITH THE LIST SHUT: $n"; done
shot
if [ "$(grep -cE $'^way\t(Walk|Zoom to fit|North arrow)\tView$' "$BUILDOS_MAP")" != 3 ]; then echo "STOPPED: the three have no way through View"; close_window; touch "$T/end-c"; exit 0; fi
# The View list opened: a picture, read as a person; and where its rows stand, as the program says.
on "View"; drawn_for 4 4; park
for n in "Walk" "Zoom to fit" "North arrow" "Sun"; do echo "OPEN: $n at $(where model "$n")"; done
awk -F'\t' '$1=="type" && $2=="model" && $NF=="North up" {print "NORTH WORD: " $NF " at " $5 ", " $6}' "$BUILDOS_MAP"
shot
esc; park
# Walk, through View: the view on foot (the window says so); 3D brings it back.
on "Walk"; drawn_for 4 4; view_rest; park
echo "WALK SAID: $(said)"
shot
on "3D"; drawn_for 4 4; view_rest; park
echo "3D SAID: $(said)"
# The north arrow, through View, after a turn of 40 degrees.
# turned to 40 degrees (the figure of waysw.md point 4: the view opens turned, so a turn by 40 from there can land near north)
turn_to 40; view_rest
echo "BEARING BEFORE: $(view_turn)"
on "North arrow"; drawn_for 4 4; view_rest; park
echo "BEARING AFTER: $(view_turn)"
echo "NORTH SAID: $(said)"
shot
# Zoom to fit, through View: the line the key F gave.
on "Zoom to fit"; drawn_for 4 4; view_rest; park
echo "WHOLE SAID: $(said)"
shot
close_window
STEPS
cat > "$T/steps-d.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-d.txt"; rm -f "$BUILDOS_SETTINGS"
larger() {
  xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1
  on "Larger text"
  local n=0
  while [ "$n" -lt 60 ] && ! awk -F'\t' -v w="$1" '$1=="lettering" && $2==w {f=1} END {exit !f}' "$BUILDOS_MAP"; do sleep 3; n=$((n + 1)); done
  drawn_for 4 6
}
open_window "$JOB"
park
larger 1; larger 2; larger 3
[ -z "$(where model 'Smaller text')" ] || esc
park
echo "WINDOW: $(awk -F'\t' '$1=="window" && $2=="model" {print $5, $6}' "$BUILDOS_MAP"); LETTERING: $(awk -F'\t' '$1=="lettering" {print $2, $3}' "$BUILDOS_MAP")"
grep -E $'^way\tWall\t' "$BUILDOS_MAP" | sed 's/^/WALLWAY: /'
echo "OPENER: $(awk -F'\t' '$1=="model" && $2=="More tools" {print "at " $3 ", " $4}' "$BUILDOS_MAP"); WORDS: $(awk -F'\t' '$1=="type" && $2=="model" && ($NF=="Tools" || $NF=="More tools") {printf "%s; ", $NF}' "$BUILDOS_MAP")"
shot
on "Wall"; drawn_for 4 4; park
awk -F'\t' '$1=="type" && $2=="model" && ($NF=="Wall" || index($NF, "Click the start, then each corner") == 1) {print "IN HAND: " $NF " (" $4 ")"}' "$BUILDOS_MAP"
shot
# Evidence for a finding, after the check: what the window said (a tool taken says its name first), and the opener's list opened again, with
# what else has a box that meets Wall's (which stands nearer is in the picture).
echo "D SAID: $(tail -1 "$BUILDOS_MAP.said" 2>/dev/null)"
esc; esc; park
on "More tools"; drawn_for 4 4; park
awk -F'\t' '$1=="rect" && $2=="model" && $3=="Wall" {x=$4; y=$5; w=$6; h=$7} {r[NR]=$0} END {if (x == "") {print "FLYOUT: Wall not in view"; exit} print "FLYOUT: Wall " x ", " y ", " w " by " h; for (i in r) {split(r[i], f, "\t"); if (f[1]=="rect" && f[2]=="model" && f[3]!="Wall" && f[4] < x + w && f[4] + f[6] > x && f[5] < y + h && f[5] + f[7] > y) print "MEETS WALL'\''S BOX: " f[3] " " f[4] ", " f[5] ", " f[6] " by " f[7]}}' "$BUILDOS_MAP"
shot
close_window
STEPS
# Contract 498S (waysw.md point 6): what the panel of the tool in hand folds away is reached through its "More".
JC="$T/cabinets.json"; cp "$J" "$JC"; "$P" import items "$JC" starter >/dev/null
cat > "$T/steps-e.sh" <<'STEPS'
export BUILDOS_SETTINGS="$T/settings-e.txt"; rm -f "$BUILDOS_SETTINGS"
park() { xdotool mousemove 5 5; drawn_for 2 1; }
raised() { xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1; }
open_window "$T/cabinets.json"; park
echo "WINDOW: $(awk -F'\t' '$1=="window" && $2=="model" {print $5, $6}' "$BUILDOS_MAP")"
focus; strike t 4; view_rest
raised; on "Cabinets"; drawn_for 4 4; park
echo "COUNTERWAY: $(way_of Countertop)"; [ -n "$(where model Countertop)" ] && echo "COUNTERTOP IN VIEW, FOLDED"
shot
if [ "$(way_of Countertop)" = "Tool more" ]; then
  on "Countertop"; drawn_for 4 4; park
  echo "COUNTERTOP AFTER: $(where model Countertop)"
  shot
  esc; esc; park; raised; on "Cabinets"; drawn_for 4 4; park
  echo "COUNTERWAY AGAIN: $(way_of Countertop)"
fi
close_window
STEPS
# Session b's message is what its assertion below reads: kept aside while c and d run, and put back.
cp "$T/missing.txt" "$T/missing-b.txt" 2>/dev/null || rm -f "$T/missing-b.txt"
echo "---- session c (1366 by 768, the largest lettering: Walk, the north arrow and Zoom to fit through View)"
session_at c 1366x768 | tee "$T/c.log"
echo "---- session d (1024 by 768, the largest lettering: the dock's opener, and Wall through it)"
session_at d 1024x768 | tee "$T/d.log"
echo "---- session e (720 by 520: the Cabinets panel folded, and Countertop through its More)"
session_at e 720x520 | tee "$T/e.log"
if [ -e "$T/missing-b.txt" ]; then cp "$T/missing-b.txt" "$T/missing.txt"; else rm -f "$T/missing.txt"; fi
# What is asserted (the lines above are the evidence)
# Two rows or more: ten and up begin with any digit, and 100 is more than two (the lead's ruling, contract 473M).
grep -qE "^WAYROWS: ([2-9]|[1-9][0-9]+)$" "$T/a.log" || { echo "FAIL: the map has no way rows for the lettering"; exit 1; }
grep -q "^SHUT: " "$T/a.log" || { echo "FAIL: Larger text was in view with the job's menu shut"; exit 1; }
grep -q "^LETTERING after Larger: 1" "$T/a.log" && grep -q "^LETTERING after Smaller: 0" "$T/a.log" || { echo "FAIL: the lettering did not follow the way"; exit 1; }
grep -q "not on screen in the model window: No such control" "$T/missing.txt" || { echo "FAIL: a control with no way did not fail with the kit's message"; exit 1; }
# Sessions c and d (demos/waysw.md points 4 and 5)
grep -q "^END: session c reached its end" "$T/c.log" && ! grep -q "^MISSING (c)" "$T/c.log" || { echo "FAIL: session c stopped before its end"; exit 1; }
grep -q "^VIEWWAYS: 3 of 3" "$T/c.log" || { echo "FAIL: at 1366 by 768 at the largest lettering Walk, Zoom to fit and the north arrow are not all reached through View"; exit 1; }
! grep -q "^IN VIEW WITH THE LIST SHUT: " "$T/c.log" || { echo "FAIL: one of the three stands in view with the View list shut"; exit 1; }
for n in "Walk" "Zoom to fit" "North arrow"; do grep -qE "^OPEN: $n at [0-9]" "$T/c.log" || { echo "FAIL: $n is not in the View list opened"; exit 1; }; done
grep -q "^NORTH WORD: North up" "$T/c.log" || { echo "FAIL: the north arrow's row in the View list does not read North up"; exit 1; }
grep -q "^WALK SAID: Walk:" "$T/c.log" || { echo "FAIL: Walk through View did not put the view on foot"; exit 1; }
grep -q "^3D SAID: Back outside\." "$T/c.log" || { echo "FAIL: 3D did not bring the view back from on foot"; exit 1; }
awk '/^BEARING BEFORE: /{b=$3} /^BEARING AFTER: /{a=$3} END {exit !(b != "" && a != "" && (b < -6 || b > 6) && a > -0.5 && a < 0.5)}' "$T/c.log" || { echo "FAIL: the north arrow through View did not turn the view north-up"; exit 1; }
F="$(sed -n 's/^F SAID: //p' "$T/c.log")"; W="$(sed -n 's/^WHOLE SAID: //p' "$T/c.log")"
[ -n "$F" ] && [ "$F" = "$W" ] || { echo "FAIL: Zoom to fit through View said \"$W\" where the key F said \"$F\""; exit 1; }
grep -q "^END: session d reached its end" "$T/d.log" && ! grep -q "^MISSING (d)" "$T/d.log" || { echo "FAIL: session d stopped before its end"; exit 1; }
grep -q $'^WALLWAY: way\tWall\tMore tools' "$T/d.log" || { echo "FAIL: at 1024 by 768 Wall has no way through More tools"; exit 1; }
grep -qE "^OPENER: at [0-9].*WORDS: (.*; )?Tools; " "$T/d.log" && ! grep -q "^OPENER: .*More tools; " "$T/d.log" || { echo "FAIL: at 1024 by 768 the dock's opener does not read Tools"; exit 1; }
grep -q "^IN HAND: Wall " "$T/d.log" && grep -q "^D SAID: Wall: " "$T/d.log" || { echo "FAIL: Wall through the dock's opener did not put the Wall tool in hand"; exit 1; }
grep -q "^END: session e reached its end" "$T/e.log" && ! grep -q "^MISSING (e)" "$T/e.log" && grep -q "^WINDOW: 720 520" "$T/e.log" || { echo "FAIL: session e stopped before its end"; exit 1; }
grep -q "^COUNTERWAY: Tool more$" "$T/e.log" && ! grep -q "^COUNTERTOP IN VIEW, FOLDED" "$T/e.log" || { echo "FAIL: at 720 by 520 the Cabinets panel is not folded with Countertop under its More"; exit 1; }
grep -qE "^COUNTERTOP AFTER: [0-9]" "$T/e.log" && grep -q "^COUNTERWAY AGAIN: Tool more$" "$T/e.log" || { echo "FAIL: Countertop was not reached through More, or the panel did not fold again when it was taken in hand anew"; exit 1; }
echo "PASS: with the view's cluster folded, Walk, the north arrow (North up) and Zoom to fit pressed through View do what they did; at 1024 by 768 the opener reads Tools and Wall is reached through it"
echo "PASS: a control in a menu that is shut is reached through its way; one with none still fails as it did"
