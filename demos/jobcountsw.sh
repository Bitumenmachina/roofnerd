#!/usr/bin/env bash
# The job's counts are the job's, in the window (call 473 point 5, contract 473O; the figures are worked in demos/jobcounts.md,
# steps 1 to 5). The real program and a real pointer on a virtual display. The job is made at the command line: the starter in,
# a level, one wall 20 LF and one refrigerator set down. Job (5, 28, 2); tables (175, 191, 177): demos/jobcounts.md, step 5. Every figure is made up.
#
# Run from the repository root:  [BUILDOS_BIN=<folder>] demos/jobcountsw.sh [folder for the pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/jobcountsw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/jobcountsw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/jobcountsw}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
words_in() { awk -F'\t' -v w="$3" -v n="$2" '$1=="text" && $2==n && $3==w {f=1} END {exit !f}' "$1" && echo yes || echo no; }
A=(--status Assumed --source "made-up sketch"); J="$T/counts.json"
"$P" new "$J" "Counts (not a real job)" >/dev/null
"$P" import items "$J" starter >/dev/null
"$P" import assemblies "$J" starter >/dev/null
"$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${A[@]}" >/dev/null
L="$(grep -oE 'level-[0-9]+' <<<"$("$P" show "$J")" | head -1)"
TY="$("$P" type "$J" wall "Wall 6 in" --thickness "6 in" "${A[@]}" | grep -oE 'type-[0-9]+' | head -1)"
"$P" wall "$J" "$L" "$TY" --points "0,0 20,0" --height "8 ft" "${A[@]}" >/dev/null
"$P" place "$J" "$L" Refrigerator --at "5,3" "${A[@]}" >/dev/null

cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" JOB="$J"
. "$PWD/demos/window.sh"
keep_map() { sleep 3; cp "\$T/map.txt" "\$T/map-\$1.txt"; }
bash -n "$T/steps.sh" || { echo "FAIL: this session's steps do not parse; none of them ran"; exit 3; }
. "$T/steps.sh"
WRAP
chmod +x "$T/session.sh"
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
sleep 8; park
sheet "Estimate"; sleep 5; park
shot; keep_map open                        # 01 the heading and Open items
on "All items"; sleep 3; park
shot; keep_map items                       # 02 the tool chest, with the tables' own count
on "Change item Refrigerator"; sleep 6; park
on "Edit item"; sleep 8; park
shot; keep_map bench                       # 03 the bench, with the item's own count
close_window
STEPS
rm -f "$T/missing.txt"
timeout 1800 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; cat "$T/missing.txt"; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
echo "  pictures in $OUT"
for f in open items bench; do [ -f "$T/map-$f.txt" ] && cp "$T/map-$f.txt" "$OUT/" || : > "$T/map-$f.txt"; done
chips="$(awk -F'\t' '$1=="text" && $2=="sheet" && $3 ~ /^[0-9,]+ (values? known|assumed|unknown)$/ {print $3}' "$T/map-open.txt" | tr '\n' ';')"
# 28 assumed since call 464 (contract 464F): a wall has seven face figures more, each Assumed with the wall (demos/jobcounts.md, step 4);
# it was 21, and 464F moved the command line's demonstration and left this one behind. 25 since call 511 (488F2a point 7):
# an item's three sizes are one row of the list and one in its count, and the thing set down from it does not say them again.
check w1 "$([ "$(words_in "$T/map-open.txt" sheet "5 values known")$(words_in "$T/map-open.txt" sheet "25 assumed")$(words_in "$T/map-open.txt" sheet "2 unknown")" = yesyesyes ] && echo yes || echo no)" "the heading says 5 values known, 25 assumed, 2 unknown (worked by hand): $chips"
RANGE="$(awk -F'\t' '$1=="text" && $2=="sheet" && $3 ~ /Range, 30 in|Dishwasher|Gravel base/' "$T/map-open.txt" | wc -l)"
FRIDGE="$(awk -F'\t' '$1=="text" && $2=="sheet" && $3 ~ /Refrigerator, maker/' "$T/map-open.txt" | wc -l)"
check w2 "$([ "$RANGE" = 0 ] && [ "$FRIDGE" -ge 1 ] && echo yes || echo no)" "Open items names the refrigerator placed ($FRIDGE) and no row nothing uses ($RANGE)"
check w3 "$(words_in "$T/map-items.txt" model "Not in the job: 91 assumed, 177 unknown")" "the tool chest says the tables' own: Not in the job: 91 assumed, 177 unknown"
check w4 "$(words_in "$T/map-bench.txt" model "This item: 3 assumed, 2 unknown")" "the bench says the item's own: This item: 3 assumed, 2 unknown"
[ "$FAILS" = 0 ] && echo "jobcountsw: all pass" || { echo "jobcountsw: $FAILS FAILED"; exit 1; }
