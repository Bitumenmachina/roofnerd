# Two more made-up files for the DWG piece: a tilted block set away from the origin beside a body, and bodies on layers not shown.
# Run: venv/bin/python -I gen4.py OUTDIR
import sys, ezdxf
from ezdxf.math import BoundingBox
out = sys.argv[1]

def faces(space, w, d, h, ox=0.0, oy=0.0, layer="0"):
    v = [(ox,oy,0),(ox+w,oy,0),(ox+w,oy+d,0),(ox,oy+d,0),(ox,oy,h),(ox+w,oy,h),(ox+w,oy+d,h),(ox,oy+d,h)]
    for a,b,c,e in [(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]:
        space.add_3dface([v[a],v[b],v[c],v[e]], dxfattribs={"layer": layer})

def new(units=1):
    d = ezdxf.new("R2000"); d.header["$INSUNITS"] = units; return d

# the box of faces at the origin, and a block holding the same box set on its side (its up along the model's x),
# its place given as a tilted block's is: (10, 5, 40) along its own three directions
d = new(); b = d.blocks.new("BOX"); faces(b, 24, 18, 34.5)
m = d.modelspace(); faces(m, 24, 18, 34.5)
ins = m.add_blockref("BOX", (10, 5, 40), dxfattribs={"extrusion": (1, 0, 0)})
bb = BoundingBox()
for e in ins.virtual_entities():
    bb.extend([e.dxf.vtx0, e.dxf.vtx1, e.dxf.vtx2, e.dxf.vtx3])
print("tilted block alone, by ezdxf:", [round(x, 4) for x in bb.extmin], [round(x, 4) for x in bb.extmax])
d.saveas(out + "/block-tilted-away.dxf")

# the box on layer 0; a box 60 x 60 x 60 on a frozen layer; a face out to x 100 on a layer switched off
d = new(); m = d.modelspace(); faces(m, 24, 18, 34.5)
d.layers.add("CLEARANCE").freeze(); d.layers.add("SWING").off()
faces(m, 60, 60, 60, layer="CLEARANCE")
m.add_3dface([(0,0,0),(100,0,0),(100,10,0),(0,10,0)], dxfattribs={"layer": "SWING"})
d.saveas(out + "/box-and-hidden.dxf")
