#!/usr/bin/env bash
# A tape reads the face the wall is listed by (contract 538A, call 538). The figures are worked by hand in demos/tapeface.md.
# Run from the repository root:  demos/tapeface.sh
# Every job is made up and lives in a temporary folder.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
S=(--status Assumed --source sketch)
FAILED=0
bad() { echo "FAIL $1"; FAILED=1; }
says() { if tr -s ' ' < "$2" | grep -qF -- "$3"; then printf '    %-4s %s\n' "$1" "$3"; else bad "$1: it does not say: $3"; sed 's/^/      | /' "$2" | cut -c1-260 | head -14; fi; }
never() { if grep -qF -- "$3" "$2"; then bad "$1: it still says: $3"; fi; }
tape() { "$P" measure "$2" "$3" "$4" "$5" --source tape > "$T/out.txt" 2>&1 || bad "$1: refused: $(head -c 300 "$T/out.txt")"; }
refused() { local id="$1"; shift; cp "$2" "$T/kept.json"; if "$P" "$@" > "$T/out.txt" 2>&1; then bad "$id: taken: $*"; fi; cmp -s "$2" "$T/kept.json" || bad "$id: a refusal changed the job"; }
price() { "$P" estimate "$2" > "$T/est.txt"; says "$1" "$T/est.txt" "$3"; }
where() { "$P" show "$2" "$3" > "$T/show.txt"; says "$1" "$T/show.txt" "$4"; }
start() {
  rm -f "$1"; "$P" new "$1" "Taped (made up)" >/dev/null
  "$P" level "$1" L1 --elevation "0 ft" --height "9 ft" "${S[@]}" >/dev/null
  "$P" type "$1" wall E --thickness "6 in" "${S[@]}" >/dev/null
}
priced() {
  "$P" line "$1" "wall 1" Siding "100 SF" --cost-type material "${S[@]}" >/dev/null
  "$P" set "$1" "wall 1" quantity "outside_length * height" --line Siding "${S[@]}" >/dev/null
  "$P" set "$1" "wall 1" unit_cost '$10/SF' --line Siding "${S[@]}" >/dev/null
  "$P" set "$1" job-0001 overhead 0 "${S[@]}" >/dev/null; "$P" set "$1" job-0001 profit 0 "${S[@]}" >/dev/null
}
open() { start "$1"; "$P" wall "$1" L1 E --points "0,0 36,0 36,28" --face outside --side left --height "9 ft" "${S[@]}" >/dev/null; priced "$1"; }
box() {
  start "$1"; "$P" wall "$1" L1 E --points "0,0 36,0 36,28 0,28" --closed --face outside --height "9 ft" "${S[@]}" >/dev/null; priced "$1"
  "$P" type "$1" door D --width "3 ft" --height "7 ft" "${S[@]}" >/dev/null
}
J="$T/j.json"

echo "== 1. Walls taped at what they were drawn (a1, a2) =="
for how in open box; do
  id=a1; [ "$how" = open ] || id=a2
  "$how" "$J"; price $id "$J" '$3,240.00'
  "$P" show "$J" "wall 1" | grep "wall line" > "$T/was.txt"
  tape $id "$J" "wall 1" "wall line" "36 ft"
  says $id "$T/out.txt" "36' 0\" on its outside face, measured"; never $id "$T/out.txt" "moved"
  says $id "$T/out.txt" 'the price is $3,240.00, as it was'
  tape $id "$J" "wall 2" "wall line" "28 ft"; says $id "$T/out.txt" "28' 0\" on its outside face, measured"
  price $id "$J" '$3,240.00'
  where $id "$J" "wall 1" "outside length 36 LF"; where $id "$J" "wall 2" "outside length 28 LF"
done

echo "== 2. Walls taped at another length (a3 to a5) =="
open "$J"; tape a3 "$J" "wall 1" "wall line" "36 ft 6 in"
says a3 "$T/out.txt" "moved 6 in"; says a3 "$T/out.txt" 'the price was $3,240.00 and is $3,285.00'
where a3 "$J" "wall 1" "outside length 36.5 LF"
box "$J"; refused a4 measure "$J" "wall 1" "wall line" "36 ft 6 in" --source tape
says a4 "$T/out.txt" "reads 36' 6\" on its outside face and is drawn 36' 0\""; says a4 "$T/out.txt" "wall 4, 6 in west, or wall 2, 6 in east"
tape a4 "$J" "wall 4" "wall line" same; tape a4 "$J" "wall 1" "wall line" "36 ft 6 in"
says a4 "$T/out.txt" "wall 2 moved 6 in east"; says a4 "$T/out.txt" 'the price was $3,240.00 and is $3,285.00'
open "$J"; tape a5 "$J" "wall 1" "wall line" "35 ft 9 in"; says a5 "$T/out.txt" 'the price was $3,240.00 and is $3,217.50'

