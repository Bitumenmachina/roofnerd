# The made-up sheet of demos/bandwalls.md (every size invented): a building 30 ft by 14 ft outside whose new walls are drawn
# as solid bands, filled 50 % grey and stroked black, cut at every door and window, mitred at one corner and run through at
# the others, with a bay to the south; at 1/4 in to the foot (18 points a foot) on a sheet 1224 pt by 792 pt (11 x 17 in:
# the 792 by 612 of the page's first writing left the standing house off the sheet, demos/bandwalls.md, line b0).
# Also on it, and not new walls: a shelf and a counter's back as pairs of thin lines, the standing house as two thin lines
# with light hatching between them, a wall to come down as two dashed lines, dimension lines with ticks, the room names.
# Python 3, standard library only.  python3 demos/bandwalls.py <out.pdf>
import sys
out = sys.argv[1]
K, OX, OY = 18.0, 180.0, 150.0          # points a foot; where the building's south-west outside corner is on the page
W, H = 1224, 792
def P(x, y): return (OX + x * K, OY + y * K)
ops = []
def poly(pts):
    """A new wall's band: a shape filled 50 % grey and stroked black."""
    s = ["0.5 g 0 G 0.5 w"]
    for i, (x, y) in enumerate(pts):
        px, py = P(x, y)
        s.append(f"{px:.3f} {py:.3f} {'m' if i == 0 else 'l'}")
    s.append("h B")
    ops.append("\n".join(s))
