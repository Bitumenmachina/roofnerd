#!/usr/bin/env bash
# A file is not opened as though it were whole (call 543, contract 543I; demos/notwhole.md has the figures by hand). Everything is made up
# and lives in a temporary folder. Every point is checked and what failed is counted. Run from the repository root:  demos/notwhole.sh
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source "made-up")
BAD=0
ok() { printf 'ok    %-4s %s\n' "$1" "$2"; }
no() { printf 'FAIL  %-4s %s\n' "$1" "$2"; BAD=$((BAD + 1)); }
says() { if grep -qF -- "$3" <<<"$2"; then ok "$1" "$3"; else no "$1" "not said: $3"; fi; }
lacks() { if grep -qF -- "$3" <<<"$2"; then no "$1" "said: $3"; else ok "$1" "(not said: $3)"; fi; }
is() { if [ "$2" = "$3" ]; then ok "$1" "$4: $2"; else no "$1" "$4: $2, by hand $3"; fi; }

"$P" sixteen "$T/job.json" >/dev/null
"$P" export ifc "$T/job.json" "$T/whole.ifc" >/dev/null
number() { grep -E "^#[0-9]+=$1\(" "$T/whole.ifc" | grep -F "'$2'" | head -1 | grep -oE '^#[0-9]+'; }
WALL="$(number IFCWALL "south wall")"; DOOR="$(number IFCDOOR "front door")"
grep -v "^$WALL=" "$T/whole.ifc" > "$T/wall.ifc"; grep -v "^$DOOR=" "$T/whole.ifc" > "$T/door.ifc"

echo "== 1. The BIM file with a line cut out of it =="
into() { "$P" new "$T/$1.json" "Brought in (not a real job)" >/dev/null; "$P" import ifc "$T/$1.json" "$T/$1.ifc" "${A[@]}" 2>&1 | sed -n '1,30p'; }
# The four are read at once, each into a job of its own.
cp "$T/job.json" "$T/own.json"
for m in whole wall door; do into $m > "$T/$m.said" & done
"$P" import ifc "$T/own.json" "$T/wall.ifc" "${A[@]}" > "$T/own.said" 2>&1 &
wait
WHOLE="$(cat "$T/whole.said")"; CUT="$(cat "$T/wall.said")"; NODOOR="$(cat "$T/door.said")"; OWN="$(cat "$T/own.said")"
SAID="7 lines point at $WALL, which is not in the file: the file is cut or damaged. They say it was a wall"
says b1 "$CUT" "$SAID"
is b2 "$(sed -n 2p <<<"$CUT" | sed 's/^ *//')" "$SAID" "said first, under the file's name"
says b3 "$CUT" "    19 walls"
says b4 "$NODOOR" "4 lines point at $DOOR, which is not in the file: the file is cut or damaged. They say it was a door"
says b5 "$NODOOR" "    8 doors"
lacks b6 "$WHOLE" "cut or damaged"
says b7 "$WHOLE" "    20 walls"; says b8 "$WHOLE" "    9 doors"
is b9 "$(sed -n 2p <<<"$OWN" | sed 's/^ *//')" "$SAID" "read against its own job, said first"
lacks b10 "$OWN" "--take-out"

echo "== 2. The job file =="
sed 's/"dataVersion": "1.0.0"/"dataVersion": "9.0.0"/' "$T/job.json" > "$T/newer.json"; cp "$T/newer.json" "$T/newer.was"
for verb in check estimate; do
  if OUT="$("$P" $verb "$T/newer.json" 2>&1)"; then no "j1" "$verb opened it"; else ok j1 "$verb refuses it"; fi
  says j2 "$OUT" "it was saved by a newer version (9.0.0; this one reads 1.0.0): open it with that version. Nothing was changed"
done
if "$P" set "$T/newer.json" "south wall" height "9 ft" "${A[@]}" >/dev/null 2>&1; then no j3 "a change was taken"; else ok j3 "a change is refused"; fi
if cmp -s "$T/newer.json" "$T/newer.was"; then ok j4 "the file is as it was"; else no j4 "the file was changed"; fi
python3 -I - "$T" <<'PY'
import json, sys
t = sys.argv[1]
job = json.load(open(t + "/job.json")); del job["schemas"]; json.dump(job, open(t + "/list.json", "w"))
job = json.load(open(t + "/job.json"))
wall = next(p for e in job["data"] for n, p in e.get("children", {}).items() if n == "south wall")
job["data"] = [e for e in job["data"] if e["path"] != wall]; json.dump(job, open(t + "/nowall.json", "w"))
PY
OUT="$("$P" estimate "$T/list.json" 2>"$T/err")"
is j5 "$(tail -1 <<<"$OUT")" "$("$P" estimate "$T/job.json" | tail -1)" "it opens at the same price"
GONE="its own list of what it holds is gone: the file was cut or changed outside this program. What is here was read"
is j6 "$(grep -cF -- "$GONE" "$T/err")" 1 "and says the list is gone, once"
says j7 "$("$P" check "$T/list.json" 2>&1)" "$GONE"
lacks j8 "$("$P" estimate "$T/job.json" 2>&1)" "list of what it holds"
OUT="$("$P" estimate "$T/nowall.json" 2>&1)"
says j9 "$OUT" 'has a wall, "south wall", that is not in the file'
says j10 "$OUT" "Open the recovery copy beside it (its name ends .recovery) or an earlier copy"
lacks j11 "$OUT" "child"; lacks j12 "$OUT" "level-0"

