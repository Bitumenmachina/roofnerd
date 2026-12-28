#!/usr/bin/env bash
# The base quantities in the BIM file are the body's (call 533, contract 533F point 1; demos/ifcqto.md has the standard's words and
# the figures by hand). Everything is made up and lives in a temporary folder. Run from the repository root:  demos/ifcqto.sh
set -euo pipefail
cd "$(dirname "$0")/.."
if [ -n "${BUILDOS_BIN:-}" ]; then echo "using the program in $BUILDOS_BIN, not building"; else cargo build --quiet -p buildos; fi
P="${BUILDOS_BIN:-${CARGO_TARGET_DIR:-$PWD/target}/debug}/buildos"
T="$(mktemp -d)"
trap 'rm -rf "$T"' EXIT
A=(--status Assumed --source made-up)
says() { grep -qF -- "$2" "$1" || { echo "FAIL: it does not say: $2"; cat "$1"; exit 1; }; printf '    %s\n' "$2"; }
made() { grep -oE '[a-z]+-[0-9]+' <<<"$1" | head -1; }

echo "== A shell 40 ft by 28 ft: each wall's base quantities, and its outside face's beside them =="
"$P" new "$T/a.json" "A shell (not a real job)" >/dev/null
L="$(made "$("$P" level "$T/a.json" "first floor" --elevation "0 ft" --height "10 ft" "${A[@]}")")"
W="$(made "$("$P" type "$T/a.json" wall "wall 6 in" --thickness "6 in" "${A[@]}")")"
"$P" wall "$T/a.json" "$L" "$W" --points "0,0 40,0 40,28 0,28" --closed --height "10 ft" "${A[@]}" >/dev/null
"$P" export ifc "$T/a.json" "$T/a.ifc" > "$T/a.txt"
python3 -I - "$T/a.ifc" <<'PY'
import re, sys
lines = dict(re.findall(r"(?m)^#(\d+)=(.*);$", open(sys.argv[1]).read()))
refs = lambda text: re.findall(r"#(\d+)", text)
def figures(called):
    out = []
    for body in lines.values():
        if body.startswith("IFCELEMENTQUANTITY(") and f",'{called}'," in body:
            rows = [re.match(r"IFCQUANTITY\w+\('([^']+)','\w+',\$,([0-9.]+)", lines[r]) for r in refs(body) if lines[r].startswith("IFCQUANTITY")]
            out.append({m[1]: float(m[2]) for m in rows})
    return out
base, ours = figures("Qto_WallBaseQuantities"), figures("BuildOS_Quantities")
assert [q["Length"] for q in base] == [40.5, 28.0, 40.0, 27.5], base
assert [q["GrossSideArea"] for q in base] == [405.0, 280.0, 400.0, 275.0], base
assert [q["Length, outside face"] for q in ours] == [40.5, 28.5, 40.5, 28.5], ours
assert [q["Area, outside face"] for q in ours] == [405.0, 285.0, 405.0, 285.0], ours
assert sum(q["Length"] for q in base) == 136 and sum(q["Length, outside face"] for q in ours) == 138
print("    Length 40.5, 28, 40, 27.5 ft (136 in all); to the outside face 40.5, 28.5, 40.5, 28.5 (138)")
PY

echo "== The made-up whole house: every wall, footing and floor against its solid =="
"$P" sixteen "$T/h.json" >/dev/null
"$P" export ifc "$T/h.json" "$T/h.ifc" > "$T/h.txt"
if python3 -c 'import ifcopenshell, ifcopenshell.geom' 2>/dev/null; then
  python3 tools/ifc-check.py "$T/a.ifc" > "$T/c1.txt" || { cat "$T/c1.txt"; exit 1; }
  python3 tools/ifc-check.py "$T/h.ifc" > "$T/c2.txt" || { cat "$T/c2.txt"; exit 1; }
  says "$T/c2.txt" "no fault"
  cat > "$T/measure.py" <<'PY'
