# Three more made-up files for the DWG piece. Run: venv/bin/python -I gen2.py OUTDIR
import sys, ezdxf
out = sys.argv[1]

def faces(space, w, d, h, ox=0.0, oy=0.0):
    v = [(ox,oy,0),(ox+w,oy,0),(ox+w,oy+d,0),(ox,oy+d,0),(ox,oy,h),(ox+w,oy,h),(ox+w,oy+d,h),(ox,oy+d,h)]
    for a,b,c,e in [(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]:
        space.add_3dface([v[a],v[b],v[c],v[e]])

def new(units):
    d = ezdxf.new("R2000"); d.header["$INSUNITS"] = units; return d

# a drawing only: a plan and a front view side by side, lines and a circle, no body. Inches.
d = new(1); m = d.modelspace()
for x0, w, h in [(0, 24, 18), (40, 24, 34.5)]:
    m.add_line((x0,0),(x0+w,0)); m.add_line((x0+w,0),(x0+w,h)); m.add_line((x0+w,h),(x0,h)); m.add_line((x0,h),(x0,0))
m.add_circle((12, 9), 2)
d.saveas(out + "/drawing-only.dxf")

# a box in the model, and on a paper sheet a face 1,000 wide. Inches.
d = new(1); faces(d.modelspace(), 24, 18, 34.5)
lay = d.layouts.new("Sheet 1"); lay.add_3dface([(0,0,0),(1000,0,0),(1000,700,0),(0,700,0)])
d.saveas(out + "/box-and-sheet.dxf")

# a box stated in feet: 2 x 1.5 x 2.875 ft
d = new(2); faces(d.modelspace(), 2, 1.5, 2.875)
d.saveas(out + "/box-faces-ft.dxf")
