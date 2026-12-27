#!/usr/bin/env bash
# The window of contract 488F piece 1 (call 505): a roof that does not meet its walls says the two heights it compared, and meets them once
# its height above plate is typed on its panel; its overhang typed there; the builder said from the job's menu; a wall and a room on a
# plan with the takeoff's own figures. The figures worked by hand are in demos/onewall.md, section 7.
#
# Run it through tools/window-run.sh onewallw. The real program, a real pointer and keyboard, on a virtual display; the job is made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/onewallw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/onewallw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/onewallw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/house.json"; cp crates/world/tests/data/house-before-488f1.json "$J"

cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
open_window "$J"
sheet "VIF list"; sheet "Verify Main roof"   # the roof's row, clicked: the roof is picked in the model window
on "Where it came from"; park; shot     # 01 the roof's panel: the sentence, and its overhang and height above plate
on "Height above plate"; typed "6 in"
park; shot                              # 02 6 in, Known, and the sentence gone
on "Overhang"; typed "1 ft 2 in"
esc; esc
on "Job menu"; on "Builder"; xdotool type --delay 250 "Example Homes"; drawn_for 2 1; park; shot   # 03 the builder's name typed
xdotool key Return; drawn_for 3 3; esc
on "Plan"; sleep 8; park; shot          # 04 each room with its clear size
at 18 0.25; park; shot                  # 05 the south wall picked: outside face, as the takeoff has it
strike F2 3
close_window
WRAP
chmod +x "$T/session.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; exit 1; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
for n in 01 02 03 04 05; do [ -s "$OUT/$n-model.png" ] || { echo "FAIL: no picture $n"; exit 1; }; done

says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; head -60 "$1"; exit 1; }; printf '    %s\n' "$2"; }
echo "== What was said =="
cp "$T/map.txt.said" "$T/said.txt"
says "$T/said.txt" "Builder: Example Homes."
says "$T/said.txt" "Selected wall 1."
echo "== The saved job =="
"$P" check "$J"
"$P" vif "$J" > "$T/vif.txt"; if grep -q "walls' top" "$T/vif.txt"; then echo "FAIL: the roof is still asked about"; grep "walls' top" "$T/vif.txt"; exit 1; fi
echo "    the roof meets its walls: nothing is asked of it"
python3 -I - "$J" <<'PY'
import json, sys
job = json.load(open(sys.argv[1]))
f = next(e for e in job["data"] if e["path"] == "roof-0014")["attributes"]["pl::footprint"]
got = [job["header"].get("builder"), f["height_above_plate"]["value"], f["height_above_plate"]["status"], f["overhang"]["value"], f["overhang"]["status"], f["eave_height"]["value"]]
print("    builder %s; height above plate %s %s; overhang %s %s; eave height %s" % tuple(got))
sys.exit(0 if got[0] == "Example Homes" and got[2] == got[4] == "Known" else 1)
PY
echo "onewallw: done"
