#!/usr/bin/env bash
# Corners, rooms and floors say what is so (contract 538E, call 538).
# Run from the repository root:  demos/cornersstand.sh
# The jobs and every figure are made up and live in a temporary folder. The figures are worked by hand in demos/cornersstand.md.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan"); A=(--status Assumed --source "made-up plan")
FAILED=0
says() { if tr -s ' ' < "$2" | grep -qF -- "$3"; then printf '    %-4s %s\n' "$1" "$3"; else echo "FAIL $1: it does not say: $3"; sed 's/^/      | /' "$2" | head -30 | cut -c1-200; FAILED=1; fi; }
never() { if tr -s ' ' < "$2" | grep -qF -- "$3"; then echo "FAIL $1: it still says: $3"; FAILED=1; else printf '    %-4s never: %s\n' "$1" "$3"; fi; }
is() { if [ "$2" = "$3" ]; then printf '    %-4s %s\n' "$1" "$3"; else echo "FAIL $1: by hand $3, the program has: $2"; FAILED=1; fi; }
start() { "$P" new "$1" "Corners stand (not a real job)" >/dev/null; "$P" level "$1" L1 --elevation "0 ft" --height "9 ft" "${K[@]}" >/dev/null; "$P" type "$1" wall Ext --thickness "6 in" "${K[@]}" >/dev/null; "$P" type "$1" wall Int --thickness "4.5 in" "${K[@]}" >/dev/null; }
wall() { local f="$1" t="$2" p="$3"; shift 3; "$P" wall "$f" L1 "$t" --points "$p" --height "9 ft" "$@" "${K[@]}"; }

echo "== 1. The sample house with a 6 ft wall drawn on from its southeast corner (c1, c2) =="
"$P" sixteen "$T/h.json" >/dev/null; cp "$T/h.json" "$T/c.json"
"$P" wall "$T/c.json" "first floor" "Outside wall, 6 in" --points "40,0 46,0" --height "10 ft" "${K[@]}" >/dev/null
"$P" estimate "$T/h.json" > "$T/h.txt"; "$P" estimate "$T/c.json" > "$T/c.txt"
boards() { grep -E '^  Corner boards' "$1" | head -4 | sed -E 's/^  Corner boards, 5\/4 x 6 cedar +([0-9.]+ LF|Unknown).*/\1/' | paste -sd'|'; }
is c1 "$(boards "$T/h.txt")" "14.00 LF|14.00 LF|14.00 LF|14.00 LF"
is c1 "$(boards "$T/c.txt")" "7.00 LF|7.00 LF|14.00 LF|14.00 LF"
cost() { grep -E '^  Job cost' "$1" | grep -oE '\$[0-9,.]+' | head -1; }
is c2 "$(cost "$T/h.txt")" '$394,705.37'
is c2 "$(cost "$T/c.txt")" '$394,437.50'

echo "== A house that does not close (c3, c4) =="
J="$T/b.json"; start "$J"; wall "$J" Ext "0,0 24,0 24,16 0,16" --closed >/dev/null; "$P" remove "$J" "wall 2" >/dev/null
"$P" line "$J" "wall 1" "Corner boards" corner_board_length --cost-type material >/dev/null; "$P" set "$J" "wall 1" unit_cost 5.00 --line "Corner boards" "${K[@]}" >/dev/null
"$P" estimate "$J" > "$T/e.txt"; says c3 "$T/e.txt" "outside corners not known"; says c3 "$T/e.txt" "wall 1 ends free"; says c3 "$T/e.txt" "type the LF as the line's quantity"
never c3 "$T/e.txt" "a figure it is worked out from is not known"
"$P" vif "$J" > "$T/v.txt"; says c3 "$T/v.txt" "wall 1 [wall-"; says c3 "$T/v.txt" "outside corners"
"$P" set "$J" "wall 1" quantity "18 LF" --line "Corner boards" "${K[@]}" >/dev/null
"$P" estimate "$J" > "$T/e.txt"; says c4 "$T/e.txt" '$90.00'
"$P" vif "$J" > "$T/v.txt"; never c4 "$T/v.txt" "outside corners"

echo "== 2. A room line through a room's own point (r1 to r3) =="
J="$T/r.json"; start "$J"; wall "$J" Ext "0,0 20,0 20,12 0,12" --closed --face outside >/dev/null; wall "$J" Int "8,0.25 8,11.75" >/dev/null; wall "$J" Int "8,6 19.75,6" >/dev/null
for r in "west room:3,6" "SE:14,3" "NE:14,9"; do "$P" room "$J" L1 "${r%:*}" --at "${r#*:}" "${K[@]}" >/dev/null; done
rooms() { "$P" takeoff "$J" > "$T/t.txt"; tr -s ' ' < "$T/t.txt" | grep -oE 'rooms [0-9]+ [0-9.,]+ SF'; }
is r1 "$(rooms)" "rooms 3 200.64 SF"
"$P" check "$J" > "$T/k.txt"; never r1 "$T/k.txt" "in no room"
"$P" room-line "$J" L1 --points "0.5,6 7.8125,6" "${K[@]}" > "$T/l.txt"
says r1 "$T/l.txt" "goes through west room's own point"; says r1 "$T/l.txt" "40.22 SF"; says r1 "$T/l.txt" "is in no room"
is r2 "$(rooms)" "rooms 3 160.42 SF"
"$P" check "$J" > "$T/k.txt"; says r2 "$T/k.txt" "L1: 40.22 SF at "; says r2 "$T/k.txt" "is in no room"
AT="$(grep -oE 'at [0-9.]+,[0-9.]+' "$T/k.txt" | head -1 | cut -c4- || true)"
"$P" room "$J" L1 nook --at "${AT:-3,9}" "${K[@]}" > "$T/n.txt" 2>&1 || { echo "FAIL r3: $(cat "$T/n.txt")"; FAILED=1; }
is r3 "$(rooms)" "rooms 4 200.64 SF"
"$P" check "$J" > "$T/k.txt"; never r3 "$T/k.txt" "in no room"

