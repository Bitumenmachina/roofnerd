# maker-dwg: a maker's DWG model imported as an item (`demos/maker-dwg.sh`)

Call 320 (lane F, piece F1c). Written before the program reads a DWG. It
follows `demos/maker-shape.md` (an OBJ or a STEP model as an item, calls 307
to 317): the same verb, the same reply, the same rules of what is Assumed and
what is Unknown. Only what a DWG does differently is new here.

Every file is made up and kept in `demos/maker-dwg/`; `demos/maker-dwg/how/`
says how each was made (a drawing program's file format, written by tools run
beside this one in scratch; none of those tools is in the repository or is
needed to run this). The trial the piece rests on is
`research/trial-dwg-1211.md`.

An item's size is shown as the program shows one today: decimals of an inch
to four places with the noughts cut. By hand:

| file | saved as | what is in it | in inches | shown |
|---|---|---|---|---|
| `box-faces-in.dwg` | AutoCAD 2000, inches stated | a box of six 3D faces, 24 x 18 x 34.5 | no conversion | width 24 in, depth 18 in, height 34.5 in |
| `box-faces-mm.dwg` | AutoCAD 2018, millimetres stated | a box of six 3D faces, 610 x 457 x 876 | 610 / 25.4 = 24.0157; 457 / 25.4 = 17.9921; 876 / 25.4 = 34.4882 | width 24.0157 in, depth 17.9921 in, height 34.4882 in |
| `box-faces-ft.dwg` | AutoCAD 2007, feet stated | a box of six 3D faces, 2 x 1.5 x 2.875 | 2 x 12 = 24; 1.5 x 12 = 18; 2.875 x 12 = 34.5 | width 24 in, depth 18 in, height 34.5 in |
| `box-mesh-nounit.dwg` | AutoCAD 2010, no unit stated | one mesh of six faces, 24 x 18 x 34.5 | said to be inches: no conversion; said to be mm: 24 / 25.4 = 0.9449; 18 / 25.4 = 0.7087; 34.5 / 25.4 = 1.3583 | as said |
| `box-in-block-x2.dwg` | AutoCAD 2013, inches stated | a block holding the box, set in the model once, stretched to twice its width | 24 x 2 = 48; 18; 34.5 | width 48 in, depth 18 in, height 34.5 in |
| `two-boxes.dwg` | AutoCAD 2004, inches stated | two meshes, the box from x 0 to 24 and again from x 100 to 124 | the box round both: 124; 18; 34.5 | width 124 in, depth 18 in, height 34.5 in |
| `box-and-sheet.dwg` | AutoCAD 2010, inches stated | the box in the model; on a sheet for printing, a face 1,000 x 700 | the model only: 24; 18; 34.5 | width 24 in, depth 18 in, height 34.5 in |
| `solid-body.dwg` | AutoCAD 2018, inches stated | one solid (the kind a modelling program makes; its points are not written in the open) | not read | width, depth, height Unknown |
| `mesh-ac1015.dwg` | AutoCAD 2000, inches stated | one mesh of six faces, 24 x 18 x 34.5 | not vouched for | width, depth, height Unknown |
| `drawing-only.dwg` | AutoCAD 2013, inches stated | a plan and a front view side by side: 8 lines and 1 circle, no body | none | no item |
| `nothing-read.dwg` | AutoCAD 2010 | nothing a reader finds | none | no item |
| `cut-short.dwg` | the first 2,000 bytes of `box-faces-mm.dwg` | not a whole file | none | no item |

A DWG is drawn with z up: x is the width, y the depth, z the height, as a
STEP file is taken.

## What a person does, and what he must be told

1. `plumbline kind demos/maker-dwg/box-faces-in.dwg`: "a maker's model". A
   text file named `plan.dwg` (the script makes it): "the file is not what
   its ending says".
2. A new job. `import maker-model <job> box-faces-in.dwg --as fixture`: one
   item "box-faces-in", a fixture; width 24 in, depth 18 in, height 34.5 in,
   each Assumed, each naming the file and saying it is the extent of its
   body and that the file states inches. The reply says it is a DWG saved as
   AutoCAD 2000 and counts what was read (6 faces); maker and model Unknown,
   "not said in the model"; no connection is read from this kind of file; it
   is drawn as a box and the body's own shape was not kept. Nothing is
   placed.
