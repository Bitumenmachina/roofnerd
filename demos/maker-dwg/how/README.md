# How the files of `demos/maker-dwg/` were made

Every file is made up: a box 24 in by 18 in by 34.5 in (610 x 457 x 876 mm;
2 x 1.5 x 2.875 ft), drawn the several ways a DWG can hold a thing. None is a
maker's file. They were made on 2026-12-11 for the trial of call 320
(`research/trial-dwg-1211.md`), in scratch, by two tools run beside the
program:

1. `gen.py`, `gen2.py`, `gen3.py`, `gen4.py`, `gen5.py` and `gen6.py` (here) write each body as a DXF file with ezdxf
   1.3.4 (MIT).
2. `dxf2dwg -y --as <year> -o <name>.dwg <name>.dxf`, of LibreDWG 0.15, writes
   the DWG. LibreDWG is GPL: it was built and run in scratch as a program of
   its own, is not in this repository, is not linked, and is not needed to
   run the demonstration. The files it wrote are made-up boxes.

| file here | made from | `--as` |
|---|---|---|
| `box-faces-in.dwg` | `g1-3dface-in.dxf` (gen.py) | r2000 |
| `box-faces-mm.dwg` | `g2-3dface-mm.dxf` (gen.py) | r2018 |
| `box-faces-ft.dwg` | `box-faces-ft.dxf` (gen2.py) | r2007 |
| `box-mesh-nounit.dwg` | `c1-pface-nounit.dxf` (gen.py) | r2010 |
| `box-in-block-x2.dwg` | `e-block-x2-in.dxf` (gen.py) | r2013 |
| `two-boxes.dwg` | `f1-two-pface-in.dxf` (gen.py) | r2004 |
| `box-and-sheet.dwg` | `box-and-sheet.dxf` (gen2.py) | r2010 |
| `box-with-notes.dwg` | `box-with-notes.dxf` (gen3.py) | r2018 |
| `box-in-block-turned.dwg` | `box-in-block-turned.dxf` (gen3.py) | r2010 |
| `block-in-block.dwg` | `block-in-block.dxf` (gen3.py) | r2013 |
| `box-in-block-tilted.dwg` | `box-in-block-tilted.dxf` (gen3.py) | r2004 |
| `block-tilted-away.dwg` | `block-tilted-away.dxf` (gen4.py; it prints the tilted block's corners as ezdxf lays it) | r2010 |
| `box-and-hidden.dwg` | `box-and-hidden.dxf` (gen4.py) | r2013 |
| `block-on-off-layer.dwg` | `block-on-off-layer.dxf` (gen5.py) | r2010 |
| `block-on-frozen-layer.dwg` | `block-on-frozen-layer.dxf` (gen5.py) | r2018 |
| `all-hidden.dwg` | `all-hidden.dxf` (gen5.py) | r2013 |
| `solid-body.dwg` | `d-3dsolid-in.dxf` (gen.py) | r2018 |
| `mesh-ac1015.dwg` | `a1-pface-in.dxf` (gen.py) | r2000 |
| `drawing-only.dwg` | `drawing-only.dxf` (gen2.py) | r2013 |
| `nothing-read.dwg` | `a2-mesh-in.dxf` (gen.py): a kind of mesh the writer could not write, so the file holds nothing | r2010 |
| `cut-short.dwg` | `head -c 2000 box-faces-mm.dwg` | |
| `row.dwg` | `row150.dxf` (judge-g3.py) | r2004 |
| `row-damaged.dwg` | `row.dwg` with one bit turned by judge-flip.py (seed 63): byte 14,715, 0x05 to 0x85 | |
| `row-damaged-2000.dwg` | `row150.dxf` written as r2000, one bit turned by judge-flip.py (seed 18): byte 12,008, 0x11 to 0x13 | |
| `box-and-stray-face.dwg` | `t16-stray.dxf` (judge-g1.py) | r2010 |
| `two-face-boxes.dwg` | `t26-two-face-boxes.dxf` (judge-g1.py) | r2010 |
| `box-and-stray-point.dwg` | `t11-unused-point.dxf` (judge-g2.py) | r2010 |
| `box-and-xref.dwg` | `t25-xref.dxf` (judge-g2.py); the other file it names does not exist | r2010 |
| `tiny.dwg` | `t16-tiny.dxf` (judge-g1.py) | r2010 |
| `sheet-only.dwg` | `t10-sheet-only.dxf` (judge-g1.py) | r2010 |
| `hidden-face.dwg` | `t32-invisible-in-block.dxf` (judge-g1.py) | r2010 |
| `box-yd.dwg`, `box-dm.dwg` | `t7-unit-yd.dxf`, `t7-unit-dm.dxf` (judge-g1.py) | r2010 |
| `lines-and-sheet-body.dwg`, `box-and-empty-mesh.dwg`, `box-usft.dwg` | the DXF of the same name (gen6.py, 2026-12-12, for call 327) | r2010 |
| `cut-past-model.dwg` | `head -c 5225 box-faces-in.dwg` | |
| `face-set-at-no-size.dwg` | `p4c` of judge2-g.py, the block's scale (group codes 41, 42, 43) then written as 0 in the DXF by hand: the DXF library does not write a scale of 0 | r2010 |
| `mesh-in-a-row.dwg` | `b5-mesh-array3.dxf` (judge2-g.py) | r2010 |
| `mesh-face-no-point.dwg` | `m1-index-out.dxf` (judge2-g.py) | r2010 |
| `face-flattened-to-a-line.dwg` | `n1-scale-0xx` of judge3-dwg.py, its marker scale then written as 0 by judge3-zero.py: the DXF library does not write a scale of 0 | r2010 |

`judge3-dwg.py` and `judge3-zero.py` are the scripts of the judge of call
335 (`research/judgment-dwg-1212c.md`), kept as it ran them; the first makes
more files than the one kept here.

`judge2-g.py` is the script of the judge of call 331
(`research/judgment-dwg-1212b.md`), kept as it ran it; it makes more files
than the three kept here.

The four `judge-*.py` are the scripts of the judge of call 325
(`research/judgment-dwg-1212.md`), kept as it ran them, on 2026-12-12; they
make more files than the seven kept here.

In `gen.py`, each point of a mesh is given its mesh as its owner: without
that the writer writes the points as another kind and a reader finds an
empty mesh.
