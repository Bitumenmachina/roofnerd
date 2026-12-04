#!/usr/bin/env bash
# Scratch (contract 240B1): every sheet and cluster opened by name through its way, one picture of each, the pictures read by a person.
set -euo pipefail
cd "$(dirname "$0")/../.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet; fi
P="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline"; APP="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline-app"
OUT="${1:-$PWD/demos/captured/b1}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/house.json"; "$P" sixteen "$J" >/dev/null
NEW="$T/Elm Court house.json"
session() {   # $1 name, $2 screen
  rm -f "$T/map.txt" "$T/map.txt.said" "$T/missing.txt"
  cat > "$T/session-$1.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT/$1" ICD="$ICD" JOB="$J" NEWJOB="$NEW" P="$P"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png
. "$PWD/demos/window.sh"
. "$T/steps-$1.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 2400 xvfb-run -a -s "-screen 0 ${2}x24" "$T/session-$1.sh" || true
  if [ -s "$T/missing.txt" ]; then echo "STOPPED: session $1: a control it was to click was not on screen"; cat "$T/missing.txt"; fi
  [ -e "$T/end-$1" ] && echo "  session $1 reached its end" || echo "  session $1 DID NOT reach its end"
  cp "$T/map.txt" "$OUT/$1/last-map.txt" 2>/dev/null || true
}
cat > "$T/steps-a.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-a.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$JOB"
park; shot                                   # 01 at rest
echo "PRESSABLE at rest: $(awk -F'\t' '$1=="model"' "$PLUMBLINE_MAP" | wc -l)"
on "Bring in"; park; shot                    # 02 the Bring in sheet (through the job's menu)
on "Write out"; park; shot                   # 03
on "Messages"; park; shot                    # 04
on "Keys"; park; shot                        # 05
on "Help"; park; shot                        # 06 the ten steps
on "Levels"; park; shot                      # 07
on "Layers"; park; shot                      # 08
on "Pin the layers"; park; shot              # 09 pinned
on "View"; park; shot                        # 10
on "Sun"; park; shot                         # 11 the sun's rows through the View sheet
on "Cabinets and items"; park; shot          # 12 flyout
on "Systems"; park; shot                     # 13 flyout
on "All items"; park; shot                   # 14 the tool chest at the left
on "Close tool chest"; park
xdotool key Tab; drawn_for 3 3; park; shot   # 15 Tab: every floating thing put away
xdotool key Tab; drawn_for 3 3; park
on "Price list"; park; shot                  # 16 two levels deep, the file list
esc; esc; park
close_window
STEPS
cat > "$T/steps-w.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-w.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$JOB"
xdotool mousemove 900 330; drawn_for 2 1
shot                                          # 01 at rest, 1366 by 768
echo "PRESSABLE at rest 1366: $(awk -F'\t' '$1=="model"' "$PLUMBLINE_MAP" | wc -l)"
read -r HX HY < <(awk -F'\t' '$1=="house" {printf "%d %d\n", $2, $3; exit}' "$PLUMBLINE_MAP")
xdotool windowraise "$(xdotool search --name 'BuildOS: model' | head -1)"; drawn_for 2 1
for off in "130 -90" "-130 -90" "60 -60" "-60 -60" "200 -120"; do
  set -- $off
  click $((HX + $1)) $((HY + $2)); xdotool mousemove 900 330; drawn_for 2 1
  awk -F'\t' '$1=="selected" {f=1} END {exit !f}' "$PLUMBLINE_MAP" && break
done
shot                                          # 02 a wall selected, its panel (rows closed), 1366
on "Price"; xdotool mousemove 900 330; drawn_for 2 1; shot      # 03 its Price row open
on "Where it came from"; xdotool mousemove 900 330; drawn_for 2 1; shot  # 04 and Where it came from
on "Wall"; xdotool mousemove 900 330; drawn_for 2 1; shot       # 05 Wall in hand, its fields
on "Plan"; xdotool mousemove 900 330; drawn_for 2 3; sleep 6; shot   # 06 on plan with Wall in hand
close_window
STEPS
cat > "$T/steps-n.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-n.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$NEWJOB"
xdotool mousemove 900 330; drawn_for 2 1
shot                                          # 01 a new job
echo "PRESSABLE new job: $(awk -F'\t' '$1=="model"' "$PLUMBLINE_MAP" | wc -l)"
close_window
STEPS
session a 2560x1440
session n 2560x1440
session w 1366x768
