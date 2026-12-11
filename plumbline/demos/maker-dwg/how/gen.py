# Made-up bodies as DXF. Run: venv/bin/python -I gen.py OUTDIR
import sys, ezdxf
out = sys.argv[1]

def box(w, d, h, ox=0.0):
    v = [(ox,0,0),(ox+w,0,0),(ox+w,d,0),(ox,d,0),(ox,0,h),(ox+w,0,h),(ox+w,d,h),(ox,d,h)]
    f = [(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    return v, f

def new(units):
    d = ezdxf.new("R2000")
    d.header["$INSUNITS"] = units
    return d

def pface(msp, w, d, h, ox=0.0):
    v, f = box(w, d, h, ox)
    pf = msp.add_polyface()
    pf.append_faces([[v[i] for i in face] for face in f])
    pf.optimize()
    # LibreDWG decides VERTEX_PFACE vs VERTEX_MESH from the vertex's owner (330): it must be the polyline
    for vtx in pf.vertices: vtx.dxf.owner = pf.dxf.handle
    if pf.seqend is not None: pf.seqend.dxf.owner = pf.dxf.handle

def meshent(msp, w, d, h, ox=0.0):
    v, f = box(w, d, h, ox)
    m = msp.add_mesh()
    with m.edit_data() as md:
        md.vertices = v
        md.faces = [list(x) for x in f]

for name, units, dims, fn in [
    ("a1-pface-in", 1, (24,18,34.5), pface), ("a2-mesh-in", 1, (24,18,34.5), meshent),
    ("b1-pface-mm", 4, (610,457,876), pface), ("b2-mesh-mm", 4, (610,457,876), meshent),
    ("c1-pface-nounit", 0, (24,18,34.5), pface), ("c2-mesh-nounit", 0, (24,18,34.5), meshent),
]:
    d = new(units); fn(d.modelspace(), *dims); d.saveas(f"{out}/{name}.dxf")

# d: a 3DSOLID. ezdxf has no modeller; ACIS text has to be written by hand. Here: a made-up
# minimal SAT body text (header only, no real topology) to see what the tools do with the entity.
d = new(1); s = d.modelspace().add_3dsolid()
s.sat = ["700 0 1 0","24 Made up box test","8 trial 5 none 8 none 1 1 1 0","1e-06 1e-10","body $-1 -1 $-1 $-1 $-1 #","End-of-ACIS-data"]
d.saveas(f"{out}/d-3dsolid-in.dxf")

# e: block holding the box (pface), inserted once, scaled 2 in x
d = new(1)
blk = d.blocks.new("BOX24")
pface(blk, 24, 18, 34.5)
d.modelspace().add_blockref("BOX24", (0,0,0), dxfattribs={"xscale": 2.0, "yscale": 1.0, "zscale": 1.0})
d.saveas(f"{out}/e-block-x2-in.dxf")
d = new(1)
blk = d.blocks.new("BOX24"); meshent(blk, 24, 18, 34.5)
d.modelspace().add_blockref("BOX24", (0,0,0), dxfattribs={"xscale": 2.0})
d.saveas(f"{out}/e2-block-mesh-x2-in.dxf")

# f: two boxes apart (second at x 100..124)
d = new(1); pface(d.modelspace(), 24,18,34.5); pface(d.modelspace(), 24,18,34.5, ox=100); d.saveas(f"{out}/f1-two-pface-in.dxf")
d = new(1); meshent(d.modelspace(), 24,18,34.5); meshent(d.modelspace(), 24,18,34.5, ox=100); d.saveas(f"{out}/f2-two-mesh-in.dxf")

# g: the same box as six 3DFACE entities (units in); h: MESH written from an R2018 DXF (its class table has MESH)
def faces3d(msp, w, d, h, ox=0.0):
    v, f = box(w, d, h, ox)
    for face in f:
        msp.add_3dface([v[i] for i in face])
d = new(1); faces3d(d.modelspace(), 24,18,34.5); d.saveas(f"{out}/g1-3dface-in.dxf")
d = new(4); faces3d(d.modelspace(), 610,457,876); d.saveas(f"{out}/g2-3dface-mm.dxf")
d = new(0); faces3d(d.modelspace(), 24,18,34.5); d.saveas(f"{out}/g3-3dface-nounit.dxf")
d = new(1); faces3d(d.modelspace(), 24,18,34.5); faces3d(d.modelspace(), 24,18,34.5, ox=100); d.saveas(f"{out}/g4-two-3dface-in.dxf")
d = new(1); blk = d.blocks.new("BOX24"); faces3d(blk, 24,18,34.5)
d.modelspace().add_blockref("BOX24", (0,0,0), dxfattribs={"xscale": 2.0}); d.saveas(f"{out}/g5-block-3dface-x2-in.dxf")
for ver in ("R2007", "R2018"):
    d = ezdxf.new(ver); d.header["$INSUNITS"] = 1; meshent(d.modelspace(), 24,18,34.5); d.saveas(f"{out}/h-mesh-{ver.lower()}-in.dxf")
