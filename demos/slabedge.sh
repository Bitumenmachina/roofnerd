#!/usr/bin/env bash
# A slab on grade laid out from its walls is measured to their outside face, and everything
# bought by its area or its edge follows; rooms, a slab given by its corners and a framed floor
# are as they were. demos/slabedge.md has the figures worked by hand.
# Run from the repository root:  demos/slabedge.sh
set -uo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet || exit 1; fi
P="${BUILDOS_BIN:-$PWD/target/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
K=(--status Known --source "made-up plan")
FAILED=0
made() { sed -E 's/^([a-z]+-[0-9]+).*/\1/' | head -1; }
is() { if [ "$2" = "$3" ]; then printf '  PASS %-62s %s\n' "$1" "$2"; else printf '  FAIL %-62s got %s, by hand %s\n' "$1" "$2" "$3"; FAILED=1; fi; }
figure() { # $1 job, $2 path, $3 measure: to four places, and how sure
  python3 -I - "$1" "$2" "$3" <<'PY'
import sys, json
e = next((x for x in json.load(open(sys.argv[1]))["data"] if x["path"] == sys.argv[2]), None)
d = e and e["attributes"].get("pl::measure", {}).get(sys.argv[3])
print("none" if not d or d["value"] is None else "%s %s" % (round(d["value"], 4), d["status"]))
PY
}
says_of() { # $1 job, $2 path, $3 measure: what the figure is worked from
  python3 -I - "$1" "$2" "$3" <<'PY'
import sys, json
e = next(x for x in json.load(open(sys.argv[1]))["data"] if x["path"] == sys.argv[2])
print("yes" if "to the outside face of the walls" in e["attributes"]["pl::measure"][sys.argv[3]]["formula"] else "no")
PY
}
# $1 job: a level and a 6 in wall type, into S and W.
start() {
  "$P" new "$1" "A slab (not a real job)" >/dev/null
  S="$("$P" level "$1" ground --elevation "0 ft" --height "9 ft" "${K[@]}" | made)"
  W="$("$P" type "$1" wall "wall 6 in" --thickness "6 in" "${K[@]}" | made)"
  FT="$("$P" type "$1" floor "slab 4 in" --thickness "4 in" "${K[@]}" | made)"
}
walls() { "$P" wall "$1" "$2" "$W" --points "$3" --closed --height "9 ft" "${K[@]}" >/dev/null; }

echo "== A house on center lines 32 ft by 24 ft, 6 in walls =="
J="$T/box.json"; start "$J"; walls "$J" "$S" "0,0 32,0 32,24 0,24"
"$P" wall "$J" "$S" "$W" --points "12,0 12,24" --height "9 ft" "${K[@]}" >/dev/null
WEST="$("$P" room "$J" "$S" West --at "6,12" "${K[@]}" | made)"; EAST="$("$P" room "$J" "$S" East --at "22,12" "${K[@]}" | made)"
F="$("$P" floor "$J" "$S" "$FT" --walls "${K[@]}" | made)"
is "the slab, 32.5 by 24.5" "$(figure "$J" "$F" plan_area)" "796.25 Known"
is "its edge, 2 x (32.5 + 24.5)" "$(figure "$J" "$F" perimeter)" "114.0 Known"
is "its area says what it is measured to" "$(says_of "$J" "$F" plan_area)" "yes"
is "its edge says what it is measured to" "$(says_of "$J" "$F" perimeter)" "yes"
is "the west room, 11.5 by 23.5, inside the faces" "$(figure "$J" "$WEST" floor_area)" "270.25 Known"
is "the east room, 19.5 by 23.5, inside the faces" "$(figure "$J" "$EAST" floor_area)" "458.25 Known"

echo "== What is bought for it =="
"$P" import assemblies "$J" starter >/dev/null
"$P" apply "$J" "$F" "Slab on grade, by its thickness" --source "made up" >/dev/null
"$P" export estimate "$J" "$T/e.csv" >/dev/null
line() { python3 -I - "$T/e.csv" "$1" <<'PY'
import csv, sys
r = [r for r in csv.DictReader(open(sys.argv[1])) if r["Line"] == sys.argv[2]]
print("none" if not r else "%s %s" % (r[0]["Quantity"], r[0]["Unit"]))
PY
}
is "excavation" "$(line "Excavation and grading")" "796.25 SF"
is "gravel, 4 in: 796.25 / 81" "$(line "Base course, gravel")" "9.8302 CY"
is "vapor retarder, with its 10%" "$(line "Vapor retarder, 10 mil")" "875.875 SF"
is "mesh" "$(line "Welded wire reinforcing")" "796.25 SF"
is "edge forms: 114 / 3" "$(line "Slab edge forms")" "38 SF"
is "concrete at 4 in, with its 5%: 9.8302 x 1.05" "$(line "Slab concrete")" "10.3217 CY"
is "finishing" "$(line "Place and finish the slab")" "796.25 SF"

