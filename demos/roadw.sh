#!/usr/bin/env bash
# The road to a price, by the cells and the buttons a stranger sees (call 464 part C, contract 464P; demos/roadw.md, which has the
# figures worked by hand): the price pressed, the list of what is not priced, a unit cost typed once for every line of an item, a
# price that reads as so far, "Price it" open, a change of assembly that says how many lines it left with no price, and the
# supplier's list out, priced and back in.
# Run from the root through tools/window-run.sh:  [BUILDOS_BIN=<folder>] demos/roadw.sh [pictures]
set -euo pipefail
cd "$(dirname "$0")/.."
ICD="${VK_ICD_FILENAMES:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"; APP="${BUILDOS_BIN:-$PWD/target/debug}/buildos-app"
OUT="${1:-$PWD/demos/captured/road}"; mkdir -p "$OUT"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
mkdir -p "$T/job"; J="$T/job/house.json"
FAILS=0
check() { if [ "$2" = yes ]; then echo "PASS $1: $3"; else echo "FAIL $1: $3"; FAILS=$((FAILS + 1)); fi; }
K=(--status Known --source "made-up plan")
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' <<<"$1" | head -1; }

echo "== The house: four walls in lap siding, a door and a window, nothing priced =="
"$P" new "$J" "The road to a price (not a real job)" >/dev/null
"$P" import assemblies "$J" library/sixteen-divisions.csv >/dev/null
S="$(made "$("$P" level "$J" ground --elevation "0 ft" --height "9 ft" "${K[@]}")")"
WT="$(made "$("$P" type "$J" wall "wall 6 in" --thickness "6 in" "${K[@]}")")"
DT="$(made "$("$P" type "$J" door "door 3 ft" --width "3 ft" --height "7 ft" "${K[@]}")")"
NT="$(made "$("$P" type "$J" window "window 3 ft" --width "3 ft" --height "5 ft" "${K[@]}")")"
WALLS="$("$P" wall "$J" "$S" "$WT" --points "0,0 24,0 24,16 0,16" --closed --height "9 ft" "${K[@]}" | grep -oE 'wall-[0-9]+' | sort -u)"
SOUTH="$(head -1 <<<"$WALLS")"
"$P" door "$J" "$SOUTH" "$DT" --offset "6 ft" --sill "0 ft" "${K[@]}" >/dev/null
"$P" window "$J" "$SOUTH" "$NT" --offset "18 ft" --sill "2.5 ft" "${K[@]}" >/dev/null
for w in $WALLS; do "$P" apply "$J" "$w" "Exterior wall, 2x6, lap siding" --source "made-up plan" >/dev/null; done
"$P" set "$J" job-0001 overhead 10 "${K[@]}" >/dev/null
"$P" set "$J" job-0001 profit 8 "${K[@]}" >/dev/null
"$P" check "$J"
cp "$J" "$T/s0.json"

