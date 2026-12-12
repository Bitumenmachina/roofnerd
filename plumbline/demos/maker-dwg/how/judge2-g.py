import sys, ezdxf
out = sys.argv[1]
def new(u=1):
    d = ezdxf.new("R2000"); d.header["$INSUNITS"] = u; return d
def boxv(w=24, d=18, h=34.5, o=(0, 0, 0)):
    ox, oy, oz = o
    v = [(ox,oy,oz),(ox+w,oy,oz),(ox+w,oy+d,oz),(ox,oy+d,oz),(ox,oy,oz+h),(ox+w,oy,oz+h),(ox+w,oy+d,oz+h),(ox,oy+d,oz+h)]
    f = [(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    return v, f
def faces(sp, w=24, d=18, h=34.5, o=(0,0,0), layer="0", invisible=0):
    v, f = boxv(w, d, h, o)
    for fa in f: sp.add_3dface([v[i] for i in fa], dxfattribs={"layer": layer, "invisible": invisible})
def own(pf):
    for x in pf.vertices: x.dxf.owner = pf.dxf.handle
    if pf.seqend is not None: pf.seqend.dxf.owner = pf.dxf.handle
def pface(sp, w=24, d=18, h=34.5, o=(0,0,0), layer="0"):
    v, f = boxv(w, d, h, o)
    pf = sp.add_polyface(dxfattribs={"layer": layer}); pf.append_faces([[v[i] for i in fa] for fa in f]); pf.optimize(); own(pf); return pf
def save(d, n): d.saveas(f"{out}/{n}.dxf")
SAT = ["700 0 1 0","24 Made up box test","8 trial 5 none 8 none 1 1 1 0","1e-06 1e-10","body $-1 -1 $-1 $-1 $-1 #","End-of-ACIS-data"]

# p1 unused point inside
d = new(); msp = d.modelspace(); pf = pface(msp)
vt = pf.vertices; loc = [x for x in vt if x.is_poly_face_mesh_vertex]
nv = list(pf._build_dxf_vertices([(12, 9, 10)], {"flags": 192}))[0]
vt.insert(vt.index(loc[-1]) + 1, nv); pf.dxf.m_count = pf.dxf.m_count + 1; own(pf); save(d, "p1-unused-inside")
# p2 sliver far
d = new(); faces(d.modelspace()); d.modelspace().add_3dface([(5000,0,0),(5000,0,0),(5000,0,0),(5000.001,0,0)]); save(d, "p2-sliver-far")
# p2b sliver with 1e-9 length
d = new(); faces(d.modelspace()); d.modelspace().add_3dface([(5000,0,0),(5000,0,0),(5000,0,0),(5000.000000001,0,0)]); save(d, "p2b-sliver-1e-9")
# p3 mesh of one face of no size only
d = new(); pf = d.modelspace().add_polyface(); pf.append_faces([[(7,7,7)]*4]); own(pf); save(d, "p3-mesh-nosize-only")
# p3b box faces + mesh of only no-size faces at 5000
d = new(); faces(d.modelspace()); pf = d.modelspace().add_polyface(); pf.append_faces([[(5000,0,0)]*4]); own(pf); save(d, "p3b-box-and-nosize-mesh")
# p4 block with one face, set at 5000 with scale 0 / 1e-9
for n, s in (("p4a-scale0", 0.0), ("p4b-scale1e-9", 1e-9)):
    d = new(); faces(d.modelspace()); b = d.blocks.new("SQ"); b.add_3dface([(0,0,0),(10,0,0),(10,10,0),(0,10,0)])
    d.modelspace().add_blockref("SQ", (5000, 0, 0), dxfattribs={"xscale": s, "yscale": s, "zscale": s}); save(d, n)
# b1 corner, b2 edge
d = new(); faces(d.modelspace()); faces(d.modelspace(), o=(24, 18, 34.5)); save(d, "b1-corner")
d = new(); faces(d.modelspace()); faces(d.modelspace(), o=(24, 0, 34.5)); save(d, "b2-edge")
d = new(); faces(d.modelspace()); faces(d.modelspace(), o=(24.00004, 0, 0)); save(d, "b3a-gap4e-5")
d = new(); faces(d.modelspace()); faces(d.modelspace(), o=(24.0002, 0, 0)); save(d, "b3b-gap2e-4")
d = new(); faces(d.modelspace(), w=24.00004); faces(d.modelspace(), o=(24.00006, 0, 0)); save(d, "b3c-gap2e-5-straddle")
# b4 block of faces set twice
d = new(); b = d.blocks.new("B"); faces(b); m = d.modelspace(); m.add_blockref("B", (0,0,0)); m.add_blockref("B", (100,0,0)); save(d, "b4-block-twice")
# b5 mesh block in array; b5f face block in array
d = new(); b = d.blocks.new("B"); pface(b); d.modelspace().add_blockref("B", (0,0,0), dxfattribs={"column_count": 3, "column_spacing": 30}); save(d, "b5-mesh-array3")
d = new(); b = d.blocks.new("B"); faces(b); d.modelspace().add_blockref("B", (0,0,0), dxfattribs={"column_count": 3, "column_spacing": 30}); save(d, "b5f-faces-array3")
# b5m block holding a mesh set twice
d = new(); b = d.blocks.new("B"); pface(b); m = d.modelspace(); m.add_blockref("B", (0,0,0)); m.add_blockref("B", (100,0,0)); save(d, "b5m-mesh-block-twice")
# b6 two face boxes, no unit
d = new(0); faces(d.modelspace()); faces(d.modelspace(), o=(100,0,0)); save(d, "b6-two-nounit")
# b7 six one-face meshes
d = new(); v, f = boxv()
for fa in f:
    pf = d.modelspace().add_polyface(); pf.append_faces([[v[i] for i in fa]]); own(pf)
save(d, "b7-six-meshes")
# c xrefs
d = new(); d.add_xref_def("other-part.dwg", "XA"); d.modelspace().add_blockref("XA", (0,0,0)); save(d, "c1-xref-alone")
d = new(); faces(d.modelspace()); d.add_xref_def("a.dwg", "XA"); d.add_xref_def("b.dwg", "XB"); d.modelspace().add_blockref("XA", (50,0,0)); d.modelspace().add_blockref("XB", (90,0,0)); save(d, "c2-two-xrefs")
d = new(); faces(d.modelspace()); d.add_xref_def("a.dwg", "XA"); d.modelspace().add_blockref("XA", (50,0,0)); d.modelspace().add_3dsolid().sat = SAT; save(d, "c3-xref-and-solid")
for n, how in (("c4-xref-off", "off"), ("c5-xref-frozen", "freeze"), ("c6-xref-hidden", "hidden")):
    d = new(); faces(d.modelspace()); d.add_xref_def("a.dwg", "XA"); L = d.layers.add("XL")
    att = {"layer": "XL"}
    if how == "off": L.off()
    if how == "freeze": L.freeze()
    if how == "hidden": att["invisible"] = 1
    d.modelspace().add_blockref("XA", (50,0,0), dxfattribs=att); save(d, n)
# c7 xref inside a block
d = new(); faces(d.modelspace()); d.add_xref_def("a.dwg", "XA"); b = d.blocks.new("H"); b.add_blockref("XA", (0,0,0)); d.modelspace().add_blockref("H", (50,0,0)); save(d, "c7-xref-in-block")
# s sheets
d = new(); faces(d.layout("Layout1")); l2 = d.layouts.new("Layout2"); faces(l2); save(d, "s1-two-sheets")
d = new(); faces(d.modelspace()); faces(d.layout("Layout1"), w=100); save(d, "s2-model-and-sheet")
d = new(); d.modelspace().add_line((0,0,0),(60,0,0)); faces(d.layout("Layout1")); l2 = d.layouts.new("Layout2"); faces(l2); save(d, "s3-line-two-sheet-bodies")
# h hidden
d = new(); faces(d.modelspace()); d.modelspace().add_3dface([(0,0,0),(200,0,0),(200,0,90),(0,0,90)], dxfattribs={"invisible": 1}); save(d, "h1-hidden-face-top")
d = new(); faces(d.modelspace()); b = d.blocks.new("BIG"); faces(b, 60, 60, 60); d.modelspace().add_blockref("BIG", (0,0,0), dxfattribs={"invisible": 1}); save(d, "h2-hidden-block")
d = new(); d.layers.add("OFF").off(); faces(d.modelspace()); d.modelspace().add_3dface([(0,0,0),(200,0,0),(200,0,90),(0,0,90)], dxfattribs={"invisible": 1, "layer": "OFF"}); save(d, "h3-hidden-and-off")
d = new(); faces(d.modelspace(), invisible=1); save(d, "h4-all-hidden")
d = new(); d.layers.add("OFF").off(); faces(d.modelspace(), invisible=1); d.modelspace().add_3dface([(0,0,0),(200,0,0),(200,0,90),(0,0,90)], dxfattribs={"layer": "OFF"}); save(d, "h5-all-hidden-and-off")
# u units
d = new(10); faces(d.modelspace(), 2/3, 0.5, 34.5/36); save(d, "u1-yd")
d = new(21); faces(d.modelspace(), 1, 1, 1); save(d, "u2-usft-1")
d = new(2); faces(d.modelspace(), 1, 1, 1); save(d, "u2-ft-1")
d = new(21); faces(d.modelspace(), 1000, 1, 1); save(d, "u3-usft-1000")
d = new(14); faces(d.modelspace(), 6.096, 4.572, 8.763); save(d, "u4-dm")
for code, nm in ((3, "mile"), (7, "km"), (8, "uin"), (9, "mil"), (11, "angstrom"), (12, "nm"), (13, "um"), (15, "dam"), (16, "hm"), (17, "gm"), (18, "au"), (19, "ly"), (20, "pc"), (22, "code22"), (25, "code25")):
    d = new(code); faces(d.modelspace(), 1, 1, 1); save(d, f"u5-{nm}")
# t tiny and flat
for n, s in (("t1-4e-5", 0.00004), ("t2-5e-5", 0.00005), ("t3-6e-5", 0.00006), ("t4-1e-4", 0.0001)):
    d = new(); faces(d.modelspace(), s, s, s); save(d, n)
d = new(); d.modelspace().add_3dface([(0,0,0),(24,0,0),(24,18,0),(0,18,0)]); save(d, "t5-flat")
d = new(4); faces(d.modelspace(), 0.001, 0.001, 0.001); save(d, "t6-mm-tiny")
