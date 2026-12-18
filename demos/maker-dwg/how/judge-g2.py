import sys, ezdxf
out=sys.argv[1]
def new(u=1):
    d=ezdxf.new("R2000"); d.header["$INSUNITS"]=u; return d
def box(w=24,d=18,h=34.5,o=(0,0,0)):
    ox,oy,oz=o
    v=[(ox,oy,oz),(ox+w,oy,oz),(ox+w,oy+d,oz),(ox,oy+d,oz),(ox,oy,oz+h),(ox+w,oy,oz+h),(ox+w,oy+d,oz+h),(ox,oy+d,oz+h)]
    f=[(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    return v,f
def faces(sp,o=(0,0,0),layer="0"):
    v,f=box(o=o)
    for fa in f: sp.add_3dface([v[i] for i in fa],dxfattribs={"layer":layer})
# T11 polyface with an unused vertex
d=new(); msp=d.modelspace(); v,f=box()
pf=msp.add_polyface(); pf.append_faces([[v[i] for i in fa] for fa in f]); pf.optimize()
# add an extra vertex not used by any face: insert a vertex before the face records
vtxs=pf.vertices
loc=[x for x in vtxs if x.is_poly_face_mesh_vertex]
nv=list(pf._build_dxf_vertices([(500,0,0)],{"flags":192}))[0]
vtxs.insert(vtxs.index(loc[-1])+1,nv)
pf.dxf.m_count = pf.dxf.m_count+1
for x in pf.vertices: x.dxf.owner=pf.dxf.handle
if pf.seqend is not None: pf.seqend.dxf.owner=pf.dxf.handle
d.saveas(f"{out}/t11-unused-point.dxf")
# T25 xref
d=new(); faces(d.modelspace())
d.add_xref_def("other-part.dwg","OTHERPART")
d.modelspace().add_blockref("OTHERPART",(50,0,0))
d.saveas(f"{out}/t25-xref.dxf")
# 3D polymesh M x N (a 3x3 grid, warped) 
d=new(); m=d.modelspace().add_polymesh(size=(3,3))
for i in range(3):
    for j in range(3): m.set_mesh_vertex((i,j),(i*12,j*9,(i+j)*5))
for x in m.vertices: x.dxf.owner=m.dxf.handle
if m.seqend is not None: m.seqend.dxf.owner=m.dxf.handle
d.saveas(f"{out}/t12-polymesh.dxf")
# Insert with attributes, + mtext
d=new(); b=d.blocks.new("B"); faces(b); b.add_attdef("TAG",(0,0,40))
r=d.modelspace().add_blockref("B",(0,0,0)); r.add_attrib("TAG","made up",(0,0,40))
d.modelspace().add_mtext("note"); d.saveas(f"{out}/t14-attribs.dxf")
# solid on a frozen layer with the box shown: per call 323 point 2, sizes given
d=new(); d.layers.add("FZ").freeze(); faces(d.modelspace())
s=d.modelspace().add_3dsolid(dxfattribs={"layer":"FZ"}); s.sat=["700 0 1 0","24 Made up box test","8 trial 5 none 8 none 1 1 1 0","1e-06 1e-10","body $-1 -1 $-1 $-1 $-1 #","End-of-ACIS-data"]
d.saveas(f"{out}/t27-solid-frozen.dxf")
# region shown beside the box: sizes Unknown
d=new(); faces(d.modelspace()); d.modelspace().add_region().sat=["700 0 1 0","24 Made up box test","8 trial 5 none 8 none 1 1 1 0","1e-06 1e-10","body $-1 -1 $-1 $-1 $-1 #","End-of-ACIS-data"]
d.saveas(f"{out}/t28-region.dxf")
# huge minsert: 20000 x 20000
d=new(); b=d.blocks.new("B"); faces(b)
d.modelspace().add_blockref("B",(0,0,0),dxfattribs={"column_count":20000,"row_count":20000,"column_spacing":30,"row_spacing":25}); d.saveas(f"{out}/t23-huge-minsert.dxf")
# block set with zscale 0
d=new(); b=d.blocks.new("B"); faces(b); d.modelspace().add_blockref("B",(0,0,0),dxfattribs={"zscale":0.0}); d.saveas(f"{out}/t36-zscale0.dxf")
# body of 2 ft wide given in feet but with thousands (1e5 ft long) -> 1,200,000 in: within limit? 1e6 ft is the limit
d=new(2); faces(d.modelspace(),); d.saveas(f"{out}/t17-ft.dxf")
