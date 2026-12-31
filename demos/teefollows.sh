#!/usr/bin/env bash
# A moved wall takes the walls that end on it (contract 542B, call 542). The figures are worked by hand in demos/teefollows.md.
# Run from the repository root:  demos/teefollows.sh
# Every job, name and price is made up and lives in a temporary folder.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source taped)
FAILED=0
bad() { echo "FAIL $1"; FAILED=1; }
says() { if tr -s ' ' < "$2" | grep -qF -- "$3"; then printf '    %-4s %s\n' "$1" "$3"; else bad "$1: it does not say: $3"; sed -n '1,14s/^/      | /p' "$2" | cut -c1-240; fi; }
never() { if grep -qF -- "$3" "$2"; then bad "$1: it says: $3"; fi; }
refused() { local id="$1"; shift; cp "$2" "$T/kept.json"; if "$P" "$@" > "$T/out.txt" 2>&1; then bad "$id: taken: $*"; fi; cmp -s "$2" "$T/kept.json" && echo "    $id   the job as it was, byte for byte" || bad "$id: a refusal changed the job"; }
show() { "$P" show "$2" "$3" > "$T/show.txt"; says "$1" "$T/show.txt" "$4"; }
price() { "$P" estimate "$2" > "$T/est.txt"; says "$1" "$T/est.txt" "PRICE $3"; never "$1" "$T/est.txt" "left out"; }
# house <job> <the east wall's outside face> <how sure>
house() {
  local J="$1" E="$2" S=("${K[@]}"); [ "${3:-Known}" = Known ] || S=(--status "$3" --source sketch)
  local R="0,0 $E,0 $E,18 22,18 22,28 0,28"
  rm -f "$J"
  { "$P" new "$J" "Pine Lot (made up)"
    "$P" level "$J" Main --elevation "0 ft" --height "9 ft" "${S[@]}"
    "$P" type "$J" wall "Ext 2x6" --thickness "6 in" "${S[@]}"; "$P" type "$J" wall "Int 2x4" --thickness "4 1/2 in" "${S[@]}"
    "$P" wall "$J" Main "Ext 2x6" --points "$R" --closed --face outside --height "9 ft" "${S[@]}"
    "$P" wall "$J" Main "Int 2x4" --points "14,0 14,28" --height "9 ft" "${S[@]}"
    "$P" wall "$J" Main "Int 2x4" --points "14,14 ${4:-$E},14" --height "9 ft" "${S[@]}"
    "$P" type "$J" floor "Slab 4in" --thickness "4 in" "${S[@]}"; "$P" floor "$J" Main "Slab 4in" --walls "${S[@]}"
    "$P" room "$J" Main Living --at 7,8 "${S[@]}"; "$P" room "$J" Main Kitchen --at 24,7 "${S[@]}"
    [ -n "${4:-}" ] || "$P" room "$J" Main "Bed 1" --at 18,20 "${S[@]}"
    "$P" roof "$J" "Main roof" --points "$R" --pitch 6:12 --eave-height "9 ft" --overhang "1 ft" "${S[@]}"
    "$P" set "$J" job overhead 10 "${S[@]}"; "$P" set "$J" job profit 8 "${S[@]}"; } > "$T/drawn.txt"
}
# rate <job> <thing> <line> <how much> <$/SF>
rate() { "$P" line "$1" "$2" "$3" "$4" --cost-type material > /dev/null; "$P" set "$1" "$2" unit_cost "\$$5/SF" --line "$3" "${K[@]}" > /dev/null; }
priced() {
  local n
  for n in 1 2 3 4 5 6; do rate "$1" "wall $n" "Outside wall" "outside_length * height" 12; done
  for n in 7 8; do rate "$1" "wall $n" Partition "plan_length * height" 7; done
  for n in Living Kitchen "Bed 1"; do rate "$1" "$n" Hardwood floor_area 8; done
  rate "$1" "floor 1" Slab plan_area 6; rate "$1" "Main roof" Roofing surface_area 4
}
J="$T/j.json"

