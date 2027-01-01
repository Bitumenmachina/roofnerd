#!/usr/bin/env bash
# This job's BIM file come back with changes (call 533, contract 533F point 2, and the ruling on it; demos/ifcrev.md has the figures by hand). Everything
# is made up and lives in a temporary folder. Run from the repository root:  demos/ifcrev.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/job.json"
B=(--status Assumed --source "revision B")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }

echo "== The made-up whole house goes out, and the architect's file comes back with three changes =="
"$P" sixteen "$J" >/dev/null
"$P" export ifc "$J" "$T/a.ifc" >/dev/null
"$P" show "$J" > "$T/show.txt"
first() { grep -E "  $1( |$)" "$T/show.txt" | head -1 | grep -oE '[a-z]+-[0-9]+' | head -1; }
SOUTH="$(first "south wall  \[wall\]")"; BATH="$(first "bath door  \[door\]")"; D3="$(first "Door 3 ft × 6 ft 8 in  \[type\]")"
# As another program would leave it: the south wall's body and line 4 ft longer, the bath door and its hole gone, the second floor cut
# back 6 ft from the east.
python3 -I - "$T/a.ifc" "$T/rev-b.ifc" <<'PY'
import re, sys
text = open(sys.argv[1]).read()
lines = dict(re.findall(r"(?m)^#(\d+)=(.*);$", text))
refs = lambda n: re.findall(r"#(\d+)", lines[n])
first = lambda what, name="": next(n for n in sorted(lines, key=int) if lines[n].startswith(what + "(") and name in lines[n])
def part(n, what):
    """The first of a kind a thing is made of, whatever it stands in."""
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
south = first("IFCWALL", "'south wall'")
rect = part(south, "IFCRECTANGLEPROFILEDEF")
swap(rect, ",40.5,", ",44.5,")
swap(part(rect, "IFCCARTESIANPOINT"), "((20.,0.))", "((22.,0.))")
swap(refs(part(south, "IFCPOLYLINE"))[1], "((40.,0.))", "((44.,0.))")
door = first("IFCDOOR", "'bath door'")
hole = refs(next(n for n in lines if lines[n].startswith("IFCRELFILLS") and lines[n].endswith(f",#{door})")))[0]
floor = next(n for n in sorted(lines, key=int) if lines[n].startswith("IFCSLAB(") and ".FLOOR." in lines[n])
for p in refs(part(floor, "IFCPOLYLINE")):
    lines[p] = lines[p].replace("((40.25,", "((34.25,")
for gone in (door, hole):
    del lines[gone]
    for n in list(lines):
        if not re.search(rf"#{gone}\b", lines[n]):
            continue
        # Out of a list where it is one of several; a relation that was to it alone goes.
        kept = re.sub(rf"#{gone},|,#{gone}(?=\))", "", lines[n]) if re.search(rf"\([^()]*#{gone},|,#{gone}\)[^)]", lines[n]) else ""
        if kept and not re.search(rf"#{gone}\b", kept):
            lines[n] = kept
        else:
            del lines[n]
out = re.sub(r"(?m)^#(\d+)=.*;\n", lambda m: f"#{m[1]}={lines[m[1]]};\n" if m[1] in lines else "", text)
open(sys.argv[2], "w").write(out)
PY

echo "== The file as it went out is the job as it is, and there is nothing to take =="
cp "$J" "$T/before.json"
"$P" import ifc "$J" "$T/a.ifc" "${B[@]}" > "$T/same.txt" 2>&1 && { echo "FAIL: it was brought in again"; exit 1; }
says "$T/same.txt" "this model is already in the job: nothing was brought in"
"$P" import ifc "$J" "$T/a.ifc" --take "${B[@]}" > "$T/none.txt" 2>&1 && { echo "FAIL: it took something"; exit 1; }
says "$T/none.txt" "there is nothing to take"
cmp -s "$J" "$T/before.json" || { echo "FAIL: a refusal changed the job"; exit 1; }

