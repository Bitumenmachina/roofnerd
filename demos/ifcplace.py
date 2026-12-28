#!/usr/bin/env python3
"""Changes one door of a BIM file the way a design program would leave it, and measures where its body is (demos/ifcplace.sh).

    ifcplace.py center <in.ifc> <out.ifc>    placed by its center, its shape drawn about that center: the body stays where it was
    ifcplace.py east <in.ifc> <out.ifc>      its shape alone drawn 3 ft east, its placement left
    ifcplace.py wide <in.ifc> <out.ifc>      its shape alone 3 ft wide about its own center, its placement left
    ifcplace.py measure <in.ifc>             the body of the door and of its hole, east from end to end (IfcOpenShell)

The door is the first floor's "west door", and its hole in the wall is changed with it. Plain text; IfcOpenShell only measures.
"""
import re
import sys


def lines_of(text):
    return dict(re.findall(r"(?m)^#(\d+)=(.*);$", text))


def west_door(lines):
    """The door and the hole it fills, by their numbers."""
    door = next(n for n in sorted(lines, key=int) if lines[n].startswith("IFCDOOR(") and "'west door'" in lines[n])
    fills = next(t for t in lines.values() if t.startswith("IFCRELFILLSELEMENT(") and t.endswith(f",#{door})"))
    return door, re.findall(r"#(\d+)", fills)[0]


def edit(how, lines):
    refs = lambda n: re.findall(r"#(\d+)", lines[n])

    def part(n, what):
        todo = refs(n)
        while todo:
            m = todo.pop(0)
            if lines[m].startswith(what + "("):
                return m
            todo += refs(m)
        sys.exit(f"no {what} under #{n}")

    def swap(n, old, new):
        assert old in lines[n], (n, lines[n], old)
        lines[n] = lines[n].replace(old, new)

    for thing in west_door(lines):
        placed, shape = [m for m in refs(thing) if lines[m].startswith(("IFCLOCALPLACEMENT(", "IFCPRODUCTDEFINITIONSHAPE("))]
        corner = part(refs(placed)[1], "IFCCARTESIANPOINT")
        profile = part(shape, "IFCRECTANGLEPROFILEDEF")
        middle = part(profile, "IFCCARTESIANPOINT")
        if how == "center":
            swap(corner, "((8.,0.,0.))", "((9.333333,0.,0.))")
            swap(middle, "((1.333333,0.))", "((0.,0.))")
        elif how == "east":
            swap(middle, "((1.333333,0.))", "((4.333333,0.))")
        else:
            swap(profile, ",2.666667,", ",3.,")


def measure(path):
    import ifcopenshell
    import ifcopenshell.geom

    f = ifcopenshell.open(path)
    settings = ifcopenshell.geom.settings()
    settings.set("use-world-coords", True)
    door, hole = west_door(lines_of(open(path).read()))
    for what, n in (("door", door), ("hole", hole)):
        v = ifcopenshell.geom.create_shape(settings, f.by_id(int(n))).geometry.verts
        x = [a / 0.3048 for a in v[0::3]]
        print(f"{what}: {min(x):.3f} to {max(x):.3f} ft")


how, given = sys.argv[1], sys.argv[2]
if how == "measure":
    measure(given)
else:
    text = open(given).read()
    lines = lines_of(text)
    edit(how, lines)
    open(sys.argv[3], "w").write(re.sub(r"(?m)^#(\d+)=.*;$", lambda m: f"#{m[1]}={lines[m[1]]};", text))
