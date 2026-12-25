#!/usr/bin/env bash
# Set scale stands beside the next step while a plan has no scale, and goes back to Layers once it has one
# (contract 452E). The steps and the figures worked by hand are in demos/scalew.md.
# Run from the repository root:  [BUILDOS_BIN=<folder>] demos/scalew.sh [folder for the pictures]
# The real program, a real pointer and keyboard, on a virtual display. The plan and the job are made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/scalew.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/scalew.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/scalew}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
mkdir -p "$T/job"; J="$T/job/house.json"; cp demos/plans/made-up-plan.pdf "$T/job/"

cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" JOB="$J"
. "$PWD/demos/window.sh"
keep() { sleep 3; cp "\$T/map.txt" "\$T/map-\$1.txt"; cp "\$T/map.txt.said" "\$T/said-\$1.txt" 2>/dev/null || : > "\$T/said-\$1.txt"; }
. "$T/steps.sh"
WRAP
chmod +x "$T/session.sh"
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
sleep 8; park
on "Add level"; sleep 2; typed "Ground, 0 ft, 8 ft"
on "Drawing"; sleep 3
on "File made-up-plan.pdf"; sleep 2; xdotool key Return; drawn_for 3 3; sleep 8; park
keep in; shot                              # 01 the plan is in, nothing else pressed
on "Set scale"; park
keep hand; shot                            # 02 Set scale in hand
at 13.02 8.78                              # the ends of the plan's own 30 ft dimension
at 66.18 8.78
typed "30 ft"; sleep 3; park
keep set; shot                             # 03 the scale is set
on "Layers"; sleep 2
keep layers; shot                          # 04 Set scale under Plans, in Layers
esc; park
on "Put the next step away"; sleep 2
on "Add level"; sleep 2; typed "Upper, 8 ft, 8 ft"
on "Drawing"; sleep 3
on "File made-up-plan.pdf"; sleep 2; xdotool key Return; drawn_for 3 3; sleep 8; park
keep upper; shot                           # 05 a second plan, no scale yet, the next step put away
on "Level Ground"; sleep 3; park
keep ground
xdotool key F2; drawn_for 3 4
close_window
STEPS
timeout 3600 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; head -3 "$T/missing.txt"; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
echo "  pictures in $OUT"
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
at_of() { awk -F'\t' -v n="$2" '$1=="model" && $2==n {print $3, $4; exit}' "$T/map-$1.txt" 2>/dev/null || true; }
way() { awk -F'\t' -v n="$2" '$1=="way" && $2==n {print $3; exit}' "$T/map-$1.txt" 2>/dev/null || true; }
line_of() { awk -F'\t' '$1=="text" && $2=="model" && $3 ~ /^Next: / {print $3; exit}' "$T/map-$1.txt" 2>/dev/null || true; }
last_said() { tail -1 "$T/said-$1.txt" 2>/dev/null || true; }
beside() { python3 -I -c 'import sys
a = sys.argv[1:]
print("yes" if len(a) == 4 and abs(float(a[1]) - float(a[3])) < 12 and 0 < float(a[2]) - float(a[0]) < 420 else "no")' $(at_of "$1" "Getting started") $(at_of "$1" "Set scale"); }

[ "$(line_of in)" = "Next: Set the drawing's scale · 1 of 10" ] && r=yes || r=no; check 1a $r "the line reads: $(line_of in)"
check 1b "$(beside in)" "Set scale at ($(at_of in "Set scale")), beside the next step at ($(at_of in "Getting started")); Layers is shut"
[[ "$(last_said in)" == *"It has no scale yet: click Set scale, then the two ends of one dimension on it."* ]] && r=yes || r=no; check 1c $r "the last thing said: $(last_said in)"
[ "$(line_of set)" = "Next: Draw the walls · 2 of 10" ] && [ -z "$(at_of set "Set scale")" ] && [ "$(way set "Set scale")" = Layers ] && r=yes || r=no; check 3 $r "the line reads: $(line_of set); Set scale on screen: ($(at_of set "Set scale")); the way to it: $(way set "Set scale")"
[ -n "$(at_of layers "Set scale")" ] && r=yes || r=no; check 4 $r "in Layers, at ($(at_of layers "Set scale"))"
[[ "$(line_of upper)" == "Next: Set the drawing's scale"* ]] && [ "$(beside upper)" = yes ] && r=yes || r=no; check 5a $r "the next step put away, a plan with no scale: $(line_of upper); Set scale at ($(at_of upper "Set scale"))"
[ -s "$T/map-ground.txt" ] && [ -z "$(at_of ground "Set scale")" ] && [ -z "$(line_of ground)" ] && r=yes || r=no; check 5b $r "back on the first level: Set scale on screen ($(at_of ground "Set scale")), the line \"$(line_of ground)\""
"$P" drawings "$J" > "$T/drawings.txt" 2>&1 || true
grep -qF '1/4" = 1'"'"'-0"' "$T/drawings.txt" && [ "$(grep -c 'scale: none' "$T/drawings.txt")" = 1 ] && r=yes || r=no; check 6 $r "the saved job: $(grep 'scale' "$T/drawings.txt" | tr -s ' ' | tr '\n' '|')"
[ "$FAILS" = 0 ] || { echo "$FAILS failed"; exit 1; }
echo "PASS: Set scale stands beside the next step until the plan has its scale"