cat > "$T/session.sh" <<WRAP
#!/bin/bash
export APP="$APP" T="$T" OUT="$OUT" ICD="$ICD" JOB="$J"
. "$PWD/demos/window.sh"
export MODEL_ORIGIN="12 8"
keep_map() { sleep 3; cp "\$T/map.txt" "\$T/map-\$1.txt"; }
keep_said() { cp "\$T/map.txt.said" "\$T/said-\$1.txt" 2>/dev/null || : > "\$T/said-\$1.txt"; }
save_as() { xdotool key F2; drawn_for 3 4; cp "\$JOB" "\$T/\$1.json"; }
. "$T/steps.sh"
WRAP
cat > "$T/steps.sh" <<'STEPS'
open_window "$JOB"
park; keep_map open; shot                  # 01 as opened: lines, and no price
on "Job price"; park                       # r1: the price itself is pressed
keep_map list; shot                        # 02 the list of what is not priced
sheet_at "Unit cost on every line: Lap siding"
keep_map field
typed "four"; keep_said r9; keep_map r9; shot   # 03 r9: not a price: refused, the field open
typed "4"; park                            # r2
keep_said r2; save_as r2; keep_map r2; shot     # 04 the siding priced on every wall
sheet_at "Whole estimate" 4; park
keep_map whole; shot                       # 05 r3: the Recap and By division
sheet_at "Unit cost on every line: Wall sheathing"; typed "20"; park   # r4: By item's own cell
keep_said r4; save_as r4; keep_map r4; shot     # 06
on "Getting started"; sleep 2; keep_map steps; shot   # 07 r5
esc; park
at_model 11.4 -0.25 3.5                    # r6: wall 1, between its door and its window
on "Assembly"
on "Assembly Exterior wall, 2x6, brick veneer"; park
keep_said r6; save_as r6; keep_map r6; shot     # 08 changed to brick
on "Unit cost"; sleep 2; keep_map pick; shot    # 09 r7: the wall's lines not priced, under the field
on "Price Brick veneer"; typed "24"; park
keep_said r7; save_as r7; shot                  # 10
on "Job price"; park; keep_map list2
sheet "Supplier report"; park; keep_said r8out  # r8: the yard's list out
python3 -I "$T/yard.py" "$T/job" "$T/yard.txt"
sheet "Price list"; sleep 3; park; keep_map files; shot   # 11 the files to pick from
on "File $(cat "$T/yard.txt")"; sleep 5; park
keep_said r8; save_as r8; keep_map end; shot    # 12 the yard's price in
close_window
STEPS
# The yard: Weather barrier's Unit price typed in the workbook written out, and saved.
cat > "$T/yard.py" <<'PY'
import glob, os, sys
import openpyxl
files = glob.glob(os.path.join(sys.argv[1], "*supplier report*.xlsx"))
book = openpyxl.load_workbook(files[0]); done = 0
for sheet in book:
    col = None
    for row in sheet.iter_rows():
        names = {str(c.value): c.column for c in row if c.value is not None}
        if "Unit price" in names: col = names["Unit price"]; continue
        if col and any(str(c.value or "").startswith("Weather barrier") for c in row):
            sheet.cell(row[0].row, col).value = 180; done += 1
book.save(files[0]); open(sys.argv[2], "w").write(os.path.basename(files[0]))
print("the yard priced", done, "row")
PY
chmod +x "$T/session.sh"
timeout 5400 xvfb-run -a -s "-screen 0 2500x980x24" "$T/session.sh" || true
if [ -s "$T/missing.txt" ]; then check session no "the session stopped: $(head -1 "$T/missing.txt")"; cp "$T/missing.txt" "$OUT/"; fi
if grep -q panicked "$T/app.log"; then echo "FAIL: the program panicked"; grep -A3 panicked "$T/app.log" | head; exit 1; fi
cp "$T"/map-*.txt "$T"/said-*.txt "$OUT/" 2>/dev/null || true

words() { awk -F'\t' -v w="$2" '$1=="text" && $2==w {print $3}' "$T/map-$1.txt" 2>/dev/null || true; }
unpriced() { words "$1" model | grep -oE '^[0-9]+ lines?, no price$' | head -1 | grep -oE '^[0-9]+' || true; }
has() { grep -qF -- "$2" <<<"$1"; }
last() { tail -1 "$T/said-$1.txt" 2>/dev/null || true; }
# What a saved job's estimate says: the lines of one description (its cost type after it, or its quantity), and the recap's row of a name.
line_of() { "$P" estimate "$T/$1.json" 2>/dev/null | tr -s ' ' | sed 's, $,,' | grep -E "^ $2 (\[|~?[0-9])" || true; }
sum_of() { line_of "$1" "$2" | { grep -oE '\$[0-9,]+\.[0-9]{2}$' || true; } | tr -d '$,' | awk '{s+=$1} END {printf "%.2f", s}'; }
recap() { "$P" estimate "$T/$1.json" 2>/dev/null | sed -n '/^THE RECAP/,/^BY DIVISION/p' | tr -s ' ' | grep -E "^ $2 " | head -1 | grep -oE '\$[0-9,]+\.[0-9]{2}' | head -1 || true; }

