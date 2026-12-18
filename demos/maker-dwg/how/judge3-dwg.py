import sys, ezdxf
out = sys.argv[1]
def new(u=1):
    d = ezdxf.new("R2000"); d.header["$INSUNITS"] = u; return d
def boxv(w=24, d=18, h=34.5, o=(0, 0, 0)):
    ox, oy, oz = o
    v = [(ox,oy,oz),(ox+w,oy,oz),(ox+w,oy+d,oz),(ox,oy+d,oz),(ox,oy,oz+h),(ox+w,oy,oz+h),(ox+w,oy+d,oz+h),(ox,oy+d,oz+h)]
    f = [(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    return v, f
def faces(sp, **k):
    v, f = boxv(**k)
    for fa in f: sp.add_3dface([v[i] for i in fa])
def own(pf):
    for x in pf.vertices: x.dxf.owner = pf.dxf.handle
    if pf.seqend is not None: pf.seqend.dxf.owner = pf.dxf.handle
def pface(sp, layer="0", tri=False, **k):
    v, f = boxv(**k)
    if tri:
        fl = []
        for fa in f: fl += [[v[fa[0]], v[fa[1]], v[fa[2]]], [v[fa[0]], v[fa[2]], v[fa[3]]]]
    else:
        fl = [[v[i] for i in fa] for fa in f]
    pf = sp.add_polyface(dxfattribs={"layer": layer}); pf.append_faces(fl); pf.optimize(); own(pf); return pf
def records(pf): return [x for x in pf.vertices if x.is_face_record]
def save(d, n): d.saveas(f"{out}/{n}.dxf")
SCALE0 = []  # names whose insert scale must be written by hand afterwards: (name, which codes)
def sq(d):
    b = d.blocks.new("SQ"); b.add_3dface([(0,0,0),(10,0,0),(10,10,0),(0,10,0)]); return b
# point 2: ezdxf refuses scale 0, so write 7.25 as a marker and replace by hand in the DXF text
M = 7.25
d = new(); faces(d.modelspace()); sq(d); d.modelspace().add_blockref("SQ", (5000,0,0), dxfattribs={"xscale": M, "yscale": 1, "zscale": 1}); save(d, "n1-scale-0xx")
d = new(); faces(d.modelspace()); sq(d); d.modelspace().add_blockref("SQ", (5000,0,0), dxfattribs={"xscale": M, "yscale": M, "zscale": 1}); save(d, "n2-scale-00x")
d = new(); faces(d.modelspace()); sq(d); o = d.blocks.new("OUTER"); o.add_blockref("SQ", (0,0,0)); d.modelspace().add_blockref("OUTER", (5000,0,0), dxfattribs={"xscale": M, "yscale": M, "zscale": M}); save(d, "n3-outer-scale0")
d = new(); faces(d.modelspace()); sq(d); o = d.blocks.new("OUTER"); o.add_blockref("SQ", (100,0,0)); d.modelspace().add_blockref("OUTER", (5000,0,0), dxfattribs={"xscale": M, "yscale": M, "zscale": M}); save(d, "n3b-outer-scale0-offset")
d = new(); faces(d.modelspace()); b = d.blocks.new("MB"); pface(b); d.modelspace().add_blockref("MB", (5000,0,0), dxfattribs={"xscale": M, "yscale": M, "zscale": M}); save(d, "n4-mesh-scale0")
d = new(); faces(d.modelspace()); sq(d); d.modelspace().add_blockref("SQ", (5000,0,0), dxfattribs={"xscale": 1, "yscale": 1, "zscale": M}); save(d, "n5-scale-11z0")
d = new(); faces(d.modelspace()); sq(d); d.modelspace().add_blockref("SQ", (5000,0,0), dxfattribs={"xscale": M, "yscale": M, "zscale": M, "rotation": 30, "extrusion": (0.3, 0.2, 0.932737905)}); save(d, "n6-scale0-turned-tilted")
d = new(); faces(d.modelspace()); sq(d); d.modelspace().add_blockref("SQ", (5000,0,0), dxfattribs={"xscale": M, "yscale": M, "zscale": M, "column_count": 3, "column_spacing": 30}); save(d, "n8-scale0-minsert")
# point 3
d = new(); b = d.blocks.new("TWO"); pface(b); pface(b, o=(50,0,0)); m = d.modelspace(); m.add_blockref("TWO", (0,0,0)); m.add_blockref("TWO", (200,0,0)); save(d, "m1-two-mesh-block-twice")
d = new(); b = d.blocks.new("B"); pface(b); d.modelspace().add_blockref("B", (0,0,0), dxfattribs={"column_count": 2, "column_spacing": 30, "row_count": 3, "row_spacing": 20}); save(d, "m2-mesh-grid-2x3")
d = new(); b = d.blocks.new("THREE"); [pface(b, w=8, o=(8*i,0,0)) for i in range(3)]; d.modelspace().add_blockref("THREE", (0,0,0)); save(d, "m3-three-meshes-once")
d = new(); i = d.blocks.new("IN"); pface(i); o = d.blocks.new("OUT"); o.add_blockref("IN", (0,0,0)); o.add_blockref("IN", (30,0,0)); d.modelspace().add_blockref("OUT", (0,0,0)); save(d, "m4-block-of-block-twice")
d = new(); b = d.blocks.new("B"); pface(b); pface(d.modelspace()); d.modelspace().add_blockref("B", (100,0,0)); save(d, "m5-loose-and-block")
d = new(); b = d.blocks.new("B"); pface(b); d.modelspace().add_blockref("B", (0,0,0), dxfattribs={"column_count": 3, "column_spacing": 0.0}); save(d, "m7-array-spacing0")
# point 4
def bad(pf, val=99, which=0, rec=0):
    r = records(pf)[rec]; setattr(r.dxf, "vtx%d" % which, val)
d = new(); bad(pface(d.modelspace())); save(d, "b1-mesh-corner99")
d = new(); b = d.blocks.new("B"); bad(pface(b)); m = d.modelspace(); m.add_blockref("B", (0,0,0)); m.add_blockref("B", (100,0,0)); save(d, "b2-bad-in-block-twice")
d = new(); faces(d.modelspace()); b = d.blocks.new("B"); bad(pface(b, o=(500,0,0))); save(d, "b3-bad-block-not-set")
d = new(); d.layers.add("OFF").off(); faces(d.modelspace()); bad(pface(d.modelspace(), layer="OFF", o=(500,0,0))); save(d, "b4-bad-on-off-layer")
d = new(); bad(pface(d.modelspace()), val=-99); save(d, "b5-mesh-corner-minus99")
d = new(); pf = pface(d.modelspace(), tri=True); save(d, "b6-good-triangles")
d = new(); pf = pface(d.modelspace())
for r in records(pf): r.dxf.vtx0 = -abs(r.dxf.vtx0); r.dxf.vtx2 = -abs(r.dxf.vtx2)
save(d, "b7-good-negative-edges")
d = new(); pface(d.modelspace()); bad(pface(d.modelspace(), o=(100,0,0))); save(d, "b8-one-of-two-bad")
d = new(); bad(pface(d.modelspace()), val=9, which=1); save(d, "b10-corner9-of-8")
