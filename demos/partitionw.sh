#!/usr/bin/env bash
# The Wall tool offers the job's partition for a wall drawn inside the house, until a person picks one (contract 475W); and
# a wall drawn by its face keeps it. The steps and the figures worked by hand are in demos/partitionw.md.
# Run from the repository root:  [BUILDOS_BIN=<folder>] demos/partitionw.sh [folder for the pictures]
# The real program, a real pointer and keyboard, on a virtual display. The job is made up.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in xvfb-run xdotool python3; do
  command -v "$tool" >/dev/null || { echo "demos/partitionw.sh needs $tool, which is not installed"; exit 2; }
done
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
[ -e "$ICD" ] || { echo "demos/partitionw.sh needs a Vulkan driver; none at $ICD (set VK_ICD_FILENAMES)"; exit 2; }
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/partitionw}"; mkdir -p "$OUT"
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
at 0 0
len $(plan_px 10 0) "24 ft"
len $(plan_px 24 8) "16 ft"
len $(plan_px 10 16) "24 ft"
at 0 0
esc
tool "Wall"
over 28 8; keep off; shot                  # 01 the card, the pointer east of the house
over 12 8; keep inside; shot               # 02 the pointer inside, nothing clicked
at 12 0                                    # the partition, from the south wall to the north
at 12 16; keep drawn
xdotool key Escape; drawn_for 2 2          # the run let go, the tool still in hand
xdotool key F2; drawn_for 3 4; cp "$JOB" "$T/first.json"
over 28 8; keep out-again
on "Card assembly"; sleep 2; on "Assembly Exterior wall, 2x6, lap siding"; sleep 2
over 6 8; keep picked; shot                # 03 a person's own pick, inside
at 6 0
at 6 16; keep picked-in
esc; esc
tool "Wall"
over 18 8; keep again
at 24 8
at 30 8; keep porch
esc; esc; park; shot                       # 04 the walls drawn
xdotool key F2; drawn_for 3 4
close_window
STEPS
timeout 4500 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then echo "FAIL: the session stopped: a control it was to click was not on screen"; head -3 "$T/missing.txt"; fi
if grep -q "panicked" "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
echo "  pictures in $OUT"
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
is() { [ "$2" = "$3" ] && r=yes || r=no; check "$1" $r "$4: $2 (by hand $3)"; }
# (The words in the price box, at the top of the window, are not the card's: it reads "Not priced" too since contract 495N.)
card() { awk -F'\t' '$1=="text" && $2=="model" && $5>70 && ($3 ~ /^Exterior wall, 2x6, lap siding$/ || $3 ~ /^Interior partition, 2x[46]$/ || $3=="Not priced") {print $3}' "$T/map-$1.txt" 2>/dev/null | sort -u | paste -sd'|' || true; }
said() { grep -E "Added |priced as" "$T/said-$1.txt" 2>/dev/null | tail -1 || true; }
says() { [[ "$(said "$2")" == *"priced as \"$3\""* ]] && r=yes || r=no; check "$1" $r "$4: $(said "$2" | cut -c1-200)"; }
OUTSIDE="Exterior wall, 2x6, lap siding"; PART="Interior partition, 2x6"
is 1 "$(card off)" "$OUTSIDE" "the card, off the house"
is 2 "$(card inside)" "$PART" "the card, inside, nothing clicked"
says 3 drawn "$PART" "wall 5"
is 4 "$(card out-again)" "$OUTSIDE" "the card, off the house again"
is 5a "$(card picked)" "$OUTSIDE" "the card, picked by hand, inside"
says 5b picked-in "$OUTSIDE" "wall 6"
is 6a "$(card again)" "$PART" "the card, the tool taken again, inside"
says 6b porch "$OUTSIDE" "wall 7"
# Every wall: its type's rule, its center line, the face it holds.
cat > "$T/walls.py" <<'PY'
import json, sys
job = json.load(open(sys.argv[1]))
els = job["data"] if isinstance(job, dict) and "data" in job else job
walk = els.values() if isinstance(els, dict) else els
by = {e.get("path"): e.get("attributes", {}) for e in walk}
for path, a in by.items():
    w = a.get("pl::wall")
    if not w: continue
    t = by.get(w["type"]["value"], {}).get("pl::wall_type", {})
    (x0, y0), (x1, y1) = w["line"]["value"]
    f = w.get("face")
    print("|".join([path, t.get("priced_as") or "", "%.4f,%.4f %.4f,%.4f" % (x0, y0, x1, y1), f["face"]["value"] if f else "none"]))