echo "== The estimator put a door in the south wall while the file was out; what differs, and nothing in the job changed =="
"$P" door "$J" "$SOUTH" "$D3" --offset "37 ft" --sill "0 ft" --status Known --source made-up >/dev/null
cp "$J" "$T/before.json"
"$P" import ifc "$J" "$T/rev-b.ifc" "${B[@]}" > "$T/read.txt"
cmp -s "$J" "$T/before.json" || { echo "FAIL: reading changed the job"; exit 1; }
says "$T/read.txt" "this job's model, revised: 2 things differ"
says "$T/read.txt" "south wall, first floor: 4 ft longer, 44 ft where the job has 40 ft"
says "$T/read.txt" "floor, second floor: 171.00 SF less, 983.25 SF where the job has 1,154.25 SF; 34 ft 6 in by 28 ft 6 in where the job has 40 ft 6 in by 28 ft 6 in"
says "$T/read.txt" "in the job and not in the model, and they stay:"
says "$T/read.txt" "    bath door, first floor"
says "$T/read.txt" "    door 1, first floor"
says "$T/read.txt" "nothing in the job was changed. To take what differs:"
says "$T/read.txt" "not compared: the names of types"

echo "== The changes taken, as a step of its own: both doors stay =="
"$P" estimate "$J" > "$T/e1.txt"
"$P" import ifc "$J" "$T/rev-b.ifc" --take "${B[@]}" > "$T/take.txt"
"$P" estimate "$J" > "$T/e2.txt"
says "$T/take.txt" "revised: 2 taken, 0 left as the job has them"
says "$T/take.txt" "taken, each Assumed until it is measured, its source the file:"
says "$T/take.txt" "in the job and not in the model: 2 things stay"
says "$T/take.txt" "    bath door, first floor"
says "$T/take.txt" "    door 1, first floor"
says "$T/take.txt" "to take them out of the job as well:"
"$P" show "$J" > "$T/show.txt"
[ "$(grep -cE "^ +$BATH  bath door  \[door\]|^ +door-[0-9]+  door 1  \[door\]" "$T/show.txt")" = 2 ] || { echo "FAIL: a door is gone"; exit 1; }
says "$T/take.txt" "south wall: 1 outside corner, was 2: it runs on 4 ft past east wall"
says "$T/take.txt" "east wall: 1 outside corner, was 2: it ends on south wall's side, 4 ft from its east end"
if grep -q "left out of it now: .*Corner boards" "$T/take.txt"; then echo "FAIL: corner boards are out of the job cost"; exit 1; fi
# The second floor's framing at $8.75/SF: 1,154.25 x 8.75 = 10,099.69 before, 983.25 x 8.75 = 8,603.44 after, marked Assumed.
says "$T/e1.txt" "\$10,099.69"
says "$T/e2.txt" "~\$8,603.44"
grep -q "revision B: rev-b.ifc, .*south wall.*wall #[0-9]* in the file" "$J" || { echo "FAIL: the wall's line does not say it is the file's"; exit 1; }
echo "    the wall's line is sourced: revision B: rev-b.ifc, \"south wall\", its number in the file"

echo "== Read again: how two corners meet is the job's own, and the two doors stay =="
"$P" import ifc "$J" "$T/rev-b.ifc" "${B[@]}" > "$T/again.txt"
says "$T/again.txt" "revised: 2 things differ"
says "$T/again.txt" "south wall, first floor: its body is 44 ft 6 in long where the job writes it 44 ft 3 in, on a line of the same length"
if grep -q "To take what differs" "$T/again.txt"; then echo "FAIL: it offers to take what it does not make"; exit 1; fi
says "$T/again.txt" "To take out of the job what the model has not:"

echo "== Taken out by a word of its own, with the dollars =="
"$P" import ifc "$J" "$T/rev-b.ifc" --take --take-out "${B[@]}" > "$T/out.txt"
says "$T/out.txt" "taken out of the job, not being in the model:"
says "$T/out.txt" "    bath door, first floor: 3 line items, \$945.00"
says "$T/out.txt" "    door 1, first floor: nothing priced on it"
says "$T/out.txt" "in all, 3 line items went with it: \$945.00 is out of the job cost."
"$P" show "$J" > "$T/show.txt"
if grep -qE "^ +$BATH  bath door|  door 1  \[door\]" "$T/show.txt"; then echo "FAIL: a door is still there"; exit 1; fi
"$P" import ifc "$J" "$T/rev-b.ifc" --take-out "${B[@]}" > "$T/alone.txt" 2>&1 && { echo "FAIL: --take-out was taken alone"; exit 1; }
says "$T/alone.txt" "--take-out goes with --take"

echo
echo "demos/ifcrev.sh: done"
