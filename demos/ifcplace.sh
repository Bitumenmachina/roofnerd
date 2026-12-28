#!/usr/bin/env bash
# A door read from a BIM file is where its body is; a job that goes out names no folder of the machine; rooms, marks and quantities as a
# design program shows them (call 538, contract 538D; demos/ifcplace.md has the figures by hand). Everything is made up and lives in a
# temporary folder. Run from the repository root:  demos/ifcplace.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
J="$T/job.json"
B=(--status Assumed --source "revision B")
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
never() { if grep -qF -- "$2" "$1"; then echo "FAIL: it says: $2"; cat "$1"; exit 1; fi; }
OUTSIDE=1
python3 -c "import ifcopenshell" 2>/dev/null || { OUTSIDE=; echo "IfcOpenShell is not on this machine: no body is measured by it"; }

echo "== The made-up whole house goes out, and its west door comes back three ways =="
"$P" sixteen "$J" >/dev/null
"$P" export ifc "$J" "$T/out.ifc" > "$T/out.txt"
cp "$J" "$T/before.json"
# how, the body by IfcOpenShell, the center read into an empty job
came() {
  python3 -I demos/ifcplace.py "$1" "$T/out.ifc" "$T/$1.ifc"
  if [ -n "$OUTSIDE" ]; then
    python3 -I demos/ifcplace.py measure "$T/$1.ifc" > "$T/$1.body"
    says "$T/$1.body" "door: $2"
    says "$T/$1.body" "hole: $2"
  fi
  "$P" import ifc "$J" "$T/$1.ifc" "${B[@]}" > "$T/$1.txt" 2>&1 || true
  cmp -s "$J" "$T/before.json" || { echo "FAIL: reading changed the job"; exit 1; }
  rm -f "$T/new.json"
  "$P" new "$T/new.json" "Read back (made up)" >/dev/null
  "$P" import ifc "$T/new.json" "$T/$1.ifc" "${B[@]}" >/dev/null
  "$P" show "$T/new.json" | grep -A16 "  west door  \[door\]" | sed -n '1,16p' > "$T/$1.door"
  says "$T/$1.door" "center, along the wall $3 ft"
}
echo "  (a) placed by its center, its shape drawn about it"
came center "8.000 to 10.667 ft" 9.3333
says "$T/center.txt" "this model is already in the job: nothing was brought in"
never "$T/center.txt" "west door"
echo "  (b) its shape 3 ft east, its placement left"
came east "11.000 to 13.667 ft" 12.3333
says "$T/east.txt" "this job's model, revised: 1 thing differs"
says "$T/east.txt" "west door, first floor: moved 3 ft east"
echo "  (c) its shape 3 ft wide about its own center"
came wide "7.833 to 10.833 ft" 9.3333
says "$T/wide.txt" "west door, first floor: 3 ft by 6 ft 8 in where the job has 2 ft 8 in by 6 ft 8 in"
says "$T/wide.door" "width            3 ft"
head -2 "$T/wide.door" > "$T/wide.type"
never "$T/wide.type" "2 ft 8 in"
never "$T/wide.txt" "moved"

