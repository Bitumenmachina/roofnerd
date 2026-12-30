#!/usr/bin/env bash
# The Door tool offers an entry door over an outside wall and an interior door over a partition, until a person picks one
# (contract 452E). The steps and the figures worked by hand are in demos/doorpickw.md.
# Run from the repository root:  [BUILDOS_BIN=<folder>] demos/doorpickw.sh [folder for the pictures]
# The real program, a real pointer and keyboard, on a virtual display. The job is made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/doorpickw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/doorpickw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/doorpickw}"; mkdir -p "$OUT/again"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
mkdir -p "$T/job"; J="$T/job/house.json"

cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" JOB="$J"
. "$PWD/demos/window.sh"
keep() { sleep 3; cp "\$T/map.txt" "\$T/map-\$1.txt"; cp "\$T/map.txt.said" "\$T/said-\$1.txt" 2>/dev/null || : > "\$T/said-\$1.txt"; }
over() { xdotool mousemove \$(plan_px "\$1" "\$2"); drawn_for 4 3; }
. "$T/steps.sh"
WRAP
chmod +x "$T/session.sh"
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
sleep 8; park
on "Add level"; sleep 2; typed "Ground, 0 ft, 9 ft"
tool "Wall" "6 in"                         # its height and what it is priced as, as offered
on "Centerline"; sleep 3                 # the figures here are on the walls' center lines (call 487)
at 0 0
len $(plan_px 10 0) "24 ft"
len $(plan_px 24 8) "16 ft"
len $(plan_px 10 16) "24 ft"
at 0 0
esc
tool "Wall"
at 12 0                                    # the partition, from the south wall to the north
at 12 16
esc; esc; park
tool "Door" "3 ft"                         # the width; its height and sill as offered
park; keep off; shot                       # 01 the Door card, the pointer on no wall
over 12 6; keep part; shot                 # 02 over the partition, nothing clicked
at 12 6; keep part-in
over 5 0; keep south; shot                 # 03 over the south wall, nothing clicked
at 5 0; keep south-in
on "Card assembly"; sleep 2; on "Assembly Interior door"; sleep 2
over 18 0; keep picked; shot               # 04 a person's own pick, over an outside wall
at 18 16; keep picked-in
esc; esc
tool "Window" "4 ft, 3 ft, 3 ft"
over 12 11; keep win-part
over 6 16; keep win-north
esc; park; shot                            # 05 the three doors drawn
xdotool key F2; drawn_for 3 4
close_window
export BUILDOS_SHOTS="$OUT/again"
open_window "$JOB"
sleep 8
xdotool key t; drawn_for 3 6
tool "Door"                                # every size as offered
over 12 11; keep again-part; shot          # again/01
over 9 0; keep again-south
close_window
STEPS
timeout 4500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; head -3 "$T/missing.txt"; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
echo "  pictures in $OUT"
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
# (The words in the price box, at the top of the window, are not the card's: it reads "Not priced" too since contract 495N.)
card() { awk -F'\t' '$1=="text" && $2=="model" && $5>70 && ($3=="Entry door" || $3=="Interior door" || $3=="Not priced") {print $3}' "$T/map-$1.txt" 2>/dev/null | sort -u | tr '\n' '|' || true; }
said() { grep -F "Added " "$T/said-$1.txt" 2>/dev/null | tail -1 || true; }
reads() { [ "$(card "$2")" = "$3|" ] && r=yes || r=no; check "$1" $r "$4: the card reads ${3}: $(card "$2")"; }
priced() { [[ "$(said "$2")" == *"priced as \"$3\""* ]] && r=yes || r=no; check "$1" $r "$4: $(said "$2" | cut -c1-150)"; }
reads 1 off "Entry door" "on no wall"
reads 2a part "Interior door" "over the partition"
priced 2b part-in "Interior door" "door 1"
reads 3a south "Entry door" "over the south wall"
priced 3b south-in "Entry door" "door 2"
reads 4a picked "Interior door" "picked by hand, over the south wall"
priced 4b picked-in "Interior door" "door 3"
# The Window tool's own name on the dock reads Window too: neither door's name may stand on its card.
windows() { awk -F'\t' '$1=="text" && $2=="model" && $3=="Window"' "$T/map-$1.txt" 2>/dev/null | wc -l; }
[ "$(card win-part)$(card win-north)" = "" ] && [ "$(windows win-part)" -ge 2 ] && [ "$(windows win-north)" -ge 2 ] && r=yes || r=no; check 5 $r "the Window card, over the partition and the north wall: a door's name on it ($(card win-part)$(card win-north)), Window said $(windows win-part) and $(windows win-north) times with the dock's own"
reads 6a again-part "Interior door" "opened again, over the partition"
reads 6b again-south "Entry door" "opened again, over the south wall"
"$P" estimate "$J" > "$T/est.txt" 2>&1 || true
lines_of() { awk -v n="$1  [door]" 'index($0, n)==1 {on=1; next} on && /^[^ ]/ {on=0} on && /^  [A-Z]/' "$T/est.txt"; }
for d in "door 1|Interior door|4|no" "door 2|Entry door|5|yes" "door 3|Interior door|4|no"; do
  IFS='|' read -r who what n casing <<<"$d"
  L="$(lines_of "$who")"; got="$(grep -c . <<<"$L" || true)"
  has="$(grep -q 'Exterior casing .*16\.33 LF' <<<"$L" && echo yes || echo no)"
  [ "$got" = "$n" ] && grep -q "^  $what, prehung" <<<"$L" && [ "$has" = "$casing" ] && r=yes || r=no
  check "7 $who" $r "$got lines ($n by hand), $what, prehung; exterior casing 16.33 LF: $has ($casing)"
done
[ "$FAILS" = 0 ] || { echo "$FAILS failed"; exit 1; }
echo "PASS: the Door tool offers the door of the wall it is over, and keeps a person's own pick"