echo "== 1. The wall 4 ft east and back, by hand (b1 to b3) =="
house "$J" 34; priced "$J"; cp "$J" "$T/drawn.json"
price b1 "$J" '$37,695.61'
show b1 "$J" Kitchen "floor area 257.0977 SF"; show b1 "$J" "Bed 1" "floor area 137.0977 SF"
"$P" move "$J" "wall 2" --by "4 ft east" "${K[@]}" > "$T/out.txt"
says b2 "$T/out.txt" "wall 8 followed: 4 ft longer, 24 ft, was 20 ft"
says b2 "$T/out.txt" 'the price was $37,695.61 and is $40,591.68'
price b2 "$J" '$40,591.68'
show b2 "$J" Kitchen "floor area 310.3477 SF"; show b2 "$J" "Bed 1" "floor area 150.3477 SF"
"$P" export estimate "$J" "$T/e.csv" > /dev/null
for a in ,2482.78,Known ,1202.78,Known ,2875.50,Known; do says b2 "$T/e.csv" "$a"; done
never b2 "$T/e.csv" Unknown; never b2 "$T/e.csv" Assumed
"$P" takeoff "$J" > "$T/tk.txt"; says b2 "$T/tk.txt" "Kitchen: 23 ft 3 3/4 in × 13 ft 3 3/4 in clear"; never b2 "$T/tk.txt" "stops"
"$P" check "$J" > "$T/ck.txt"; never b2 "$T/ck.txt" "!"; never b2 "$T/ck.txt" NOTE
"$P" move "$J" "wall 2" --by "4 ft west" "${K[@]}" > "$T/out.txt"
says b3 "$T/out.txt" "wall 8 followed: 4 ft shorter, 20 ft, was 24 ft"
says b3 "$T/out.txt" 'the price was $40,591.68 and is $37,695.61'
price b3 "$J" '$37,695.61'
python3 -I - "$T/drawn.json" "$J" <<'PY' && echo "    b3   the job file as drawn, but for where each value is from" || bad "b3: the job file is not as it was"
import json, sys
def plain(x):
    if isinstance(x, dict): return {k: plain(v) for k, v in x.items() if k != "source"}
    return [plain(v) for v in x] if isinstance(x, list) else x
a, b = (plain(json.load(open(p))) for p in sys.argv[1:3])
sys.exit(a != b)
PY

echo "== 2. By the program's own assemblies, against the house drawn so (b4) =="
built() {
  house "$1" "$2"
  { "$P" import assemblies "$1" starter
    "$P" set "$1" "Ext 2x6" priced_as "Exterior wall, 2x6, lap siding"; "$P" set "$1" "Int 2x4" priced_as "Interior partition, 2x4"
    "$P" set "$1" rooms priced_as "Room, hardwood floor"; "$P" set "$1" roofs priced_as "Asphalt shingle roof, whole roof"
    "$P" export prices "$1" "$T/p.csv"; } > /dev/null
  # Every material at a price of its own: $1.25 for the first, 25 cents more for each after it.
  python3 -I - "$T/p.csv" "$T/q.csv" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1], newline="", encoding="utf-8")))
for i, r in enumerate(rows[1:], 1):
    r += [""] * (10 - len(r))
    r[2], r[3], r[4], r[5] = "$%.2f" % (1 + i * 0.25), "Made-up yard", "Known", "a made-up quote"
csv.writer(open(sys.argv[2], "w", newline="", encoding="utf-8")).writerows(rows)
PY
  "$P" import prices "$1" "$T/q.csv" > /dev/null
}
total() { "$P" export estimate "$1" "$T/e.csv" > /dev/null; python3 -I - "$T/e.csv" <<'PY'
import csv, sys
rows = list(csv.DictReader(open(sys.argv[1], newline="", encoding="utf-8")))
known = [float(r["Amount"].replace(",", "").replace("$", "")) for r in rows if r["Element"].startswith(("wall", "Kitchen", "Bed", "Living", "Main roof")) and r["Amount"]]
print(len(known), "%.2f" % sum(known), sum(r["How sure"] == "Unknown" for r in rows))
PY
}
built "$T/a.json" 34; built "$T/long.json" 38
WAS="$(total "$T/a.json")"; WANT="$(total "$T/long.json")"
"$P" move "$T/a.json" "wall 2" --by "4,0" "${K[@]}" > "$T/out.txt"; GOT="$(total "$T/a.json")"
[ "$GOT" = "$WANT" ] && [ "$GOT" != "$WAS" ] && echo "    b4   lines with an amount, their sum, lines with none: $GOT, as the house drawn so" || bad "b4: moved it reads $GOT, drawn so $WANT"
"$P" move "$T/a.json" "wall 2" --by "-4,0" "${K[@]}" > "$T/out.txt"; GOT="$(total "$T/a.json")"
[ "$GOT" = "$WAS" ] && echo "    b4   and back: $GOT, as it was" || bad "b4: moved back it reads $GOT, it was $WAS"

echo "== 3. A door in the partition (d1 to d3) =="
cp "$T/drawn.json" "$J"; "$P" type "$J" door 2868 --width "2 ft 8 in" --height "6 ft 8 in" "${K[@]}" > /dev/null
"$P" door "$J" "wall 8" 2868 --offset "17 ft" --sill "0 ft" "${K[@]}" > /dev/null
refused d2 move "$J" "wall 2" --by "1 ft 6 in west" "${K[@]}"
says d2 "$T/out.txt" "in wall 8 would be 4 in inside wall 2. Move it alone, or move the opening first"
refused d3 move "$J" "wall 2" --by "2 ft west" "${K[@]}"
says d3 "$T/out.txt" "would no longer lie within wall 8, which would be 18 ft long"
"$P" move "$J" "wall 2" --by "4 ft east" "${K[@]}" > "$T/out.txt"; says d1 "$T/out.txt" "wall 8 followed: 4 ft longer, 24 ft, was 20 ft"
show d1 "$J" "door 1" "center, along the wall 17 ft"

