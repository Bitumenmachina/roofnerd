# The made-up sheet of demos/wallruns.md (every size invented): one room 16 ft by 12 ft outside, walls 6 in thick, drawn at 1/8 in to the foot
# (9 points a foot), as plain stroked lines.
#  - West wall: its outside line goes on north, end to end, as the west line of a 4 in wall 20 ft long (a fence or a
#    garage wall running north from the room's corner).
#  - South wall: a bay 6 ft wide, 2 ft deep, at 5 ft from the west corner; the room's inside line runs on across the
#    bay's mouth (as a drafter draws the floor's edge), the outside line stops at the bay.
#  - East wall: a doorway 4 ft wide at 4 ft from the south corner, a sliding door's leaf drawn on the outside line
#    across 2 ft of it.
#  - North wall: plain.
import sys
out = sys.argv[1]
K, OX, OY = 9.0, 120.0, 140.0          # points a foot; where the room's south-west outside corner is on the page
def P(x, y): return (OX + x * K, OY + y * K)
ops = ["0 G 0.6 w"]
def L(a, b):
    (x0, y0), (x1, y1) = P(*a), P(*b)
    ops.append(f"{x0:.2f} {y0:.2f} m {x1:.2f} {y1:.2f} l S")
t = 0.5
# west wall: outside x=0, inside x=0.5
L((0, 0), (0, 12)); L((t, t), (t, 12 - t))
# the 4 in wall north of it: its west line on the same line as the room's outside line, drawn as its own line
L((0, 12), (0, 32)); L((1/3, 12), (1/3, 32)); L((0, 32), (1/3, 32))
# north wall
L((0, 12), (16, 12)); L((t, 12 - t), (16 - t, 12 - t))
# east wall, doorway from 4 to 8 ft north
L((16, 0), (16, 4)); L((16, 8), (16, 12)); L((16 - t, t), (16 - t, 4)); L((16 - t, 8), (16 - t, 12 - t))
L((16 - t, 4), (16, 4)); L((16 - t, 8), (16, 8))              # jambs
L((16, 4), (16, 6))                                            # the leaf, on the outside line
# south wall, bay from 5 to 11 ft east
L((0, 0), (5, 0)); L((11, 0), (16, 0)); L((t, t), (16 - t, t))
L((5, -2), (5, 0)); L((5 + t, -2 + t), (5 + t, 0))              # bay, west side
L((11, -2), (11, 0)); L((11 - t, -2 + t), (11 - t, 0))          # bay, east side
L((5, -2), (11, -2)); L((5 + t, -2 + t), (11 - t, -2 + t))      # bay, south side
stream = "\n".join(ops).encode()
objs = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R >>",
        b"<< /Length %d >>\nstream\n" % len(stream) + stream + b"\nendstream"]
pdf = b"%PDF-1.4\n"; offs = []
for i, o in enumerate(objs):
    offs.append(len(pdf)); pdf += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
xref = len(pdf)
pdf += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % o for o in offs)
pdf += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)
open(out, "wb").write(pdf)
