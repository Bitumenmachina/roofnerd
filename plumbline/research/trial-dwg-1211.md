# F1c trial notes
Fri Dec 11 23:27:30 UTC 2026

## Hand figures (written before any file)
Box in inches: x 0..24, y 0..18, z 0..34.5 -> extent lo (0,0,0) hi (24,18,34.5), size 24 x 18 x 34.5.
Box in mm: 610 x 457 x 876 (24in=609.6, 18in=457.2, 34.5in=876.3): lo (0,0,0) hi (610,457,876).
Block inserted scaled 2 in x: x 0..48, y 0..18, z 0..34.5.
Two boxes: second moved +100 in x: x 100..124. Extent lo (0,0,0) hi (124,18,34.5).
Files: a1 pface in, a2 MESH in, b1/b2 mm, c1/c2 unitless, d 3DSOLID, e block, f two boxes.

## Build (LibreDWG 0.15, in F/inst; nothing outside F)
configure `--prefix=F/inst --disable-bindings --disable-python --disable-docs --disable-shared`: 15 s. `make -j4` + `make install`: 176 s. No warnings counted, nothing worked round, no sudo.
Tools installed: dxf2dwg, dwgwrite, dwg2dxf, dwgread, dwgadd and others. `dxf2dwg --as` takes r9..r2018 (default r2018); it wrote every version asked: r2000 (AC1015), r2004 (AC1018), r2007 (AC1021), r2010 (AC1024), r2013 (AC1027), r2018 (AC1032). All exit 0, no ERROR lines when writing.
ezdxf 1.3.4: venv with --system-site-packages (pyparsing, numpy, fonttools, typing_extensions were already installed), `pip install --no-index --no-deps` the wheel. cadkit trial built `--release --offline` through tools/quiet.sh, 2m47s, all crates were in the local registry.

## What had to be worked round
1. ezdxf writes a POLYLINE's VERTEX records with owner (330) = the model space, not the polyline. LibreDWG's dxf2dwg then turns the corner points into VERTEX_MESH (type 0x0C) instead of VERTEX_PFACE (0x0D), and cadkit-dwg takes points only from 0x0D, so a polyface read as a mesh with 0 vertices and no extent. Fix in gen.py: set each vertex's and the SEQEND's owner to the polyline's handle. Then dxf2dwg logs "change type to VERTEX_PFACE" and cadkit reads the points.
2. MESH entity (a1/a2 style "a2-mesh", b2, c2, e2, f2, h-*): LibreDWG's dxf2dwg writes a file its own reader rejects ("Invalid object type 664, only 15 classes"; the entity is lost on read-back by dwg2dxf too). Tried the DXF as R2000, R2007 and R2018 and DWG versions r2000..r2018: same in all. cadkit-dwg says "object 2F ... unexpected end of data / entity not in the object map" and shows 0 entities. So MESH cannot be written here by this route. Not a cadkit fault.
3. 3DSOLID: dxf2dwg writes an entity (a made-up header-only SAT text, no real ACIS body; ezdxf has no modeller and a real box in ACIS is not written here). LibreDWG reads it back as 1 3DSOLID. cadkit-dwg: "1 3DSOLID entities mapped to Unknown", no points, no extent. So (d) was not written with real solid content; a real one cannot be made here, and cadkit would not size it anyway.
4. R2000 (AC1015) polyface: LibreDWG's own back-conversion fails to be read by ezdxf (list index out of range) and cadkit-dwg reads only the first 4 vertices and 1 face (extent 24 x 18 x 0, or 48 x 18 x 0 in a block, 124 x 18 x 0 for two), with NO warning. So for r2000 the polyface is wrong, silently. r2004 and later polyface are right. (3DFACE is right in every version including r2000.)

## Results (cadkit-dwg 0.5.8, trial program t-dwg; every file read with no error; "ok" = extent equals the hand figure)
Hand figures: in: lo (0,0,0) hi (24,18,34.5); mm: hi (610,457,876); block x2: hi (48,18,34.5); two boxes: hi (124,18,34.5).
Reader's units: INSUNITS 1 -> "0.0254 m per unit (Inch)"; 4 -> "0.001 m per unit (Millimeter)"; 0 -> "unit not stated". All three right in every version.

