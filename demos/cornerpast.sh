#!/usr/bin/env bash
# Corners where a wall runs on past one (contract 542C, call 542).
# Run from the repository root:  demos/cornerpast.sh
# The jobs and every figure are made up and live in a temporary folder. The figures are worked by hand in demos/cornerpast.md.
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
FAILED=0
says() { if tr -s ' ' < "$2" | grep -qF -- "$3"; then printf '    %-4s %s\n' "$1" "$3"; else echo "FAIL $1: it does not say: $3"; sed 's/^/      | /' "$2" | head -40 | cut -c1-220; FAILED=1; fi; }
never() { if tr -s ' ' < "$2" | grep -qF -- "$3"; then echo "FAIL $1: it still says: $3"; FAILED=1; else printf '    %-4s never: %s\n' "$1" "$3"; fi; }
is() { if [ "$2" = "$3" ]; then printf '    %-4s %s\n' "$1" "$3"; else echo "FAIL $1: by hand $3, the program has: $2"; FAILED=1; fi; }
start() { "$P" new "$1" "Past a corner (not a real job)" >/dev/null; "$P" level "$1" L1 --elevation "0 ft" --height "9 ft" "${K[@]}" >/dev/null; "$P" type "$1" wall Ext --thickness "6 in" "${K[@]}" >/dev/null; }
wall() { local f="$1" p="$2"; shift 2; "$P" wall "$f" L1 Ext --points "$p" --height "9 ft" "$@" "${K[@]}" >/dev/null; }
board() { local f="$1" w; shift; for w in "$@"; do "$P" line "$f" "wall $w" "Corner boards" corner_board_length --cost-type material >/dev/null; "$P" set "$f" "wall $w" unit_cost 5.00 --line "Corner boards" "${K[@]}" >/dev/null; done; }
# Each wall's boards, in the order the estimate lists them.
boards() { grep -E '^  Corner boards' "$1" | head -4 | sed -E 's/^  Corner boards[^~0-9U]*(, 5\/4 x 6 cedar +)?[~ ]*([0-9.]+ LF|Unknown).*/\2/' | paste -sd'|'; }
cost() { grep -E '^  Job cost' "$1" | grep -oE '\$[0-9,.]+' | head -1; }
corners() { "$P" trim "$1" > "$T/trim.txt"; for w in 1 2 3 4; do grep -E "wall $w \[wall-[0-9]+\]: outside corners" "$T/trim.txt" | grep -oE 'corners [0-9]+|corners [Uu]nknown' | cut -d' ' -f2; done | paste -sd'|'; }

echo "== 1. Four walls, the south one 4 ft past its corner (p1 to p3) =="
J="$T/past.json"; start "$J"; for w in "0,0 44,0" "40,0 40,28" "40,28 0,28" "0,28 0,0"; do wall "$J" "$w"; done; board "$J" 1 2 3 4
"$P" estimate "$J" > "$T/e.txt"
is p1 "$(corners "$J")" "1|1|2|2"; is p1 "$(boards "$T/e.txt")" "9.00 LF|9.00 LF|18.00 LF|18.00 LF"; is p1 "$(cost "$T/e.txt")" '$270.00'
"$P" trim "$J" --pieces > "$T/p.txt"; says p1 "$T/p.txt" "corner boards: 6 pieces come to 54.00 LF; the lines price 54.00 LF"
never p1 "$T/e.txt" "not known"; never p1 "$T/e.txt" "ends free"
J="$T/stub.json"; start "$J"; for w in "0,0 40,0" "40,0 40,28" "40,28 0,28" "0,28 0,0" "40,0 44,0"; do wall "$J" "$w"; done; board "$J" 1 2 3 4
"$P" estimate "$J" > "$T/e.txt"; is p2 "$(corners "$J")" "1|1|2|2"; is p2 "$(cost "$T/e.txt")" '$270.00'
J="$T/plain.json"; start "$J"; wall "$J" "0,0 40,0 40,28 0,28" --closed; board "$J" 1 2 3 4
"$P" estimate "$J" > "$T/e.txt"; is p3 "$(corners "$J")" "2|2|2|2"; is p3 "$(cost "$T/e.txt")" '$360.00'