def rect(x0, y0, x1, y1): poly([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
def L(a, b, grey=0.0, w=0.25, dash=None):
    (x0, y0), (x1, y1) = P(*a), P(*b)
    d = f"[{dash[0]} {dash[1]}] 0 d" if dash else "[] 0 d"
    ops.append(f"{grey} G {w} w {d} {x0:.3f} {y0:.3f} m {x1:.3f} {y1:.3f} l S")
def arc(c, r, a0, a1):
    """A quarter of a door's swing, as one curve (a curve is known to the reader by its ends)."""
    import math
    (cx, cy) = c
    k = 4 / 3 * math.tan((a1 - a0) / 4)
    p0 = (cx + r * math.cos(a0), cy + r * math.sin(a0)); p3 = (cx + r * math.cos(a1), cy + r * math.sin(a1))
    p1 = (p0[0] - k * r * math.sin(a0), p0[1] + k * r * math.cos(a0)); p2 = (p3[0] + k * r * math.sin(a1), p3[1] - k * r * math.cos(a1))
    q = [P(*p) for p in (p0, p1, p2, p3)]
    ops.append("0 G 0.25 w [] 0 d %.3f %.3f m %.3f %.3f %.3f %.3f %.3f %.3f c S" % (q[0] + q[1] + q[2] + q[3]))
def text(x, y, s, size=9):
    px, py = P(x, y)
    ops.append(f"0 g BT /F1 {size} Tf {px:.3f} {py:.3f} Td ({s}) Tj ET")

# ---- the new walls, as bands ----
t, p = 0.5, 4 / 12
# West: y 0.5 to 5, and y 9 up to the mitre at the north-west corner; a window between.
rect(0, 0.5, t, 5)
poly([(0, 9), (t, 9), (t, 14 - t), (0, 14)])
# North, west part: from the mitre to x 4.
poly([(0, 14), (4, 14), (4, 14 - t), (t, 14 - t)])
# North, east part, and East: one shape, an L.
poly([(7, 14 - t), (7, 14), (30, 14), (30, t), (30 - t, t), (30 - t, 14 - t)])
# South, run through at both corners: x 0 to 7, and 13 to 30; the bay's mouth between.
rect(0, 0, 7, t)
rect(13, 0, 30, t)
# The bay, 2 ft out: front in two bands with a window between; its returns.
rect(7, -2, 8.5, -2 + t)
rect(11.5, -2, 13, -2 + t)
rect(7, -2 + t, 7 + t, 0)
rect(13 - t, -2 + t, 13, 0)
# Partition, x 20 to 20 ft 4 in: y 0.5 to 3, and 5.5 to 13.5; a door between.
rect(20, t, 20 + p, 3)
rect(20, 5.5, 20 + p, 14 - t)
# Partition, y 8 to 8 ft 4 in, from the other partition to the east wall.
rect(20 + p, 8, 30 - t, 8 + p)

# ---- openings drawn in the gaps ----
L((1 / 6, 5), (1 / 6, 9)); L((1 / 3, 5), (1 / 3, 9))                       # the west window's glass: two lines across the gap
L((8.5, -2 + 1 / 6), (11.5, -2 + 1 / 6)); L((8.5, -2 + 1 / 3), (11.5, -2 + 1 / 3))   # the bay's window
L((4, 14 - t), (4, 14 - t - 3)); arc((4, 14 - t), 3, -3.14159265 / 2, 0)  # the north door: its leaf, and its swing
L((20 + p, 3), (20 + p + 2.5, 3)); arc((20 + p, 3), 2.5, 0, 3.14159265 / 2)  # the partition's door

# ---- not new walls ----
L((9, 12.4), (17, 12.4)); L((9, 13 + 2.8 / 12), (17, 13 + 2.8 / 12))       # a shelf: two lines 10 in apart, 8 ft long
L((28.9, 2), (28.9, 7)); L((29 + 2.8 / 12, 2), (29 + 2.8 / 12, 7))         # a counter's back: two lines 4 in apart, 5 ft long
# The standing house: two walls, an L from (30, 14) 12 ft east and then 10 ft south, as two thin lines 8 in apart, hatched.
q = 8 / 12
L((30, 14), (42, 14)); L((30, 14 - q), (42 - q, 14 - q))
L((42, 14), (42, 4)); L((42 - q, 14 - q), (42 - q, 4)); L((42 - q, 4), (42, 4))
x = 30.25
while x < 42 - q:                                                          # hatching, light, at 45 degrees, every 6 in
    L((x, 14 - q), (x + q, 14), grey=0.6, w=0.2); x += 0.5
y = 4.25
while y < 14 - q - 0.5:
    L((42 - q, y), (42, y + q), grey=0.6, w=0.2); y += 0.5
# A wall to come down: two dashed lines 6 in apart, 8 ft long, in the big room.
L((8, 6), (16, 6), dash=(4, 3)); L((8, 6.5), (16, 6.5), dash=(4, 3))
# Dimension lines with ticks and extension lines: 2 ft and 3 ft outside the west wall, and outside the bay to the south.
def dim_h(y, xs, ext_from):
    L((xs[0], y), (xs[-1], y))
    for x in xs:
        L((x, ext_from), (x, y - 0.25))
        (px, py) = P(x, y); ops.append(f"0 G 0.25 w [] 0 d {px - 3:.3f} {py - 3:.3f} m {px + 3:.3f} {py + 3:.3f} l S")
    for a, b in zip(xs, xs[1:]):
        text((a + b) / 2 - 0.6, y + 0.15, "%d'-0\"" % (b - a), 7)
def dim_v(x, ys, ext_from):
    L((x, ys[0]), (x, ys[-1]))
    for y in ys:
        L((ext_from, y), (x - 0.25, y))
        (px, py) = P(x, y); ops.append(f"0 G 0.25 w [] 0 d {px - 3:.3f} {py - 3:.3f} m {px + 3:.3f} {py + 3:.3f} l S")
    for a, b in zip(ys, ys[1:]):
        text(x - 1.1 if len(ys) == 2 else x + 0.15, (a + b) / 2, "%d'-0\"" % (b - a), 7)
dim_h(-4, [0, 7, 13, 30], -2.25); dim_h(-5, [0, 30], -4.25)
dim_v(-2, [0, 5, 9, 14], -0.25); dim_v(-3, [0, 14], -2.25)
# The room names.
text(8, 9, "LIVING"); text(23.5, 4, "BEDROOM"); text(23.5, 11, "BATH"); text(8.8, -1.2, "BAY")

stream = "\n".join(ops).encode()
objs = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 %d %d] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>" % (W, H),
        b"<< /Length %d >>\nstream\n" % len(stream) + stream + b"\nendstream",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"]
pdf = b"%PDF-1.4\n"; offs = []
for i, o in enumerate(objs):
    offs.append(len(pdf)); pdf += b"%d 0 obj\n" % (i + 1) + o + b"\nendobj\n"
xref = len(pdf)
pdf += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objs) + 1) + b"".join(b"%010d 00000 n \n" % o for o in offs)
pdf += b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objs) + 1, xref)
open(out, "wb").write(pdf)