echo "== The BIM file's slab, by its own corners =="
"$P" export ifc "$J" "$T/h.ifc" >/dev/null
is "the slab in the file" "$(python3 -I - "$T/h.ifc" <<'PY'
import re, sys
e = dict(re.findall(r"^#(\d+)=(.*);$", open(sys.argv[1]).read(), re.M))
def reach(i, seen):
    if i in seen or i not in e: return None
    seen.add(i)
    if e[i].startswith("IFCARBITRARYCLOSEDPROFILEDEF"): return i
    for j in re.findall(r"#(\d+)", e[i]):
        got = reach(j, seen)
        if got: return got
slab = next(v for v in e.values() if v.startswith("IFCSLAB("))
body = re.findall(r"#(\d+)", slab)[-1]
curve = re.findall(r"#(\d+)", e[reach(body, set())])[-1]
if e[curve].startswith("IFCPOLYLINE"):
    pts = [tuple(float(x) for x in re.search(r"\(\((.*?)\)\)", e[j]).group(1).split(",")) for j in re.findall(r"#(\d+)", e[curve])]
else:
    pts = [tuple(float(x) for x in p.split(",")) for p in re.findall(r"\(([-\d.,E]+)\)", e[re.findall(r"#(\d+)", e[curve])[0]])]
print(round(abs(sum(a[0]*b[1]-b[0]*a[1] for a, b in zip(pts, pts[1:]+pts[:1])))/2, 4), "SF")
PY
)" "796.25 SF"

echo "== The same slab twice =="
cp "$J" "$T/kept.json"
OUT="$("$P" floor "$J" "$S" "$FT" --walls "${K[@]}" 2>&1)"; RC=$?
is "a second slab from the same walls is refused" "$([ $RC != 0 ] && grep -q "counted twice" <<<"$OUT" && cmp -s "$J" "$T/kept.json" && echo yes || echo no)" "yes"

echo "== An L-shaped house =="
L="$T/ell.json"; start "$L"; walls "$L" "$S" "0,0 36,0 36,16 20,16 20,28 0,28"
F="$("$P" floor "$L" "$S" "$FT" --walls "${K[@]}" | made)"
is "the slab, 36.5 by 16.5 and 20.5 by 12" "$(figure "$L" "$F" plan_area)" "848.25 Known"
is "its edge, 2 x (36.5 + 28.5)" "$(figure "$L" "$F" perimeter)" "130.0 Known"

echo "== A slab given by its corners is as drawn =="
C="$T/corners.json"; start "$C"; walls "$C" "$S" "0,0 32,0 32,24 0,24"
F="$("$P" floor "$C" "$S" "$FT" --points "0,0 32,0 32,24 0,24" "${K[@]}" | made)"
is "the slab, 32 by 24" "$(figure "$C" "$F" plan_area)" "768.0 Known"
is "its edge" "$(figure "$C" "$F" perimeter)" "112.0 Known"
is "it does not say it is to the walls' face" "$(says_of "$C" "$F" plan_area)" "no"
cp "$C" "$T/kept.json"
OUT="$("$P" floor "$C" "$S" "$FT" --walls "${K[@]}" 2>&1)"; RC=$?
is "a second from the walls, over a slab to the center lines, is refused" "$([ $RC != 0 ] && grep -q "counted twice" <<<"$OUT" && cmp -s "$C" "$T/kept.json" && echo yes || echo no)" "yes"

echo "== A framed floor above goes to the same outside face (call 488 ruling 1) =="
U="$T/upper.json"; start "$U"; walls "$U" "$S" "0,0 32,0 32,24 0,24"
S2="$("$P" level "$U" second --elevation "10 ft" --height "9 ft" "${K[@]}" | made)"; walls "$U" "$S2" "0,0 32,0 32,24 0,24"
FF="$("$P" type "$U" floor "Floor, 12 in" --thickness "12 in" "${K[@]}" | made)"
F="$("$P" floor "$U" "$S2" "$FF" --walls "${K[@]}" | made)"
is "the framed floor, 32.5 by 24.5" "$(figure "$U" "$F" plan_area)" "796.25 Assumed"

echo
if [ "$FAILED" = 0 ]; then echo "PASS: a slab laid out from its walls is measured to their outside face, and what is bought for it and the BIM file follow"; else echo "FAIL: see above"; exit 1; fi