echo "== A wall traced over a plan kept in a client's folder: what goes out names the plan and not the folder =="
FOLDER="$T/srv/client/Maple Lane"
mkdir -p "$FOLDER" "$T/work" "$T/o"
cp demos/plans/made-up-plan.pdf "$FOLDER/"
W="$T/work/traced.json"
K=(--status Known --source made-up)
made() { grep -oE '[a-z]+-[0-9]+' | head -1; }
"$P" new "$W" "Traced (made up)" >/dev/null
L="$("$P" level "$W" "first floor" --elevation "0 ft" --height "9 ft" "${K[@]}" | made)"
D="$("$P" drawing "$W" "$L" "A-1" --file "$FOLDER/made-up-plan.pdf" "${K[@]}" | made)"
"$P" calibrate "$W" "$D" --from "126,126" --to "486,126" --distance "40 ft" "${K[@]}" >/dev/null
X="$("$P" type "$W" wall "Outside wall, 6 in" --thickness "6 in" "${K[@]}" | made)"
"$P" wall "$W" "$L" "$X" --points "126,126 486,126 486,378 126,378" --closed --height "9 ft" --on "$D" >/dev/null
grep -qF "srv/client/Maple Lane/made-up-plan.pdf" "$W" || { echo "FAIL: the job does not know where its drawing is"; exit 1; }
# As a job saved before this held it: the folder in every source.
sed 's|(made-up-plan.pdf, page 1)|(../srv/client/Maple Lane/made-up-plan.pdf, page 1)|g' "$W" > "$T/work/old.json"
[ "$(grep -o "traced from A-1 (../srv/client/Maple Lane/" "$T/work/old.json" | wc -l)" = 12 ] || { echo "FAIL: the older job is not made"; exit 1; }
for job in traced old; do
  G="$T/work/$job.json"; O="$T/o/$job"; mkdir -p "$O"
  cp "$G" "$T/kept.json"
  "$P" export ifc "$G" "$O/model.ifc" >/dev/null
  for who in owner architect supplier subcontractor pm; do "$P" export page "$G" "$O/$who.html" --for "$who" >/dev/null 2>&1 || true; done
  "$P" export estimate "$G" "$O/estimate.xlsx" >/dev/null 2>&1 || true
  "$P" export estimate "$G" "$O/estimate.csv" >/dev/null 2>&1 || true
  "$P" export field-sheet "$G" "$O/field.xlsx" >/dev/null 2>&1 || true
  "$P" export field-sheet "$G" "$O/field.csv" >/dev/null 2>&1 || true
  "$P" export vif "$G" "$O/vif.csv" >/dev/null 2>&1 || true
  "$P" export database "$G" "$O/database.xlsx" >/dev/null 2>&1 || true
  "$P" show "$G" > "$O/show.txt"
  "$P" copy "$G" "$O/copy.json" --for "Cedar Framing" >/dev/null
  for f in model.ifc owner.html architect.html estimate.xlsx field.xlsx field.csv vif.csv show.txt copy.json; do
    [ -s "$O/$f" ] || { echo "FAIL: $f was not written of the $job job"; exit 1; }
  done
  python3 -I - "$O" <<'PY'
import pathlib, sys, zipfile
wrong, n = [], 0
for f in sorted(pathlib.Path(sys.argv[1]).iterdir()):
    parts = {f.name: f.read_bytes()}
    if zipfile.is_zipfile(f):
        with zipfile.ZipFile(f) as z:
            parts = {f"{f.name}/{m}": z.read(m) for m in z.namelist()}
    n += 1
    wrong += [f"{name} names {folder.decode()}" for name, data in parts.items() for folder in (b"/srv/client", b"Maple Lane", b"srv/client") if folder in data]
if wrong:
    sys.exit("FAIL: " + "; ".join(wrong))
print(f"    {n} files: no folder of the machine is named in any")
PY
  cmp -s "$G" "$T/kept.json" || { echo "FAIL: writing it out changed the job"; exit 1; }
  for f in model.ifc show.txt copy.json; do says "$O/$f" "traced from A-1 (made-up-plan.pdf, page 1)"; done
done
cmp -s "$T/o/traced/model.ifc" "$T/o/old/model.ifc" || diff <(grep -v "^FILE_NAME" "$T/o/traced/model.ifc") <(grep -v "^FILE_NAME" "$T/o/old/model.ifc") >/dev/null || { echo "FAIL: the older job goes out another way"; exit 1; }
echo "    and the job saved before this goes out the same, line for line"

echo "== Rooms, marks and quantities in the whole house's file =="
python3 -I - "$T/out.ifc" <<'PY'
import re, sys
lines = dict(re.findall(r"(?m)^#(\d+)=(.*);$", open(sys.argv[1]).read()))
def rows(what): return [(n, t) for n, t in lines.items() if t.startswith(what + "(")]
part = lambda t, what: next(lines[r] for r in re.findall(r"#(\d+)", t) if lines[r].startswith(what))
def body(t):
    solid = part(part(part(t, "IFCPRODUCTDEFINITIONSHAPE"), "IFCSHAPEREPRESENTATION"), "IFCEXTRUDEDAREASOLID")
    ring = [tuple(map(float, re.search(r"\(\(([^)]*)\)\)", lines[p])[1].split(","))) for p in re.findall(r"#(\d+)", part(part(solid, "IFCARBITRARYCLOSEDPROFILEDEF"), "IFCPOLYLINE"))]
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:]))) / 2, float(solid.rsplit(",", 1)[1].rstrip(")"))
rooms = {}
for _, t in rows("IFCSPACE"):
    number, name = re.match(r"IFCSPACE\('[^']*',\$,'([^']+)',.*?,'([^']+)',\.ELEMENT", t).groups()
    rooms[number] = (name, *body(t))
assert len(rooms) == 10, rooms
name, area, high = rooms["101"]
assert name == "living room" and abs(area - 614.71875) < 0.001 and high == 9 and abs(area * high - 5532.47) < 0.01, rooms["101"]
print(f"    10 rooms, each with its number; 101, {name}: {area:,.2f} SF x {high:g} ft = {area * high:,.0f} CF")
for what, letter, n in (("IFCDOOR", "D", 9), ("IFCWINDOW", "W", 17)):
    tags = sorted((re.search(r",#\d+,#\d+,'([A-Z]\d+)',", t)[1] for _, t in rows(what)), key=lambda t: int(t[1:]))
    assert tags == [f"{letter}{i}" for i in range(1, n + 1)], tags
    print(f"    {tags[0]} to {tags[-1]}")
own = {t.split(",")[3:5][0] for _, t in rows("IFCELEMENTQUANTITY") if "BuildOS_Quantities" in t}
assert len(own) == 1, own
PY
says "$T/out.ifc" "the base quantities are the body"
[ "$(grep -c "base quantities" "$T/out.txt")" = 1 ] || { echo "FAIL: the export does not say once which quantities are which"; cat "$T/out.txt"; exit 1; }
grep "base quantities" "$T/out.txt"
if [ -n "$OUTSIDE" ]; then python3 -I tools/ifc-check.py "$T/out.ifc" | tail -2; fi
echo
echo "demos/ifcplace.sh: done"