Polyface (a1,b1,c1,e,f1), version r2004, r2007, r2010, r2013, r2018: kind "mesh" (8 vertices, 12 triangles per box), extent ok, no warnings, units right. In a block: INSERT in the model, the block holds the mesh, and doc.bbox applies the x2 scale: 48 x 18 x 34.5 ok. Two boxes: hi (124,18,34.5) ok.
Polyface in r2000: extent WRONG (z 0) as in 4 above.
3DFACE box (g1..g5), every version r2000..r2018: kind "face" x6 (12 triangles), extent ok for inches, mm (610 x 457 x 876), no unit, two boxes (124,18,34.5), block x2 (48,18,34.5). No warnings.
MESH (a2,b2,c2,e2,f2,h): 0 entities, warning object_error (file written badly by LibreDWG).
3DSOLID (d): "unknown:dwg.3DSOLID", no extent, warning dwg.unsupported_entity.

The reader gives points (so an extent) for: LINE, 3DFACE (face), POLYLINE_PFACE with VERTEX_PFACE (mesh), INSERT (through its block); it gives none for 3DSOLID, and a MESH entity was not testable (the file could not be written; the earlier AC1027 trial said MESH is mapped to Unknown). Note the polyface mapper keeps only type-0x0D vertices, so a polyface whose vertices were written as VERTEX_MESH gives an empty mesh and no extent, without a warning (this was the first, wrong file).
(LINE and other kinds were not written in this trial; the list for them is from the earlier trial and the source: `mapping/entity.rs`.)

## Outside check (LibreDWG dwg2dxf, then ezdxf reading its output)
r2004/r2007/r2010/r2013/r2018 polyface: POLYLINE with the right vertices, extent equals hand figure. 3DFACE all versions equal hand figure; block insert x2 -> 48. MESH lost (2 errors). 3DSOLID kept as an entity, no body. r2000 polyface: ezdxf cannot read LibreDWG's back DXF ("list index out of range"): the r2000 polyface file is itself damaged.

## Cut short
First 2,000 bytes of an r2018 file: `inspect error / read error: invalid data at offset 7072: page map: data ends early (needed 20 more bytes)`, 0.002 s, no document. r2004 same (offset 6176). First 2,000 of r2000: header read (version, inch) then `read error: invalid data at offset 0: no object map section`, 0.003 s. 1000 bytes, 10 bytes, 90% of a file, empty file: all an error in 0.002 to 0.003 s, none panics, none a half-document.

## Table (the files are in F/made/dwg/<version>/, DXF bodies in F/made/*.dxf; the same result in every version unless said)
| file | DWG version | read | unit said | extent read lo..hi | by hand | warnings |
| a1-pface-in | r2004..r2018 | yes | inch | 0,0,0 .. 24,18,34.5 | same | none |
| a1-pface-in | r2000 | yes | inch | 0,0,0 .. 24,18,0 WRONG | 24,18,34.5 | none (silent) |
| a2-mesh-in | all | no entities | inch | none | 24,18,34.5 | object_error |
| b1-pface-mm | r2004..r2018 | yes | millimetre | .. 610,457,876 | same | none |
| b1-pface-mm | r2000 | yes | millimetre | .. 610,457,0 WRONG | | none |
| b2-mesh-mm | all | no entities | millimetre | none | | object_error |
| c1-pface-nounit | r2004..r2018 | yes | not stated | .. 24,18,34.5 | same | none |
| c1-pface-nounit | r2000 | yes | not stated | .. 24,18,0 WRONG | | none |
| c2-mesh-nounit | all | no entities | not stated | none | | object_error |
| d-3dsolid-in | all | yes | inch | none (Unknown) | | unsupported_entity |
| e-block-x2-in | r2004..r2018 | yes | inch | .. 48,18,34.5 | same | none |
| e-block-x2-in | r2000 | yes | inch | .. 48,18,0 WRONG | | none |
| e2-block-mesh-x2-in | all | insert only | inch | none | | object_error |
| f1-two-pface-in | r2004..r2018 | yes | inch | .. 124,18,34.5 | same | none |
| f1-two-pface-in | r2000 | yes | inch | .. 124,18,0 WRONG | | none |
| f2-two-mesh-in | all | no entities | inch | none | | 2 x object_error |
| g1-3dface-in | all incl r2000 | yes | inch | .. 24,18,34.5 | same | none |
| g2-3dface-mm | all | yes | millimetre | .. 610,457,876 | same | none |
| g3-3dface-nounit | all | yes | not stated | .. 24,18,34.5 | same | none |
| g4-two-3dface-in | all | yes | inch | .. 124,18,34.5 | same | none |
| g5-block-3dface-x2-in | all | yes | inch | .. 48,18,34.5 | same | none |
| h-mesh-r2007/r2018-in | all | no entities | inch | none | | object_error |
Full per-file reader output: F/made/read-all.txt. Commands: F/made/how.sh and gen.py.