echo "== 3. The job's workbook with a cell emptied, and a name respelled =="
"$P" sixteen "$T/s.json" --assembled >/dev/null
"$P" export database "$T/s.json" "$T/db" >/dev/null
python3 -I - "$T" <<'PY'
import csv, os, shutil, sys
t = sys.argv[1]
for name, heading, to in [("price", "Price", ""), ("sure", "How sure", ""), ("name", "Material", "Gravel base 4in"), ("same", None, None)]:
    shutil.copytree(t + "/db", t + "/" + name)
    path = t + "/" + name + "/prices.csv"
    rows = list(csv.reader(open(path, newline="")))
    row = next(r for r in rows if r[0] == "Gravel base, 4 in")
    assert rows.index(row) == 1 and row[2] == "38", row
    if heading: row[rows[0].index(heading)] = to
    csv.writer(open(path, "w", newline="")).writerows(rows)
PY
for w in price sure name same; do { cp "$T/s.json" "$T/back-$w.json"; "$P" import database "$T/back-$w.json" "$T/$w" > "$T/back-$w.said" 2>&1; } & done
wait
back() { cat "$T/back-$1.said"; }
OUT="$(back price)"
says w1 "$OUT" "row 2: Gravel base, 4 in: its price is empty; for no price, write Unknown. Left as it was"
says w2 "$OUT" "in all: 0 set; 1 row refused"
if cmp -s "$T/s.json" "$T/back-price.json"; then ok w3 "the job is as it was, \$38 with it"; else no w3 "the job was changed"; fi
says w4 "$(back sure)" 'row 2: Gravel base, 4 in: "How sure" is blank: left as it was'
OUT="$(back name)"
says w5 "$OUT" 'row 2: "Gravel base 4in" is read as Gravel base, 4 in: its name was not changed'
if cmp -s "$T/s.json" "$T/back-name.json"; then ok w6 "the job is as it was"; else no w6 "the job was changed"; fi
OUT="$(back same)"
is w7 "$(grep -oF 'Subfloor' <<<"$(grep -F 'the same as the job already has: 128' <<<"$OUT")" | wc -l | tr -d ' ')" 1 "Subfloor named, of its 4 rows"
lacks w8 "$OUT" "the tab Items"
says w9 "$OUT" "the tab Assemblies: 298 rows, the same as the job already has: 298"
lacks w10 "$OUT" "left as it was"

echo "== 4. A scale unlike any floor plan's =="
cp demos/plans/made-up-plan.pdf demos/plans/made-up-plan.png "$T/"
"$P" new "$T/p.json" "Scale (not a real job)" >/dev/null
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }
L="$(made "$("$P" level "$T/p.json" ground --elevation "0 ft" --height "8 ft" "${A[@]}")")"
D="$(made "$("$P" drawing "$T/p.json" "$L" "A-1" --file "$T/made-up-plan.pdf" "${A[@]}")")"
G="$(made "$("$P" drawing "$T/p.json" "$L" "A-2" --file "$T/made-up-plan.png" "${A[@]}")")"
at() { "$P" calibrate "$T/p.json" "$D" --from 126,90 --to 666,90 --distance "$1" "${A[@]}" 2>&1; }
OUT="$(at "3 ft")"
says c1 "$OUT" "is not a scale drawings are made at"
says c2 "$OUT" "the nearest a floor plan is drawn at is 1/2\" = 1'-0\", which is 15' 0\" between the two points"
OUT="$(at "30 in")"
says c3 "$OUT" "3\" = 1'-0\" is a detail's scale, not a floor plan's"
says c4 "$OUT" "1/2\" = 1'-0\", which is 15' 0\" between"
OUT="$(at "300 ft")"
says c5 "$OUT" "1\" = 40' 0\" is a site plan's scale, not a floor plan's"
says c6 "$OUT" "1/16\" = 1'-0\", which is 120' 0\" between"
says c7 "$("$P" drawings "$T/p.json" 2>&1)" "300 ft"
OUT="$(at "30 ft")"
says c8 "$OUT" "1/4\" = 1'-0\""; lacks c9 "$OUT" "caution"
pic() { "$P" calibrate "$T/p.json" "$G" --from 252,180 --to 1332,180 --distance "$1" "${A[@]}" 2>&1; }
says c10 "$(pic "3 ft")" "caution: a floor plan's sheet covers 22 ft to 768 ft"
lacks c11 "$(pic "30 ft")" "caution"

echo "== 5. The two samples are what they were =="
HOUSE="$(sed -nE 's/^HOUSE=([0-9a-f]+).*/\1/p' tools/check.sh)"
is s1 "$(sha256sum "$T/job.json" | cut -c1-16)" "$HOUSE" "the sample whole house"
"$P" check "$T/s.json" >/dev/null && ok s2 "the assembled sample is what saving it writes" || no s2 "the assembled sample"

echo
[ "$BAD" = 0 ] && echo "notwhole: every point passed" || { echo "notwhole: $BAD failed"; exit 1; }
