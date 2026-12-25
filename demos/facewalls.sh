#!/usr/bin/env bash
# A plan drawn with both faces of its walls and no border is found (DECISIONS.md call 461 point 2).
# Run from the root:  demos/facewalls.sh
# Written before the mend, from demos/facewalls.md, where every figure is worked by hand. Four made-up sheets
# (demos/facewalls.py), each brought into an empty job, scaled from the house's south line (40 ft), and its walls
# asked for. Each line f1 to f6 says PASS or FAIL with what it read. Python 3, standard library only.
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source "made-up sheet")
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }

for s in bare border double shell; do
  python3 demos/facewalls.py "$s" "$T/$s.pdf" || { echo "FAIL: the $s sheet was not drawn"; exit 1; }
  J="$T/$s.json"
  "$P" new "$J" "A made-up house (not a real job)" >/dev/null || { echo "FAIL: no job"; exit 1; }
  L=$(made "$("$P" level "$J" "First floor" --elevation "0 ft" --height "9 ft" "${A[@]}")")
  D=$(made "$("$P" drawing "$J" "$L" "Made-up plan" --file "$T/$s.pdf" "${A[@]}")")
  "$P" calibrate "$J" "$D" --from "36,126" --to "756,126" --distance "40 ft" "${A[@]}" >/dev/null || { echo "FAIL: the scale was not set"; exit 1; }
  "$P" find-walls "$J" "$D" > "$T/$s.txt" 2>&1 || { echo "FAIL: find-walls on the $s sheet"; cat "$T/$s.txt"; exit 1; }
  echo "=== $s"; cat "$T/$s.txt"
  if [ "$s" = bare ]; then "$P" find-walls "$J" "$D" --lay > "$T/lay.txt" 2>&1; echo "=== bare, laid"; cat "$T/lay.txt"; fi
done
echo "=== the checks"

python3 - "$T" <<'PY'
import json, re, sys
T = sys.argv[1]
LEN = r"(-?\d+' \d+(?: \d+/\d+)?\")"
def inches(t):
    m = re.fullmatch(r"(-?)(\d+)' (\d+)(?: (\d+)/(\d+))?\"", t)
    n = int(m[2]) * 12 + int(m[3]) + (int(m[4]) / int(m[5]) if m[4] else 0)
    return -n if m[1] else n
def read(s):
    text = open(f"{T}/{s}.txt").read()
    walls = [(inches(m[5]), inches(m[6]), "in doubt" in m[7]) for m in
             re.finditer(r"^\s+wall \d+: from " + LEN + " east, " + LEN + " north to " + LEN + " east, " + LEN + " north, " + LEN + " long, " + LEN + r" thick(.*(?:\n\s+in doubt.*)?)", text, re.M)
             for m in [[None, *m.groups()]]]
    n = re.search(r"(\d+) lines? \(the sheet's border\)", text)
    b = re.search(r"(\d+) lines? inside 1 box", text)
    return text, sorted(walls), int(n[1]) if n else 0, int(b[1]) if b else 0
bad = 0
def check(what, got, want):
    global bad
    ok = got == want; bad += not ok
    print(f"{'PASS' if ok else 'FAIL'} {what}: program {got}, by hand {want}")
OUT = [(23*12+6, 6.0, False)] * 2 + [(39*12+6, 6.0, False)] * 2
HAND = sorted(OUT + [(23*12+6, 4.5, False)])
text, w, border, _ = read("bare")
check("f1 bare, the walls (inches long, inches thick, in doubt)", w, HAND)
check("f2 bare, lines called the border; the walls close", (border, "every end meets another wall" in text), (0, True))
_, w, border, boxed = read("border")
check("f3 border, the walls, the border's lines, the title block's", (w, border, boxed), (HAND, 4, 6))
_, w, border, boxed = read("double")
check("f4 double border, the walls, the border's lines, the title block's", (w, border, boxed), (HAND, 8, 6))
text, w, border, _ = read("shell")
check("f5 shell, the walls, each in doubt, and why", (w, border, text.count("it may be the sheet's border drawn with two lines")), (sorted((a, b, True) for a, b, _ in OUT), 0, 4))
laid = open(f"{T}/lay.txt").read()
m = re.search(r"laid on First floor: (\d+) walls, .*each Assumed", laid)
rows = [e["attributes"]["pl::wall"] for e in json.load(open(f"{T}/bare.json"))["data"] if "pl::wall" in e["attributes"]]
known = [r for r in rows if '"Known"' in json.dumps(r)]
check("f6 bare, walls laid Assumed as said, in the job, any Known", (int(m[1]) if m else 0, len(rows), len(known)), (5, 5, 0))
sys.exit(1 if bad else 0)
PY
