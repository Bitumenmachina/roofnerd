# Four more made-up files for the DWG piece: a body among notes, and blocks turned, nested and tilted.
# Run: venv/bin/python -I gen3.py OUTDIR
import sys, ezdxf
out = sys.argv[1]

def faces(space, w, d, h, ox=0.0, oy=0.0):
    v = [(ox,oy,0),(ox+w,oy,0),(ox+w,oy+d,0),(ox,oy+d,0),(ox,oy,h),(ox+w,oy,h),(ox+w,oy+d,h),(ox,oy+d,h)]
    for a,b,c,e in [(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]:
        space.add_3dface([v[a],v[b],v[c],v[e]])

def new(units=1):
    d = ezdxf.new("R2000"); d.header["$INSUNITS"] = units; return d

# the box, and round it what a drawing carries: a line under it 60 long, a line up 50, a circle, a note
d = new(); m = d.modelspace(); faces(m, 24, 18, 34.5)
m.add_line((-18, -6, 0), (42, -6, 0)); m.add_line((-6, 0, 0), (-6, 0, 50)); m.add_circle((12, 9), 30)
m.add_text("BASE BOX 24", dxfattribs={"height": 2, "insert": (0, -12, 0)})
m.add_attdef("MODEL", (0, -16), dxfattribs={"height": 2})   # a label to be filled in: a kind the reader names and does not read
m.add_ray((0, 0, 0), (1, 0, 0))                                # a construction line without end
d.saveas(out + "/box-with-notes.dxf")

# a block holding the box, set at (10, 5, 0) and turned 90 degrees
d = new(); b = d.blocks.new("BOX"); faces(b, 24, 18, 34.5)
d.modelspace().add_blockref("BOX", (10, 5, 0), dxfattribs={"rotation": 90})
d.saveas(out + "/box-in-block-turned.dxf")

# a block in a block: BOX inside PAIR at twice its width; PAIR set in the model turned 90 degrees
d = new(); b = d.blocks.new("BOX"); faces(b, 24, 18, 34.5)
p = d.blocks.new("PAIR"); p.add_blockref("BOX", (0, 0, 0), dxfattribs={"xscale": 2})
d.modelspace().add_blockref("PAIR", (0, 0, 0), dxfattribs={"rotation": 90})
d.saveas(out + "/block-in-block.dxf")

# a block holding the box, set tilted: its up is the model's x
d = new(); b = d.blocks.new("BOX"); faces(b, 24, 18, 34.5)
d.modelspace().add_blockref("BOX", (0, 0, 0), dxfattribs={"extrusion": (1, 0, 0)})
d.saveas(out + "/box-in-block-tilted.dxf")