echo "== 3. The field's sheet (s1 to s3) =="
box "$J"; "$P" door "$J" "wall 1" D --offset "20 ft" --sill "0 ft" "${S[@]}" > "$T/drawn.txt"
says s1 "$T/drawn.txt" "20 ft 3 in from the outside corner"
"$P" export field-sheet "$J" "$T/sheet.csv" >/dev/null
says s1 "$T/sheet.csv" "south wall, 36 ft on its outside face, 27 ft 6 in on center from the north wall"
says s1 "$T/sheet.csv" "write its length as taped on its outside face"
says s1 "$T/sheet.csv" "Measure its center, from the outside corner at its west end, with its unit."
says s1 "$T/sheet.csv" "20 ft 3 in"
fill() { python3 -I - "$T/sheet.csv" "$T/$1.csv" "${@:2}" <<'PY'
import csv, sys
rows = list(csv.reader(open(sys.argv[1], newline="", encoding="utf-8")))
want = dict(a.split("=", 1) for a in sys.argv[3:])
for r in rows[1:]:
    for key, found in want.items():
        name, value = key.split("|")
        if len(r) > 9 and r[9].endswith(" " + value) and (r[1] == name or r[1].startswith(name + ":") or name in r[0].split(", ") or r[1].startswith(name + " ")):
            r[6], r[7] = found, "JM"; want[key] = None
assert all(v is None for v in want.values()), want
csv.writer(open(sys.argv[2], "w", newline="", encoding="utf-8")).writerows(rows)
PY
}
AS=("wall 1|wall line=36 ft" "wall 2|wall line=28 ft" "door 1|center, along the wall=20 ft 3 in")
fill good "${AS[@]}"; fill mixed "${AS[@]}" "wall 3|wall line=36 ft 6 in"
cp "$J" "$T/two.json"
"$P" import field-sheet "$J" "$T/good.csv" > "$T/out.txt" 2>&1 || bad "s2: refused"
says s2 "$T/out.txt" "3 values were measured"; never s2 "$T/out.txt" "and is \$"; price s2 "$J" '$3,240.00'
where s2 "$J" "door 1" "center, along the wall 20 ft"
"$P" import field-sheet "$T/two.json" "$T/mixed.csv" > "$T/out.txt" 2>&1 || true
says s3 "$T/out.txt" "3 rows taken, 1 not taken."; says s3 "$T/out.txt" "wall 3 reads 36' 6\" on its outside face"; price s3 "$T/two.json" '$3,240.00'
# What the tape read is kept with the wall, beside the length of the line it stands for.
says s3 "$T/two.json" "wall line measured 35' 6\\\" (36' 0\\\" on its outside face, measured in the field by JM"

echo "== 4. A door's place (d1 to d6) =="
box "$J"; "$P" door "$J" "wall 1" D --offset "20 ft" --sill "0 ft" "${S[@]}" >/dev/null
tape d1 "$J" "door 1" "center, along the wall" "20 ft 3 in"
says d1 "$T/out.txt" "center, from the outside corner at its west end, is 20 ft 3 in, measured (it was 20 ft 3 in"
where d1 "$J" "door 1" "center, along the wall 20 ft"
tape d2 "$J" "door 1" "center, along the wall" "21 ft 3 in"; where d2 "$J" "door 1" "center, along the wall 21 ft"
refused d6 measure "$J" "door 1" "center, along the wall" "34 ft 3 in" --source tape
says d6 "$T/out.txt" "its center can be 33 ft 9 in along the wall at most, 34 ft from the outside corner"
door() { box "$J"; "$P" door "$J" "wall 1" D --offset "$2" --sill "0 ft" "${S[@]}" > "$T/out.txt" 2>&1 || bad "$1: refused at $2"; }
box "$J"; refused d3 door "$J" "wall 1" D --offset "34 ft" --sill "0 ft" "${S[@]}"
says d3 "$T/out.txt" "its center can be 33 ft 9 in along the wall at most, 34 ft from the outside corner"
refused d4 door "$J" "wall 1" D --offset "33 ft 10 in" --sill "0 ft" "${S[@]}"; door d4 "33 ft 9 in"
box "$J"; refused d5 door "$J" "wall 1" D --offset "1 ft 8 in" --sill "0 ft" "${S[@]}"
says d5 "$T/out.txt" "its center can be 1 ft 9 in along the wall at least, 2 ft from the outside corner"; door d5 "1 ft 9 in"

[ "$FAILED" = 0 ] || { echo "tapeface: FAILED"; exit 1; }
echo "tapeface: every figure and word is as worked by hand"
