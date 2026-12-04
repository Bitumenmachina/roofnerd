#!/usr/bin/env bash
# The way on the map (call 242, point 3; demos/waysw.md; contract 240B1, before any code, point 2), and the kit's `on` following it, shown on one control.
# With the job's menu shut, `on "Larger lettering"` presses the opener "Job menu", waits for a drawn frame, presses the control.
# The red proof: a control with no way that is not in view still fails with the kit's present message.
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet; fi
P="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline"; APP="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline-app"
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
. "$T/steps-$1.sh"
touch "$T/end-$1"
WRAP
  chmod +x "$T/session-$1.sh"; rm -f "$T/end-$1"
  timeout 1500 xvfb-run -a -s "-screen 0 2560x1440x24" "$T/session-$1.sh" || true
}
cat > "$T/steps-a.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-a.txt"; rm -f "$PLUMBLINE_SETTINGS"
open_window "$JOB"
park
echo "WAYROWS: $(grep -c $'^way\t' "$PLUMBLINE_MAP")"; grep $'^way\t' "$PLUMBLINE_MAP" | head -5
[ -z "$(where model 'Larger lettering')" ] && echo "SHUT: Larger lettering is not in view, the menu is shut"
shot
on "Larger lettering"; drawn_for 4 6; park
echo "LETTERING after Larger: $(awk -F'\t' '$1=="lettering" {print $2}' "$PLUMBLINE_MAP")"
shot
on "Smaller lettering"; drawn_for 4 6; park
echo "LETTERING after Smaller: $(awk -F'\t' '$1=="lettering" {print $2}' "$PLUMBLINE_MAP")"
close_window
STEPS
cat > "$T/steps-b.sh" <<'STEPS'
export PLUMBLINE_SETTINGS="$T/settings-b.txt"; rm -f "$PLUMBLINE_SETTINGS"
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
# What is asserted (the lines above are the evidence)
grep -q "^WAYROWS: [2-9]" "$T/a.log" || { echo "FAIL: the map has no way rows for the lettering"; exit 1; }
grep -q "^SHUT: " "$T/a.log" || { echo "FAIL: Larger lettering was in view with the job's menu shut"; exit 1; }
grep -q "^LETTERING after Larger: 1" "$T/a.log" && grep -q "^LETTERING after Smaller: 0" "$T/a.log" || { echo "FAIL: the lettering did not follow the way"; exit 1; }
grep -q "not on screen in the model window: No such control" "$T/missing.txt" || { echo "FAIL: a control with no way did not fail with the kit's message"; exit 1; }
echo "PASS: a control in a menu that is shut is reached through its way; one with none still fails as it did"