## Answers
1. Yes. A made-up DWG that cadkit-dwg reads with the right extent and the right unit is written by: gen.py (ezdxf 1.3.4, R2000 DXF, vertex owner set to the polyline) then `dxf2dwg -y --as r2004 -o X.dwg X.dxf` (any of r2004, r2007, r2010, r2013, r2018 do) for a polyface box; or the box as six 3DFACE with `dxf2dwg --as` any version including r2000 (the safest: right in every version). Not r2000 for a polyface, not a MESH entity, not a 3DSOLID with a body.
2. Sizes: 3DFACE (face), polyface mesh (r2004 and later, vertices must be written as VERTEX_PFACE), and INSERT of a block holding them (with the insert's scale applied). Not: 3DSOLID (Unknown, warning), MESH entity (none could be written; earlier trial: Unknown).
3. A file cut short is refused with a plain error naming the offset ("page map: data ends early" / "no object map section"), in 2 to 3 ms, no document and no panic.

## Read after the trial, by the lead (2026-12-12): a drawing program's own 2000 files

Three sample files that come with LibreDWG 0.15's source (`test/test-data/2000/`:
`entities-3d.dwg`, `Cone.dwg`, `TS1.dwg`), each saved by a drawing program in the
2000 format (AC1015), read in scratch with the trial's reader and, as an outside
check, turned to DXF by LibreDWG's `dwg2dxf`. None is in the repository.

| file | what the reader gave |
|---|---|
| `entities-3d.dwg` | inches stated; the model: 3 faces, 2 blocks set (each at half size, turned 30 degrees), and an arc, a circle, a dimension, a line, a point, a polyline, a text, with an ATTDEF and a SHAPE named and not read (one warning, of the SHAPE); the reader's own box 8.1273 x 9.1273 x 5 takes all of it in |
| `Cone.dwg` | one 3DSOLID, named, not read, warned of; no box |
| `TS1.dwg` | 33 things in the model: 2 faces, 1 mesh, 1 block set, lines, dimensions, a hatch, and a 3DSOLID, a REGION, an ACAD_TABLE, an MLINE, an OLE2FRAME and a RAY named and not read (six warnings). The mesh is one of rows and columns, 3 by 4: 12 points by the outside check and 12 by the reader |

What follows from them (call 320, as amended):

- A real file carries its body among lines and notes, so the reader's own box is
  not the thing's size. A made-up check: the box 24 x 18 x 34.5 with two lines, a
  circle, a text, a label and a construction line round it reads 60 x 60 x 50 by
  the reader's own box.
- A kind named and not read is often a note (ATTDEF, SHAPE, ACAD_TABLE, MLINE,
  OLE2FRAME, RAY). If each cost the file its sizes, these files would have none.
- A mesh of rows and columns in a real 2000 file is read whole. The made-up mesh
  that read short in a 2000 file (four points of eight, one face of six, no
  warning, and nothing in what was read to show it short) is the other kind, a
  mesh of faces; no real 2000 file with one was at hand.
- Blocks made up and read: turned 90 degrees (18 x 24 x 34.5), a block in a block
  at twice its width and turned (18 x 48 x 34.5), and tilted with its up along x
  (34.5 x 24 x 18, as the arbitrary axis algorithm of the DXF reference gives by
  hand). The reader's own box had each right.

## A block on a layer that is off, and on one that is frozen (2026-12-12)

Looked up for call 323, from Autodesk's own pages as a web search returned
their words (the pages were not opened whole):

- Autodesk's help, "To Define the Properties of a Layer" (AutoCAD
  Architecture; help.autodesk.com/cloudhelp/2018/CHT/AutoCAD-Architecture/files/GUID-40795C0B-53A1-4696-88E0-5D3A078D6280.htm):
  a layer is turned off, not frozen, where the subcomponents are to be
  visible without the main component; a frozen layer is not displayed,
  plotted or regenerated.
- Autodesk's forum, "Turning Off Layer Doesn't Hide Objects"
  (forums.autodesk.com/t5/autocad-forum/turning-off-layer-doesn-t-hide-objects/m-p/5936668):
  a block's parts drawn on a layer other than the block's and other than
  layer 0 show though the block's layer is turned off; only what is on
  layer 0 inside the block goes with it; freezing the block's layer hides
  the whole.
- Autodesk's forum, "Issues with freezing layers within blocks"
  (forums.autodesk.com/t5/autocad-forum/issues-with-freezing-layers-within-blocks/m-p/11546629):
  the same.

Made up and read with the program of the first round (it has no rule for
what is not shown): `block-on-off-layer.dwg` 60 in each way,
`block-on-frozen-layer.dwg` 60 in each way, `all-hidden.dwg` taken as 24 x
18 x 34 1/2. By AutoCAD's rule they are 24 x 18 x 34 1/2, 24 x 18 x 34 1/2,
and nothing shown.
