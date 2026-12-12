import sys, ezdxf, math
out = sys.argv[1]
def box(w,d,h,o=(0,0,0)):
    ox,oy,oz=o
    v=[(ox,oy,oz),(ox+w,oy,oz),(ox+w,oy+d,oz),(ox,oy+d,oz),(ox,oy,oz+h),(ox+w,oy,oz+h),(ox+w,oy+d,oz+h),(ox,oy+d,oz+h)]
    f=[(0,3,2,1),(4,5,6,7),(0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7)]
    return v,f
def faces(sp,w=24,d=18,h=34.5,o=(0,0,0),layer="0"):
    v,f=box(w,d,h,o)
    for fa in f: sp.add_3dface([v[i] for i in fa],dxfattribs={"layer":layer})
def new(u=1):
    d=ezdxf.new("R2000"); d.header["$INSUNITS"]=u; return d
def save(d,n): d.saveas(f"{out}/{n}.dxf")
# T1
d=new(); b=d.blocks.new("B"); faces(b)
d.modelspace().add_blockref("B",(0,0,0),dxfattribs={"column_count":3,"row_count":2,"column_spacing":30,"row_spacing":25}); save(d,"t1-minsert")
# T2
d=new(); b=d.blocks.new("B"); faces(b)
d.modelspace().add_blockref("B",(0,0,0),dxfattribs={"xscale":2,"rotation":90,"column_count":3,"row_count":2,"column_spacing":60,"row_spacing":25}); save(d,"t2-minsert-turned")
# T3
d=new(); b=d.blocks.new("B"); faces(b)
d.modelspace().add_blockref("B",(5,5,0),dxfattribs={"xscale":-1,"rotation":30}); save(d,"t3-mirror")
# T4
d=new(); b=d.blocks.new("B"); faces(b); o=d.blocks.new("O")
o.add_blockref("B",(0,0,0),dxfattribs={"xscale":2,"rotation":90})
d.modelspace().add_blockref("O",(0,0,0),dxfattribs={"yscale":3}); save(d,"t4-nested")
# T5, T6
for n,ext in (("t5-tilt-y",(0,1,0)),("t6-tilt-down",(0,0,-1))):
    d=new(); b=d.blocks.new("B"); faces(b)
    d.modelspace().add_blockref("B",(0,0,0),dxfattribs={"extrusion":ext}); save(d,n)
# T7 units
for u,s,n in ((5,2.54,"cm"),(6,0.0254,"m"),(10,1/36,"yd"),(8,1e6,"uin"),(14,0.254,"dm"),(21,1/12,"usft"),(3,1/63360,"mile"),(2,1/12,"ft")):
    d=new(u); faces(d.modelspace(),24*s,18*s,34.5*s); save(d,f"t7-unit-{n}")
# T9
d=new(); d.layers.add("OFF").off(); d.layers.add("BODY")
c=d.blocks.new("C"); faces(c,layer="BODY"); faces(c,60,60,60,layer="0")
a=d.blocks.new("A"); a.add_blockref("C",(0,0,0),dxfattribs={"layer":"OFF"})
d.modelspace().add_blockref("A",(0,0,0)); save(d,"t9-nested-off")
# T9b: block on layer 0 inside a block set on an off layer
d=new(); d.layers.add("OFF").off(); d.layers.add("BODY")
c=d.blocks.new("C"); faces(c,layer="BODY"); faces(c,60,60,60,layer="0")
a=d.blocks.new("A"); a.add_blockref("C",(0,0,0),dxfattribs={"layer":"0"})
d.modelspace().add_blockref("A",(0,0,0),dxfattribs={"layer":"OFF"}); save(d,"t9b-l0-in-off")
# T16 tiny / large / far
d=new(); faces(d.modelspace(),0.00004,0.00004,0.00004); save(d,"t16-tiny")
d=new(); faces(d.modelspace(),0.0004,0.0003,0.0002); save(d,"t16-small")
d=new(4); faces(d.modelspace(),610,457,876,o=(5e8,5e8,1e6)); save(d,"t16-far-mm")
d=new(); faces(d.modelspace(),24,18,34.5); d.modelspace().add_3dface([(5000,0,0)]*4); save(d,"t16-stray")
# T24
d=new(); faces(d.modelspace()); b=d.blocks.new("BB",base_point=(100,0,0)); faces(b,o=(100,0,0))
d.modelspace().add_blockref("BB",(0,0,0)); save(d,"t24-base")
# T26
d=new(); faces(d.modelspace()); faces(d.modelspace(),o=(100,0,0)); save(d,"t26-two-face-boxes")
# flat
d=new(); d.modelspace().add_3dface([(0,0,0),(24,0,0),(24,18,0),(0,18,0)]); save(d,"t15-flat")
# layer 0 off in model
d=new(); d.layers.get("0").off(); faces(d.modelspace()); save(d,"t8-layer0-off")
# body only on a sheet
d=new(); faces(d.layout("Layout1")); save(d,"t10-sheet-only")
# entity invisible flag in block
d=new(); b=d.blocks.new("B"); faces(b); b.add_3dface([(0,0,0),(200,0,0),(200,0,90),(0,0,90)],dxfattribs={"invisible":1})
d.modelspace().add_blockref("B",(0,0,0)); save(d,"t32-invisible-in-block")
