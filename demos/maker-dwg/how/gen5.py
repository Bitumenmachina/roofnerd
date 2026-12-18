# Three more made-up files for the DWG piece: a block set on a layer switched off, a block set on a frozen layer, and a body that is not shown at all.
# Run: venv/bin/python -I gen5.py OUTDIR
import sys, ezdxf
out = sys.argv[1]

def faces(space, w, d, h, ox=0.0, oy=0.0, layer="0"):
    v = [(ox,oy,0),(ox+w,oy,0),(ox+w,oy+d,0),(ox,oy+d,0),(ox,oy,h),(ox+w,oy,h),(ox+w,oy+d,h),(ox,oy+d,h)]
    for a,b,c,e in [(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]:
        space.add_3dface([v[a],v[b],v[c],v[e]], dxfattribs={"layer": layer})

def new(units=1):
    d = ezdxf.new("R2000"); d.header["$INSUNITS"] = units; return d

# a block holding the box on a layer of its own (BODY, on) and a box 60 x 60 x 60 on layer 0; the block set on a layer
# switched off (SYMBOLS): what is on layer 0 in the block takes the block's layer and does not show; the box on BODY shows
d = new(); d.layers.add("BODY"); d.layers.add("SYMBOLS").off()
b = d.blocks.new("PARTS"); faces(b, 24, 18, 34.5, layer="BODY"); faces(b, 60, 60, 60)
d.modelspace().add_blockref("PARTS", (0, 0, 0), dxfattribs={"layer": "SYMBOLS"})
d.saveas(out + "/block-on-off-layer.dxf")

# the box on layer 0; a block holding a box 60 x 60 x 60 on a layer of its own (BODY, on), set on a frozen layer (HOLD):
# a block set on a frozen layer does not show, whatever layers its parts are on
d = new(); d.layers.add("BODY"); d.layers.add("HOLD").freeze()
b = d.blocks.new("CLEAR"); faces(b, 60, 60, 60, layer="BODY")
m = d.modelspace(); faces(m, 24, 18, 34.5)
m.add_blockref("CLEAR", (0, 0, 0), dxfattribs={"layer": "HOLD"})
d.saveas(out + "/block-on-frozen-layer.dxf")

# the box alone, on a frozen layer (HOLD): nothing in the file is shown
d = new(); d.layers.add("HOLD").freeze()
faces(d.modelspace(), 24, 18, 34.5, layer="HOLD")
d.saveas(out + "/all-hidden.dxf")