echo "== 2. The sample's south wall made 44 ft in the BIM file, and taken (s1 to s3) =="
J="$T/h.json"; "$P" sixteen "$J" >/dev/null; "$P" estimate "$J" > "$T/h.txt"; "$P" export ifc "$J" "$T/a.ifc" >/dev/null
# As another program would leave it: the south wall's body and its line 4 ft longer, and nothing else.
python3 -I - "$T/a.ifc" "$T/longer.ifc" <<'PY'
import re, sys
text = open(sys.argv[1]).read()
lines = dict(re.findall(r"(?m)^#(\d+)=(.*);$", text))
refs = lambda n: re.findall(r"#(\d+)", lines[n])
def part(n, what):
    todo = [n]
    while todo:
        m = todo.pop(0)
        if lines[m].startswith(what + "("):
            return m
        todo += [r for r in refs(m) if not lines[r].startswith(("IFCLOCALPLACEMENT", "IFCOWNERHISTORY"))]
    sys.exit(f"no {what} under #{n}")
def swap(n, old, new):
    assert old in lines[n], (n, lines[n], old)
    lines[n] = lines[n].replace(old, new)
south = next(n for n in sorted(lines, key=int) if lines[n].startswith("IFCWALL(") and "'south wall'" in lines[n])
rect = part(south, "IFCRECTANGLEPROFILEDEF")
swap(rect, ",40.5,", ",44.5,")
swap(part(rect, "IFCCARTESIANPOINT"), "((20.,0.))", "((22.,0.))")
swap(refs(part(south, "IFCPOLYLINE"))[1], "((40.,0.))", "((44.,0.))")
open(sys.argv[2], "w").write(re.sub(r"(?m)^#(\d+)=.*;$", lambda m: f"#{m[1]}={lines[m[1]]};", text))
PY
"$P" import ifc "$J" "$T/longer.ifc" --take --take-out --status Assumed --source "revision B" > "$T/take.txt"
"$P" estimate "$J" > "$T/e.txt"
is s1 "$(boards "$T/h.txt")" "14.00 LF|14.00 LF|14.00 LF|14.00 LF"
is s1 "$(boards "$T/e.txt")" "7.00 LF|7.00 LF|14.00 LF|14.00 LF"
says s2 "$T/take.txt" "south wall: 1 outside corner, was 2: it runs on 4 ft past east wall"
says s2 "$T/take.txt" "east wall: 1 outside corner, was 2: it ends on south wall's side, 4 ft from its east end"
is s2 "$(grep -c 'outside corner' "$T/take.txt")" 2
never s2 "$T/take.txt" "Corner boards"; never s2 "$T/take.txt" "ends free"; never s2 "$T/e.txt" "outside corners not known"
is s3 "$(cost "$T/h.txt")" '$394,705.37'; is s3 "$(cost "$T/e.txt")" '$395,399.50'

echo "== 3. A wall that ends in the open (f1 to f3) =="
J="$T/open.json"; start "$J"; for w in "0,0 44,0" "40,0 40,28" "40,28 10,28"; do wall "$J" "$w"; done; board "$J" 2 3
"$P" estimate "$J" > "$T/e.txt"
says f1 "$T/e.txt" "outside corners not known (wall 3 ends free): type the LF as the line's quantity"
says f2 "$T/e.txt" "outside corners not known (wall 2 ends on wall 1's side, 4 ft from its east end; wall 3 ends free): type the LF as the line's quantity"
never f2 "$T/e.txt" "wall 2 ends free"
"$P" set "$J" "wall 2" quantity "9 LF" --line "Corner boards" "${K[@]}" >/dev/null; "$P" estimate "$J" > "$T/e.txt"; is f3 "$(cost "$T/e.txt")" '$45.00'

[ "$FAILED" = 0 ] || { echo "cornerpast: FAILED"; exit 1; }
echo "cornerpast: every figure and word is as worked by hand"