echo
echo "== What the window showed and what the saved jobs hold, against demos/roadw.md =="
N0="$(unpriced open)"; TITLE="$(awk -F'\t' '$1=="sheet" && $2 ~ /^Count of Not priced: / {print $2}' "$T/map-list.txt" 2>/dev/null | head -1 || true)"
FIELD="$(awk -F'\t' '$1=="sheet" && $2=="Unit cost on every line: Lap siding"' "$T/map-field.txt" 2>/dev/null || true)"
check r1 "$([ -n "$N0" ] && has "$TITLE" "Not priced: $N0 lines" && [ -n "$FIELD" ] && echo yes || echo no)" "$N0 lines not priced; the list says \"$TITLE\""
check r9 "$([ -s "$T/said-r9.txt" ] && has "$(last r9)" "Can't set that price" && [ "$(words r9 sheet | grep -cx four)" = 1 ] && has "$(words r9 sheet)" "is not a price" && echo yes || echo no)" "said, in the sheet window too: $(last r9)"
N2="$(unpriced r2)"; FOUR="$(line_of r2 "Lap siding" | grep -cF '$4.00/SF' || true)"
check r2a "$([ "$FOUR" = 4 ] && [ "$(sum_of r2 "Lap siding")" = 3088.80 ] && [ "$(recap r2 PRICE)" = '$3,669.49' ] && echo yes || echo no)" "$FOUR walls at \$4.00 (4); $(sum_of r2 "Lap siding") (3088.80); price $(recap r2 PRICE) (\$3,669.49)"
check r2b "$([ -n "$N2" ] && [ $((N0 - N2)) = 4 ] && ! has "$(words r2 sheet)" "Lap siding" && has "$(grep -v '^Saved' "$T/said-r2.txt" | tail -1)" "4 lines" && echo yes || echo no)" "$N0 then $N2 not priced (4 fewer); said: $(last r2)"
W="$(words whole sheet)"
# Under the price their count alone (call 490 point 11: they were named here and again in By division), with the title's to make sixteen; which
# they are is said on their own rows of By division.
NONE="$(grep -oE '^[0-9]+ divisions with no line$' <<<"$W" | head -1 || true)"; WITH="$(grep -oE '^[0-9]+ of 16 with work' <<<"$W" | head -1 || true)"
none_in() { words r4 sheet | grep -xA1 "$1" | grep -qx 'No line items'; }   # r4's map: By division's lower rows are in view there
check r3 "$([ "$(words whole model | grep -cx 'Price so far')" = 1 ] && has "$(words whole model)" '$3,669.49' && grep -qx 'Price so far' <<<"$W" && [ -n "$NONE" ] && [ -n "$WITH" ] && [ $((${NONE%% *} + ${WITH%% *})) = 16 ] && none_in Mechanical && none_in Electrical && ! none_in "Wood and Plastics" && ! has "$W" "No line items in" && grep -qx 'No line items' <<<"$W" && echo yes || echo no)" "model: $(words whole model | grep -m1 '^Price' || true); under the price: $NONE; By division: $WITH"
check r4 "$([ "$(sum_of r4 "Wall sheathing")" = 484.30 ] && [ "$(line_of r4 "Wall sheathing" | grep -cF '$20.00/' || true)" = 4 ] && echo yes || echo no)" "sheathing $(sum_of r4 "Wall sheathing") (484.30); said: $(last r4)"
HOW="$(words steps model)"
check r5 "$(has "$HOW" "Supplier report" && has "$HOW" "Price list" && has "$HOW" "Next: Add the floor" && echo yes || echo no)" "$(grep -F 'Supplier report' <<<"$HOW" | head -1 || true)"
check r6 "$(has "$(last r6)" "2 line items added. 2 not priced." && has "$(last r6)" '$811.80 is out of the job cost' && echo yes || echo no)" "said: $(last r6 | cut -c1-300)"
check r7 "$([ "$(sum_of r7 "Brick veneer")" = 4428.00 ] && [ "$(line_of r7 "Studs, 2x6 at 16 in" | grep -cE '\$[0-9]' || true)" = 0 ] && echo yes || echo no)" "brick $(sum_of r7 "Brick veneer") (4428.00); no stud priced"
check r8 "$([ "$(sum_of r8 "Weather barrier")" = 154.44 ] && [ "$(recap r8 "Job cost")" = '$7,343.74' ] && [ "$(recap r8 PRICE)" = '$8,724.36' ] && has "$(words end model)" '$8,724.36' && echo yes || echo no)" "wrap $(sum_of r8 "Weather barrier") (154.44); job cost $(recap r8 "Job cost") (\$7,343.74); price $(recap r8 PRICE) (\$8,724.36)"
CUT="$(for m in open list r2 whole r6 pick end; do awk -F'\t' '$1=="cut" {print $2 ": " $3}' "$T/map-$m.txt" 2>/dev/null || true; done | sort | uniq -c | head -5)"
check cut "$([ -s "$T/map-end.txt" ] && [ -z "$CUT" ] && echo yes || echo no)" "words cut at a side: ${CUT:-none}"
echo "  pictures in $OUT"
[ "$FAILS" = 0 ] || { echo "$FAILS failed"; exit 1; }
echo "all passed"
