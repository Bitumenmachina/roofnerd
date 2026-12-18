import sys, ezdxf
out=sys.argv[1]
d=ezdxf.new("R2000"); d.header["$INSUNITS"]=1; msp=d.modelspace()
# a row of 150 small faces, each 1 x 1 x 1 cube faces placed along x every 2 in: x 0..299
for k in range(150):
    ox=2*k
    v=[(ox,0,0),(ox+1,0,0),(ox+1,1,0),(ox,1,0),(ox,0,1),(ox+1,0,1),(ox+1,1,1),(ox,1,1)]
    for fa in [(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]:
        msp.add_3dface([v[i] for i in fa])
d.saveas(f"{out}/row150.dxf")