echo "== 3. A wall is missing only where one is (m1 to m3) =="
J="$T/m.json"; start "$J"; "$P" type "$J" floor S --thickness "4 in" "${K[@]}" >/dev/null; wall "$J" Ext "0,0 36,0 36,28 0,28" --closed --face outside >/dev/null; cp "$J" "$T/m2.json"
wall "$J" Int "14,14 36,14" >/dev/null; "$P" floor "$J" L1 S --walls "${K[@]}" > "$T/f.txt"
says m1 "$T/f.txt" "1,008 SF"; never m1 "$T/f.txt" "past the floor"; never m1 "$T/f.txt" "missing"
never m1 "$T/f.txt" "the line of the walls is taken from what it is called"; says m1 "$T/f.txt" "set <file> \"floor 1\" edge outside"
J="$T/m2.json"; wall "$J" Ext "35.75,0.25 41.75,0.25" >/dev/null; "$P" floor "$J" L1 S --walls "${K[@]}" > "$T/f.txt"
says m2 "$T/f.txt" "runs on 6 ft past the floor"; never m2 "$T/f.txt" "missing"
J="$T/m3.json"; start "$J"; "$P" type "$J" floor S --thickness "4 in" "${K[@]}" >/dev/null
wall "$J" Ext "36,28 0,28 0,0 36,0" >/dev/null; wall "$J" Int "14,0 14,28" >/dev/null; "$P" floor "$J" L1 S --walls "${K[@]}" > "$T/f.txt"
says m3 "$T/f.txt" "wall 1 and wall 3 run on 22 ft past the floor"; says m3 "$T/f.txt" "a wall is missing there"

echo "== 4. A partition is never outside face (o1 to o3) =="
J="$T/o.json"; start "$J"
wall "$J" Ext "0,0 36,0 36,20 24,20 24,28 0,28" --closed --face outside >/dev/null; wall "$J" Int "14,0 14,28" >/dev/null; wall "$J" Int "14,14 36,14" >/dev/null
"$P" type "$J" door D3 --width "3 ft" --height "6 ft 8 in" "${K[@]}" >/dev/null; "$P" type "$J" window W3 --width "3 ft" --height "4 ft" "${K[@]}" >/dev/null
for w in "wall 1" "wall 5" "wall 8"; do "$P" door "$J" "$w" D3 --offset "8 ft" --sill "0 ft" "${K[@]}" >/dev/null; done
for w in "wall 1:25" "wall 2:8" "wall 6:8"; do "$P" window "$J" "${w%:*}" W3 --offset "${w#*:} ft" --sill "3 ft" "${K[@]}" >/dev/null; done
"$P" takeoff "$J" > "$T/t.txt"; says o1 "$T/t.txt" "outside face, net 1,076.00 SF"
"$P" remove "$J" "wall 2" > "$T/g.txt"; "$P" takeoff "$J" > "$T/t.txt"
says o1 "$T/t.txt" "outside face, net 903.50 SF"; says o1 "$T/t.txt" "Ext: 5 walls, 107.50 LF; face 967.50 SF; net 903.50 SF, outside face"
says o1 "$T/t.txt" "Int: 2 walls, 48.81 LF; face 439.31 SF; net 419.31 SF, one face"
says o2 "$T/t.txt" "inside faces, net 1,471.50 SF"
says o3 "$T/g.txt" "The house is open where wall 2 was, 20 ft"

echo "== 5. What nothing is priced on, by name; a row opened (n1, n2) =="
NEW="$(grep -oE '[0-9]+ with no line items .*' "$T/c.txt" || true)"; echo "$NEW" > "$T/n.txt"; says n1 "$T/n.txt" "): wall 1 [wall-"
"$P" vif "$T/h.json" > "$T/v.txt"
for R in 1 4; do
  ROW="$(sed -n '2,$p' "$T/v.txt" | grep -E '^  [^ ]' | sed -n "${R}p")"
  ROWS="$(grep -oE '\$[0-9,.]+, [0-9]+ lines?' <<<"$ROW" | head -1)"; NAME="$(sed -E 's/^  (.*) \[[a-z]+-[0-9]+\] .*/\1/' <<<"$ROW")"
  "$P" vif "$T/h.json" --row "$R" > "$T/one.txt" 2>&1 || true
  says n2 "$T/one.txt" "$ROWS"
  is n2 "$(grep -cE '^    .*\$[0-9,.]+$' "$T/one.txt")" "$(grep -oE '[0-9]+ line' <<<"$ROWS" | grep -oE '[0-9]+')"
  is n2 "$(grep -E '^    .*\$[0-9,.]+$' "$T/one.txt" | grep -oE '[0-9,.]+$' | tr -d , | awk '{s+=$1} END {printf "%.2f", s}')" "$(grep -oE '^\$[0-9,.]+' <<<"$ROWS" | tr -d '$,')"
done
"$P" vif "$T/h.json" --row "$NAME" > "$T/two.txt" 2>&1 || true; says n2 "$T/two.txt" "$ROWS"
"$P" vif "$T/h.json" --row 9999 > "$T/no.txt" 2>&1 && { echo "FAIL n2: row 9999 was taken"; FAILED=1; }
says n2 "$T/no.txt" "the list has"

[ "$FAILED" = 0 ] || { echo "cornersstand: FAILED"; exit 1; }
echo "cornersstand: every figure and word is as worked by hand"
