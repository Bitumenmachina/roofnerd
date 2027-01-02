#!/usr/bin/env bash
# A duct's size checked as drawn in the window (calls 572, 573): the VIF list says where each thing is; "same" typed on a run's
# Size makes that run Known alone, and the window says what it did to the clashes in the command line's words. What is so is
# worked by hand in demos/runsamew.md. The house is made up. Run from the repository root:  demos/runsamew.sh [folder for the pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool; do
  command -v "$tool" >/dev/null || { echo "demos/runsamew.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/runsamew.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"; APP="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/runsamew}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
J="$T/job.json"
fail() { echo "FAIL: $*"; exit 1; }
RISER="return riser, piece 1 of 2"

echo "== The made-up whole house =="
"$P" sixteen "$J" >/dev/null
DUCT="$("$P" show "$J" | grep -F "$RISER" | grep -oE "duct-[0-9]+" | head -1)"
[ -n "$DUCT" ] || fail "the house has no $RISER"
"$P" estimate "$J" | tr -s ' ' > "$T/sheet-before.txt"
grep -qF 'PRICE ~$468,909.98' "$T/sheet-before.txt" || { grep PRICE "$T/sheet-before.txt"; fail "the house's price is not the one worked"; }
echo "    $RISER is $DUCT; the price ~\$468,909.98"
cp "$J" "$T/start.json"

echo
echo "== The session: the VIF list, the riser from its row, Size, same =="
cat > "$T/session.sh" <<SESSION
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD"
. "$PWD/demos/window.sh"
open_window "$J"
sheet "VIF list"; park
shot                                    # 01 the list: each row's Location says where
sheet_at "Verify $RISER"; park          # its row, far down the list: the view goes to the duct
on "Source"; on "Size"                  # its size on its panel
shot                                    # 02 the duct picked, its size Assumed, the field open
said=\$(wc -l < "$T/map.txt.said"); typed "same" picture # 03 what is typed
sleep 2; tail -n +\$((said + 1)) "$T/map.txt.said" > "$T/same.said"; park
shot                                    # 04 what the window says of it
focus; xdotool key F2; drawn_for 3 3
sheet "Takeoff"; park
n=0; while ! grep -qF "Count of Ducts, pipes and wire" "\$BUILDOS_MAP" && [ "\$n" -lt 60 ]; do xdotool mousemove 2000 600; drawn_for 1 0.5; xdotool click 5; drawn_for 2 1.5; n=\$((n + 1)); done
awk -F'\t' '\$1=="sheet" && \$2 ~ /^Count of Ducts, pipes and wire/ {print \$2}' "\$BUILDOS_MAP" > "$T/runs-head.txt"
xdotool click 5; drawn_for 2 1.5; xdotool click 5; drawn_for 2 1.5; park   # and two steps on, so its rows show
shot                                    # 05 the Takeoff: the roof's surface, squares and edges, and every system's straight pieces by size (call 575)
close_window
SESSION
chmod +x "$T/session.sh"
timeout 1500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
[ ! -s "$T/missing.txt" ] || { cat "$T/missing.txt"; fail "the session stopped"; }
! grep -A3 panicked "$T/app.log" || fail "the program stopped"
for n in 01 02 03 04 05; do [ "$OUT/$n-model.png" -nt "$T/start.json" ] && [ "$OUT/$n-sheet.png" -nt "$T/start.json" ] || fail "no picture $n of both windows from this run"; done

echo
echo "== The Takeoff's table of runs (call 575) =="
if grep -qxF "Count of Ducts, pipes and wire: 104 straight pieces" "$T/runs-head.txt"; then echo "    $(cat "$T/runs-head.txt")"; else echo "    the head: $(cat "$T/runs-head.txt")"; fail "the Takeoff does not head its runs with 104 straight pieces"; fi

echo
echo "== What the window said =="
sed 's/^/    | /' "$T/same.said"
bad=0
has() { if grep -qF -- "$1" "$T/same.said"; then echo "    said: $1"; else echo "    NOT SAID: $1"; bad=1; fi; }
hasnt() { if grep -qF -- "$1" "$T/same.said"; then echo "    WRONGLY SAID: $1"; bad=1; else echo "    not said: $1"; fi; }
has "size is 20 in × 10 in, found as drawn"                  # the window begins it with a capital
has "it is duct 20 in × 10 in now, a type of its own"
has "2 ducts stay Duct 20 in × 10 in, assumed, as they were"
has "clash confirmed, now a finding: north wall and $RISER"
has "clash confirmed, now a finding: floor and $RISER"
hasnt "still to measure"

echo
echo "== The same two readings at the command line: the same lines of the clashes, the same job =="
C="$T/twin.json"; cp "$T/start.json" "$C"
"$P" measure "$C" "$DUCT" width same --source "checked on site" > "$T/twin.txt"
"$P" measure "$C" "$DUCT" depth same --source "checked on site" >> "$T/twin.txt"
grep -E "^  clash " "$T/twin.txt" | sed 's/^  //' > "$T/clash-lines.txt"
[ "$(wc -l < "$T/clash-lines.txt")" -ge 2 ] || { cat "$T/twin.txt"; fail "the command line said fewer than 2 lines of the clashes"; }
while IFS= read -r line; do has "$line"; done < "$T/clash-lines.txt"
for verb in vif clashes estimate; do
  "$P" "$verb" "$J" > "$T/w-$verb.txt"; "$P" "$verb" "$C" > "$T/c-$verb.txt"
  if cmp -s "$T/w-$verb.txt" "$T/c-$verb.txt"; then echo "    $verb: the window's job and the command line's print the same"; else echo "    WRONG: $verb differs"; diff "$T/w-$verb.txt" "$T/c-$verb.txt" | head -6; bad=1; fi
done
grep -qF 'PRICE ~$468,909.98' <(tr -s ' ' < "$T/w-estimate.txt") && echo "    the price ~\$468,909.98, as it was" || { echo "    WRONG: the price moved"; bad=1; }
grep -qF "Duct 20 in × 10 in, assumed" "$T/w-vif.txt" && echo "    the other two are still asked" || { echo "    WRONG: the type is no longer asked"; bad=1; }
echo
[ "$bad" = 0 ] || fail "what is marked above"
echo "  PASS (pictures in $OUT)"