import sys, ifcopenshell, ifcopenshell.geom, ifcopenshell.util.element as el
FT = 0.3048
# (The figures are written to four places of a foot.)
near = lambda a, b, by=0.01: abs(a - b) < by
gross = ifcopenshell.geom.settings()
gross.set("disable-opening-subtractions", True)
cut = ifcopenshell.geom.settings()
def solid(thing, settings):
    """Its box in its own directions, in feet, and its volume in cubic feet."""
    g = ifcopenshell.geom.create_shape(settings, thing).geometry
    v = [g.verts[i:i + 3] for i in range(0, len(g.verts), 3)]
    box = [(max(p[i] for p in v) - min(p[i] for p in v)) / FT for i in range(3)]
    vol = 0.0
    for i in range(0, len(g.faces), 3):
        a, b, c = (v[j] for j in g.faces[i:i + 3])
        vol += (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0])) / 6
    return box, abs(vol) / FT ** 3
f = ifcopenshell.open(sys.argv[1])
n, wrong = {}, []
def hold(thing, what, theirs, body, by=0.01):
    if not near(theirs, body, by):
        wrong.append(f"{thing.is_a()} {thing.Name}: {what} {theirs}, its solid {body:.4f}")
for w in f.by_type("IfcWall"):
    q = el.get_psets(w)["Qto_WallBaseQuantities"]
    (l, t, h), vol = solid(w, gross)
    _, left = solid(w, cut)
    hold(w, "Length", q["Length"], l), hold(w, "Width", q["Width"], t), hold(w, "Height", q["Height"], h)
    hold(w, "GrossSideArea", q["GrossSideArea"], vol / t, 0.05), hold(w, "NetSideArea", q["NetSideArea"], left / t, 0.05)
    n["walls"] = n.get("walls", 0) + 1
for w in f.by_type("IfcFooting"):
    q = el.get_psets(w)["Qto_FootingBaseQuantities"]
    (l, t, h), vol = solid(w, cut)
    hold(w, "Length", q["Length"], l), hold(w, "Width", q["Width"], t), hold(w, "Height", q["Height"], h), hold(w, "NetVolume", q["NetVolume"], vol, 0.05)
    n["footings"] = n.get("footings", 0) + 1
for w in f.by_type("IfcSlab"):
    q = el.get_psets(w).get("Qto_SlabBaseQuantities")
    if not q or w.PredefinedType not in ("FLOOR", "BASESLAB"):
        continue
    (_, _, h), vol = solid(w, gross)
    _, left = solid(w, cut)
    hold(w, "Width", q["Width"], h), hold(w, "GrossArea", q["GrossArea"], vol / h, 0.05), hold(w, "NetArea", q["NetArea"], left / h, 0.05)
    n["floors"] = n.get("floors", 0) + 1
if wrong:
    sys.exit("FAIL:\n" + "\n".join(wrong))
print("    " + ", ".join(f"{k} {what}" for what, k in n.items()) + ": each base quantity is its solid's, by IfcOpenShell")
PY
  python3 -I "$T/measure.py" "$T/h.ifc" | tee "$T/m.txt"
  says "$T/m.txt" "20 walls, 4 footings, 2 floors"
else
  echo "    SKIPPED: IfcOpenShell is not on this machine, so no solid was measured by it (crates/ifc/tests/call533f.rs holds the written points)"
fi

echo "== What the file does not hold is said =="
says "$T/h.txt" "wall, door, window or run types:"
says "$T/h.txt" "wall, floor or roof build-ups: each goes as one solid"
says "$T/h.txt" "wall, door or window ratings:"
# A room's number goes since call 538, as its Name: ten rooms, 101 to 105 and 201 to 205 (demos/ifcplace.sh has the rest).
if grep -q "room number" "$T/h.txt"; then echo "FAIL: a room's number is said to be left out"; exit 1; fi
[ "$(grep -cE "=IFCSPACE\('[^']*',\\$,'[12]0[1-5]'," "$T/h.ifc")" = 10 ] || { echo "FAIL: the ten rooms are not written by their numbers"; exit 1; }
echo "    10 rooms by their numbers"
echo
echo "demos/ifcqto.sh: done"
