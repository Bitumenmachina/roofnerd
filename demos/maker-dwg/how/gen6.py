"""The files of call 327's steps (made up): gen6.py OUT writes two DXF files into OUT.

lines-and-sheet-body: one line in the model, and the box 24 x 18 x 34.5 as six 3D faces on a layout sheet.
box-and-empty-mesh: the box as six 3D faces in the model, and a mesh of 3 by 3 points beside it
(dxf2dwg of LibreDWG 0.15 writes that mesh with no points: a mesh of no size).
box-usft: the box as six 3D faces, the file stating US survey feet (a US survey foot is 12.000024 in).
"""
import sys
import ezdxf

out = sys.argv[1]


def faces(space, w=24, d=18, h=34.5):
    v = [(0, 0, 0), (w, 0, 0), (w, d, 0), (0, d, 0), (0, 0, h), (w, 0, h), (w, d, h), (0, d, h)]
    for f in [(0, 3, 2, 1), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]:
        space.add_3dface([v[i] for i in f])


def new(unit=1):
    doc = ezdxf.new("R2000")
    doc.header["$INSUNITS"] = unit
    return doc


doc = new()
doc.modelspace().add_line((0, 0, 0), (40, 0, 0))
faces(doc.layout("Layout1"))
doc.saveas(f"{out}/lines-and-sheet-body.dxf")

doc = new()
faces(doc.modelspace())
mesh = doc.modelspace().add_polymesh((3, 3))
for m in range(3):
    for n in range(3):
        mesh.set_mesh_vertex((m, n), (200 + m * 10, n * 10, 0))
doc.saveas(f"{out}/box-and-empty-mesh.dxf")

doc = new(21)
foot = 12.000024
faces(doc.modelspace(), 24 / foot, 18 / foot, 34.5 / foot)
doc.saveas(f"{out}/box-usft.dxf")