echo "== 4. A wall that cannot follow (t1, t2) =="
cp "$T/drawn.json" "$J"; "$P" wall "$J" Main "Int 2x4" --points "24,4 34,9" --height "9 ft" "${K[@]}" > /dev/null
refused t1 move "$J" "wall 2" --by "4 ft east" "${K[@]}"
says t1 "$T/out.txt" "the move is not made: wall 9 ends on wall 2 at a slant, and its end would leave its own line. Remove wall 9 first and draw it again after, or move wall 2 alone"
cp "$T/drawn.json" "$J"; "$P" wall "$J" Main "Int 2x4" --points "31,5 34,5" --height "9 ft" "${K[@]}" > /dev/null
refused t2 move "$J" "wall 2" --by "3 ft west" "${K[@]}"
says t2 "$T/out.txt" "the move is not made: wall 9 ends on wall 2 and would shrink to nothing. Move wall 2 less, or remove wall 9 first"

echo "== 5. The field's sheet, and a copy that came back (f1, c1) =="
house "$J" 34 Assumed; "$P" export field-sheet "$J" "$T/sheet.csv" > /dev/null
python3 -I - "$T/sheet.csv" "$T/west.csv" "$T/south.csv" <<'PY'
import csv, sys
for out, ref, found in [(sys.argv[2], "10 wall line", "same"), (sys.argv[3], "5 wall line", "38 ft")]:
    rows = list(csv.reader(open(sys.argv[1], newline="", encoding="utf-8")))
    hit = [r for r in rows if len(r) > 9 and r[9] == ref]
    assert len(hit) == 1, ref
    hit[0][6], hit[0][7] = found, "JM"
    csv.writer(open(out, "w", newline="", encoding="utf-8")).writerows(rows)
PY
"$P" import field-sheet "$J" "$T/west.csv" > "$T/out.txt" 2>&1 || bad "f1: the west wall refused"
"$P" import field-sheet "$J" "$T/south.csv" > "$T/out.txt" 2>&1 || bad "f1: the south wall refused"
says f1 "$T/out.txt" "wall 2 moved 4 ft east"; says f1 "$T/out.txt" "wall 8 followed: 4 ft longer, 24 ft, was 20 ft"
show f1 "$J" Kitchen "310.3477 SF"; show f1 "$J" "Bed 1" "150.3477 SF"
cp "$T/drawn.json" "$J"; "$P" copy "$J" "$T/copy.json" --for "Oak Framing" > /dev/null
"$P" move "$T/copy.json" "wall 2" --by "4 ft east" "${K[@]}" > /dev/null
"$P" take "$J" "$T/copy.json" --only "wall 2" > "$T/out.txt" 2>&1 || bad "c1: refused"
show c1 "$J" "wall 8" "length 24 LF"; price c1 "$J" '$40,591.68'

echo "== 6. A gap already drawn (g1, g2), and the samples (s1) =="
house "$J" 34 Known 30
"$P" check "$J" > "$T/ck.txt"; says g1 "$T/ck.txt" "NOTE: wall 8 stops 3 ft 6 in short of wall 2"
"$P" takeoff "$J" > "$T/tk.txt"; says g1 "$T/tk.txt" "NOTE: wall 8 stops 3 ft 6 in short of wall 2"
cp "$T/drawn.json" "$J"; "$P" wall "$J" Main "Int 2x4" --points "14,6 24,6" --height "9 ft" "${K[@]}" > /dev/null
"$P" check "$J" > "$T/ck.txt"; never g2 "$T/ck.txt" "short of"; echo "    g2   a wing wall 9 ft 6 in off is not named"
for s in sample:eb238df5e295339f house:5171ff12de54aec6 sixteen:3c22b2aa849db36e; do
  rm -f "$T/s.json"; "$P" "${s%%:*}" "$T/s.json" > /dev/null; h="$(sha256sum "$T/s.json" | cut -c1-16)"
  [ "$h" = "${s##*:}" ] && echo "    s1   ${s%%:*} saves as before, $h" || bad "s1: ${s%%:*} saves $h, it was ${s##*:}"
  "$P" check "$T/s.json" > "$T/ck.txt"; never s1 "$T/ck.txt" "short of"
done

[ "$FAILED" = 0 ] || { echo "teefollows: FAILED"; exit 1; }
echo "teefollows: every figure and word is as worked by hand"