PY
W="$(python3 "$T/walls.py" "$T/first.json" 2>&1 | sort || true)"
row() { sed -n "$1p" <<<"$W" | cut -d'|' -f"$2"; }
is 7a "$(row 1 3)" "0.2500,0.2500 23.7500,0.2500" "wall 1's center line, 3 in inside the line clicked"
is 7b "$(row 5 3)" "12.0000,0.2500 12.0000,15.7500" "wall 5's, from the middle of a wall to the middle of a wall"
is 7c "$(cut -d'|' -f4 <<<"$W" | sort | uniq -c | awk '{$1=$1};1' | paste -sd';')" "1 none;4 outside face" "the face each wall holds"
# The first estimate.
priced_at() { "$P" set "$T/first.json" "$1" price "$2" --status Assumed --source "made-up price" >/dev/null 2>&1 || true; }
priced_at "Lap siding" '$5.00/SF'; priced_at "Gypsum board" '$16.00/sheet'; priced_at "Batt insulation" '$1.00/SF'
"$P" estimate "$T/first.json" > "$T/est.txt" 2>&1 || true
lines_of() { awk -v n="$1  [wall]" 'index($0, n)==1 {on=1; next} on && /^[^ ]/ {on=0} on && /^  [A-Z]/' "$T/est.txt"; }
is 8a "$(lines_of "wall 1" | grep -c .)" 20 "lines on wall 1"
is 8b "$(lines_of "wall 5" | grep -c .)" 13 "lines on wall 5"
is 8c "$(lines_of "wall 5" | grep -ciE 'sheathing|barrier|siding|corner board|batt' || true)" 0 "sheathing, barrier, siding, corner boards or batts on wall 5"
grep -q '~9.281[23] sheets .*148\.50' <<<"$(lines_of "wall 5")" && r=yes || r=no; check 8d $r "wall 5's gypsum board, both sides, 9.2813 sheets, \$148.50"
grep -qF '$5,199.74' "$T/est.txt" && r=yes || r=no; check 8e $r "the estimate, \$5,199.74 by hand: $(grep -oE '\$[0-9],[0-9]{3}\.[0-9]{2}' "$T/est.txt" | sort -u | paste -sd' ')"
# The face held.
K=(--status Known --source "made-up plan")
made() { grep -oE '[a-z]+-[0-9]{4}' | head -1; }
LEVEL="$(python3 -c 'import json,sys; j=json.load(open(sys.argv[1])); e=j["data"] if isinstance(j,dict) and "data" in j else j; print(next(x["path"] for x in (e.values() if isinstance(e,dict) else e) if x["path"].startswith("level-")))' "$T/first.json" || true)"
TYPE="$(python3 -c 'import json,sys; j=json.load(open(sys.argv[1])); e=j["data"] if isinstance(j,dict) and "data" in j else j; print(next(x["attributes"]["pl::wall"]["type"]["value"] for x in (e.values() if isinstance(e,dict) else e) if "pl::wall" in x.get("attributes",{})))' "$T/first.json" || true)"
SLAB="$("$P" type "$T/first.json" floor "Made-up slab, 4 in" --thickness "4 in" "${K[@]}" | made || true)"
F="$("$P" floor "$T/first.json" "$LEVEL" "$SLAB" --walls "${K[@]}" 2>&1 || true)"
grep -qE '384 SF, 80 LF, to the outside face' <<<"$F" && r=yes || r=no; check 9a $r "the floor by the walls, 384 SF: $(head -1 <<<"$F")"
"$P" measure "$T/first.json" "$TYPE" "wall thickness" "8 in" --source "made-up tape" > "$T/thick.txt" 2>&1 || true
W="$(python3 "$T/walls.py" "$T/first.json" 2>&1 | sort || true)"
is 9b "$(row 1 3 | tr ' ' '\n' | cut -d, -f2 | sort -u | paste -sd' ')" 0.3333 "at 8 in, wall 1's center line is that far inside the line clicked, in feet"
FLOOR="$(made <<<"$F" || true)"
A="$("$P" show "$T/first.json" "$FLOOR" 2>&1 | grep "plan area" | head -1 | tr -s " " || true)"
grep -q '384 SF' <<<"$A" && r=yes || r=no; check 9c $r "the floor has not moved: $A"
[ "$FAILS" = 0 ] || { echo "$FAILS failed"; exit 1; }
echo "PASS: a wall drawn inside the house is a partition, a person's own pick is kept, and a wall keeps the face it was drawn by"