3. `box-faces-mm.dwg --as fixture --name "Box, metric"`: width 24.0157 in,
   depth 17.9921 in, height 34.4882 in, Assumed; the reply says the file
   states millimetres and that it was saved as AutoCAD 2018.
4. `box-faces-ft.dwg --as fixture --name "Box, feet"`: width 24 in, depth
   18 in, height 34.5 in; the reply says the file states feet.
5. `box-mesh-nounit.dwg --as fixture --name "No unit"`: the item comes in
   with its three sizes Unknown; the reply says the file states no unit,
   gives the body as it lies in the file (24 x 18 x 34.5) and says how to say
   the unit. Nothing is guessed.
6. The same file, `--unit in --name "Said inches"`: 24 in, 18 in, 34.5 in,
   Assumed, each source saying the unit was said by the person, not by the
   file. The same, `--unit mm --name "Said mm"`: width 0.9449 in, depth
   0.7087 in, height 1.3583 in.
7. `box-faces-in.dwg --unit mm`: refused in the words a STEP file that
   states its unit is refused in today ("--unit is for a file that states no
   unit, and this one states inches"); the job is byte for byte what it was.
8. `box-in-block-x2.dwg --as furnishing`: width 48 in, depth 18 in, height
   34.5 in: a block set in the model is read where it is set and at the size
   it is set.
9. `two-boxes.dwg --as fixture`: width 124 in, depth 18 in, height 34.5 in;
   the reply says the file holds 2 bodies and the sizes are of the box round
   both.
10. `box-and-sheet.dwg --as fixture`: width 24 in, depth 18 in, height
    34.5 in. What is on a sheet for printing is not the thing and is not in
    its sizes; the reply says 1 sheet was left out.
11. `solid-body.dwg --as fixture`: the item comes in with its three sizes
    Unknown; the reply says 1 solid is in the file and a solid in a DWG is
    not read, and to export the model as a mesh or as STEP. No size is given
    from part of a thing.
12. `mesh-ac1015.dwg --as fixture`: the item comes in with its three sizes
    Unknown; the reply says a mesh in a DWG saved as AutoCAD 2000 is not
    vouched for, and to save it as AutoCAD 2004 or later. (In the trial this
    file read as 24 x 18 x 0 with no warning: four of its eight points. Which
    of the writer and the reader is short is not known. The box of 3D faces
    in a file of the same year, step 2, is read whole.)
13. `drawing-only.dwg --as fixture`: refused. The file is a drawing, not a
    model: 8 lines and 1 circle, and no body. No item is made, and the job
    is byte for byte what it was. (Two views side by side are 64 wide; the
    thing is 24.)
14. `nothing-read.dwg --as fixture`: refused: nothing in the file was read.
    The job is byte for byte what it was.
15. `cut-short.dwg --as fixture`: refused in one plain line that says the
    file is not a whole DWG file or is damaged and to save it again, with
    the reader's own words after it in brackets (no name of a library,
    nothing of the program's insides); the job is byte for byte what it was.
16. Any of the files with no `--as`: refused as an OBJ or a STEP file is.
    `box-faces-in.dwg` a second time under the same name: refused by name.
17. A level made and "box-faces-in" placed: `takeoff` counts 1 fixture
    placed on the level; `estimate` and `check` run as before.
18. The saved job is read back and written again byte for byte; nothing in
    its format is new.
19. The sample whole house is what it was (880d9fd3c364b5f7), and every
    step of `demos/maker-shape.sh` passes as it did.

Red before the piece: 1 (the program says a DWG is not a kind it reads), and
so every step after it. Green after.

## Not in this piece

A DXF file. A DWG written out. A DWG of plans brought in as a plan to trace
over (it is a drawing; this piece reads a model). The window's entry under
Bring in, which waits with the OBJ and STEP entry for the words' lane to
leave those files. A solid in a DWG (step 11 says so to the person).
