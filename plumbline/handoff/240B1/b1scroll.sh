#!/usr/bin/env bash
# Scratch (contract 240B1, call 258 point 2): a panel that ends at a whole row is kept only if its foot does not step while the panel scrolls.
# The Layers sheet (the longest) and the thing's panel on a wall are scrolled a notch at a time; the foot of the card is read from the map each time.
set -euo pipefail
cd "$(dirname "$0")/../.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${PLUMBLINE_BIN:-}" ]; then echo "using the program in $PLUMBLINE_BIN, not building"; else cargo build --quiet; fi
P="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline"; APP="${PLUMBLINE_BIN:-$PWD/target/debug}/plumbline-app"
OUT="${1:-$PWD/demos/captured/b1scroll}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/house.json"; "$P" sixteen "$J" >/dev/null
cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" JOB="$J"
mkdir -p "\$OUT"; rm -f "\$OUT"/*.png
. "$PWD/demos/window.sh"
export PLUMBLINE_SETTINGS="\$T/settings.txt"; rm -f "\$PLUMBLINE_SETTINGS"
open_window "\$JOB"
foot() { # the foot of the card named \$1, from the map: its middle's y plus half its height
  awk -F'\t' -v n="\$1" '\$1=="model" && \$2==n {y=\$4} \$1=="size" && \$2=="model" && \$3==n {h=\$5} END {printf "%d\n", y + h / 2}' "\$PLUMBLINE_MAP"
}
sweep() { # \$1 the card, \$2 a row in it to put the pointer on, \$3 the file for the feet
  : > "\$3"
  echo "\$(foot "\$1")" >> "\$3"
  for i in \$(seq 1 16); do
    xdotool mousemove \$(where model "\$2"); drawn_for 2 0.5; xdotool click 5; drawn_for 3 1.5
    echo "\$(foot "\$1")" >> "\$3"
  done
  for i in \$(seq 1 16); do
    xdotool mousemove \$(where model "\$2" || true) 2>/dev/null; xdotool click 4; drawn_for 3 1.5
    echo "\$(foot "\$1")" >> "\$3"
  done
}
on "Layers"; park
shot
sweep "Layers sheet" "Show Ground" "\$T/feet-layers.txt"
shot
close_window
WRAP
chmod +x "$T/session.sh"; rm -f "$T/map.txt"
timeout 2400 xvfb-run -a -s "-screen 0 2560x1440x24" "$T/session.sh" || true
[ -s "$T/missing.txt" ] && { echo "STOPPED"; cat "$T/missing.txt"; }
echo "feet of the Layers sheet down 16 notches then up 16 (dots from the window's top):"; tr '\n' ' ' < "$T/feet-layers.txt"; echo
sort -n "$T/feet-layers.txt" | uniq -c
