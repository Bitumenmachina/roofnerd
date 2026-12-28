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

An item's size is shown as the program shows one today: a size that is a
whole sixteenth of an inch as the trade writes it (34 1/2 in), any other in
decimals of an inch to four places with the noughts cut (call 322: this page
first wrote 34.5 in). By hand:

| file | saved as | what is in it | in inches | shown |
|---|---|---|---|---|
| `box-faces-in.dwg` | AutoCAD 2000, inches stated | a box of six 3D faces, 24 x 18 x 34.5 | no conversion | width 24 in, depth 18 in, height 34 1/2 in |
| `box-faces-mm.dwg` | AutoCAD 2018, millimetres stated | a box of six 3D faces, 610 x 457 x 876 | 610 / 25.4 = 24.0157; 457 / 25.4 = 17.9921; 876 / 25.4 = 34.4882 | width 24.0157 in, depth 17.9921 in, height 34.4882 in |
| `box-faces-ft.dwg` | AutoCAD 2007, feet stated | a box of six 3D faces, 2 x 1.5 x 2.875 | 2 x 12 = 24; 1.5 x 12 = 18; 2.875 x 12 = 34.5 | width 24 in, depth 18 in, height 34 1/2 in |
| `box-mesh-nounit.dwg` | AutoCAD 2010, no unit stated | one mesh of six faces, 24 x 18 x 34.5 | said to be inches: no conversion; said to be mm: 24 / 25.4 = 0.9449; 18 / 25.4 = 0.7087; 34.5 / 25.4 = 1.3583 | as said |
| `box-in-block-x2.dwg` | AutoCAD 2013, inches stated | a block holding the box, set in the model once, stretched to twice its width | 24 x 2 = 48; 18; 34.5 | width 48 in, depth 18 in, height 34 1/2 in |
| `two-boxes.dwg` | AutoCAD 2004, inches stated | two meshes, the box from x 0 to 24 and again from x 100 to 124 | the box round both: 124; 18; 34.5 | width 124 in, depth 18 in, height 34 1/2 in |
| `box-and-sheet.dwg` | AutoCAD 2010, inches stated | the box in the model; on a sheet for printing, a face 1,000 x 700 | the model only: 24; 18; 34.5 | width 24 in, depth 18 in, height 34 1/2 in |
| `box-with-notes.dwg` | AutoCAD 2018, inches stated | the box of six 3D faces, and round it 2 lines (one 60 long, one 50 up), a circle 60 across, a text, a label to fill in and a construction line | the faces only: 24; 18; 34.5 (the box round everything is 60 x 60 x 50) | width 24 in, depth 18 in, height 34 1/2 in |
| `box-in-block-turned.dwg` | AutoCAD 2010, inches stated | a block holding the box, set at (10, 5, 0) and turned 90 degrees | turned a quarter: 18; 24; 34.5 | width 18 in, depth 24 in, height 34 1/2 in |
| `block-in-block.dwg` | AutoCAD 2013, inches stated | the box in a block, that block in a second at twice its width, the second set in the model turned 90 degrees | 24 x 2 = 48, then turned a quarter: 18; 48; 34.5 | width 18 in, depth 48 in, height 34 1/2 in |
| `box-in-block-tilted.dwg` | AutoCAD 2004, inches stated | a block holding the box, set on its side: its up along the model's x | as AutoCAD lays such a block (below): 34.5; 24; 18 | width 34 1/2 in, depth 24 in, height 18 in |
| `block-tilted-away.dwg` | AutoCAD 2010, inches stated | the box of six 3D faces at the origin, and a block holding the same box set on its side (its up along the model's x) at (10, 5, 40) along its own three directions | the tilted box lies from (40, 10, 5) to (74.5, 34, 23) (below); the box round both: 74.5; 34; 34.5 | width 74 1/2 in, depth 34 in, height 34 1/2 in |
| `box-and-hidden.dwg` | AutoCAD 2013, inches stated | the box of six 3D faces; a box 60 x 60 x 60 on a frozen layer; a face out to x 100 on a layer switched off | what is shown only: 24; 18; 34.5 | width 24 in, depth 18 in, height 34 1/2 in |
| `block-on-off-layer.dwg` | AutoCAD 2010, inches stated | one block set on a layer switched off; in the block, the box of six 3D faces on a layer of its own that is on, and a box 60 x 60 x 60 on layer 0 | the box on its own layer shows; what is on layer 0 takes the block's layer and does not: 24; 18; 34.5 | width 24 in, depth 18 in, height 34 1/2 in |
| `block-on-frozen-layer.dwg` | AutoCAD 2018, inches stated | the box of six 3D faces; a block set on a frozen layer, holding a box 60 x 60 x 60 on a layer of its own that is on | a block on a frozen layer does not show, whatever its parts are on: 24; 18; 34.5 | width 24 in, depth 18 in, height 34 1/2 in |
| `all-hidden.dwg` | AutoCAD 2013, inches stated | the box of six 3D faces alone, on a frozen layer | nothing shown | no item |
| `solid-body.dwg` | AutoCAD 2018, inches stated | one solid (the kind a modelling program makes; its points are not written in the open) | not read | width, depth, height Unknown |
| `mesh-ac1015.dwg` | AutoCAD 2000, inches stated | one mesh of six faces, 24 x 18 x 34.5 | not vouched for | width, depth, height Unknown |
| `drawing-only.dwg` | AutoCAD 2013, inches stated | a plan and a front view side by side: 8 lines and 1 circle, no body | none | no item |
| `nothing-read.dwg` | AutoCAD 2010 | nothing a reader finds | none | no item |
| `cut-short.dwg` | the first 2,000 bytes of `box-faces-mm.dwg` | not a whole file | none | no item |

A DWG is drawn with z up: x is the width, y the depth, z the height, as a
STEP file is taken.

**The sizes are of the bodies alone**: the points of the 3D faces and the
meshes in the model, and of those inside a block set in the model (and a
block inside that one), each moved as the drawing program moves it: the
block's place, its scale, its turn, and its tilt. Lines, arcs, circles,
texts, dimensions and the like are not the thing: they are counted, left
out of the sizes, and said. (Sample files a drawing program itself saved in
the 2000 format, read after the trial, carry a body among a dozen such
things; the box round everything in `box-with-notes.dwg` is 60 x 60 x 50.)

**A tilted block** is laid as AutoCAD's own rule lays it (the "arbitrary
axis algorithm" of the DXF reference: the block's up is the direction
given; if that direction is within 1/64 of straight up or down, the block's
x is the model's y crossed with it, otherwise the model's z crossed with
it; the block's y is its up crossed with its x). For an up of (1, 0, 0):
the block's x lies along the model's y, its y along the model's z, its z
along the model's x; the box 24 x 18 x 34.5 is then 34.5 across x, 24
across y, 18 up.

**A tilted block's place is given along its own directions**, as the DXF
reference has it. For an up of (1, 0, 0) those are the model's y, z and x,
so a place of (10, 5, 40) is the model's (40, 10, 5): the box 24 x 18 x 34.5
then lies from (40, 10, 5) to (74.5, 34, 23). Read as a place in the model
it would lie from (10, 5, 40) to (44.5, 29, 58), and the box round it and
the box at the origin would be 44.5 x 29 x 58 where it is 74.5 x 34 x 34.5.
(A second reader, ezdxf, gives the same corners. The judge of call 325
found ezdxf lays a block in a block stretched unevenly and turned only
nearly; its own reader of the block's turns and stretches agreed with the
program on sixty random files.)

**What is not shown is not the thing.** A body on a layer that is off or
frozen, or made not to show, is left out of the sizes and counted: a maker
keeps a clearance or a door's swing on a layer of its own. A block is
shown as AutoCAD shows it. Set on a frozen layer, or made not to show, the
block is left out whole and counted as a block. Set on a layer that is
only switched off, its parts on layer 0 take that layer and are left out,
and its parts on layers of their own show or not by their own layers
(Autodesk's help says a layer is switched off, not frozen, where the parts
are to show without the whole; `research/trial-dwg-1211.md` has the pages).
A file with a body and none of it shown is refused, and the refusal says
what was left out.

**What the reader names and does not read** is one of two things. A thing
that could be part of the body (a solid, a region, a surface, the newer
kind of mesh, and any kind not listed here as a note) costs the file its
sizes: they are Unknown and the kind is said. A note (a label to fill in,
a table, a construction line, a multiline, a shape of a lettering font, a
picture, a tolerance, a view on a sheet) is left out with the lines and
counted.

## What a person does, and what he must be told

1. `buildos kind demos/maker-dwg/box-faces-in.dwg`: "a maker's model". A
   text file named `plan.dwg` (the script makes it): "the file is not what
   its ending says".
2. A new job. `import maker-model <job> box-faces-in.dwg --as fixture`: one
   item "box-faces-in", a fixture; width 24 in, depth 18 in, height 34 1/2 in,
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
   18 in, height 34 1/2 in; the reply says the file states feet.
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
9. `two-boxes.dwg --as fixture`: width 124 in, depth 18 in, height 34 1/2 in;
   the reply says the file holds 2 bodies and the sizes are of the box round
   both.
10. `box-and-sheet.dwg --as fixture`: width 24 in, depth 18 in, height
    34.5 in. What is on a sheet for printing is not the thing and is not in
    its sizes; the reply says 1 layout sheet was left out.
11. `solid-body.dwg --as fixture`: the item comes in with its three sizes
    Unknown; the reply says 1 solid is in the file and a solid in a DWG is
    not read, and to export the model as STEP or OBJ. No size is given
    from part of a thing.
12. `mesh-ac1015.dwg --as fixture`: the item comes in with its three sizes
    Unknown; the reply says a mesh in a DWG saved as AutoCAD 2000 is not
    vouched for, and to save it as AutoCAD 2004 or later. (In the trial this
    file read as 24 x 18 x 0 with no warning: four of its eight points. Which
    of the writer and the reader is short is not known. The box of 3D faces
    in a file of the same year, step 2, is read whole. A mesh of rows and
    columns in a 2000 file a drawing program itself saved was read whole,
    12 points of 12; the reader does not say which kind of mesh it has
    read, so neither kind is vouched for in a file of that year.)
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
19. The sample whole house is what it was (ea720735ebadb007 (ebf46c007473a1c9 before contract 488F2, 84659020e179c83e before call 511's first ruling, 4ef18e97639121c1 before call 505, 945f47204b9a39b0 before call 464)), and every
    step of `demos/maker-shape.sh` passes as it did.

20. `box-with-notes.dwg --as fixture`: width 24 in, depth 18 in, height
    34.5 in, Assumed. The reply says what was left out of the sizes, by
    count: 2 lines, 1 circle, 1 text, 1 label, 1 construction line.
21. `box-in-block-turned.dwg --as fixture`: width 18 in, depth 24 in,
    height 34 1/2 in.
22. `block-in-block.dwg --as fixture`: width 18 in, depth 48 in, height
    34.5 in.
23. `box-in-block-tilted.dwg --as fixture`: width 34 1/2 in, depth 24 in,
    height 18 in.

24. `block-tilted-away.dwg --as fixture`: width 74 1/2 in, depth 34 in,
    height 34 1/2 in; the reply says the file holds 2 bodies.
25. `box-and-hidden.dwg --as fixture`: width 24 in, depth 18 in, height
    34 1/2 in. The reply says 7 faces on layers not shown were left out.
26. `block-on-off-layer.dwg --as fixture`: width 24 in, depth 18 in,
    height 34 1/2 in. The reply says "left out, on layers not shown: 6
    faces".
27. `block-on-frozen-layer.dwg --as fixture`: width 24 in, depth 18 in,
    height 34 1/2 in. The reply says "left out, on layers not shown: 1
    block".
28. `all-hidden.dwg`: refused, nothing written: "nothing in the file is
    shown (left out, on layers not shown: 6 faces)".

Red before the piece: 1 (the program says a DWG is not a kind it reads), and
so every step after it. Green after.

### What the judge found (call 325): seven files more, each made up

A cold judge made these (`research/judgment-dwg-1212.md`); how is in
`maker-dwg/how/README.md`. By hand:

| file | what is in it | by hand |
|---|---|---|
| `row.dwg` | 150 cubes of 1 in, as loose 3D faces, one every 2 in along x; states inches | width 149 x 2 + 1 = 299 in, depth 1 in, height 1 in; 150 bodies |
| `row-damaged.dwg` | `row.dwg` with one bit turned | not a whole file: the file's own check fails |
| `row-damaged-2000.dwg` | the same row saved as AutoCAD 2000, one bit turned | the same |
| `box-and-stray-face.dwg` | the box of six faces, and one 3D face whose four corners are all at (5000, 0, 0) | 24 x 18 x 34.5 in: a face of no size is no part of the thing |
| `box-and-stray-point.dwg` | the box as one mesh, and a point of the mesh at (500, 0, 0) that no face uses | 24 x 18 x 34.5 in |
| `two-face-boxes.dwg` | two boxes of loose faces, at x 0 to 24 and x 100 to 124 | width 124 in, depth 18 in, height 34.5 in; 2 bodies |
| `box-and-xref.dwg` | the box, and an xref (a block whose body is in another file) set beside it | the sizes are not known: part of the thing may be in the other file |

Loose faces that share a corner are one body; faces that share none with
them are another. An xref is AutoCAD's own word, and Bind is its word for
bringing one into the file (AutoCAD's help, "Bind converts the objects in
the xref into a block reference").

29. `row.dwg --as fixture`: width 299 in, depth 1 in, height 1 in, Assumed.
    The reply says "the file holds 150 bodies, and the sizes are of the box
    round all of them".
30. `row-damaged.dwg --as fixture`: refused, nothing written, the job the
    same byte for byte: "the file is damaged (it fails its own check): save
    it again from the program that made it". Today it is taken, width 302
    in.
31. `row-damaged-2000.dwg --as fixture`: refused in the same words. Today
    it is taken, width 340 in.
32. `box-and-stray-face.dwg --as fixture`: width 24 in, depth 18 in, height
    34 1/2 in. The reply says "left out of its sizes: 1 face of no size".
    Today: width 5000 in.
33. `box-and-stray-point.dwg --as fixture`: width 24 in, depth 18 in,
    height 34 1/2 in. The reply says "left out of its sizes: 1 point no
    face uses". Today: width 500 in.
34. `two-face-boxes.dwg --as fixture`: width 124 in, depth 18 in, height 34
    1/2 in, and "the file holds 2 bodies, and the sizes are of the box
    round all of them". Today the line is not said.
35. `box-and-xref.dwg --as fixture`: an item is made; width, depth and
    height are each Unknown, "1 xref not read: bind it in the CAD program
    and save". Today: 24 in, 18 in, 34 1/2 in and no word of the xref.

Red before the mend: 29 (the line of 150 bodies) to 35. Green after.

## The words (call 327)

The judge's words of call 325, ruled sentence by sentence in call 327.
Nine more made-up files, and two the script makes:

| file | what it holds | by hand |
|---|---|---|
| `tiny.dwg` | AutoCAD 2010, inches stated: a box 0.00004 in each way | under a ten-thousandth each way: no size |
| `sheet-only.dwg` | AutoCAD 2010: the box 24 x 18 x 34.5 on a layout sheet, nothing in model space | no item |
| `lines-and-sheet-body.dwg` | AutoCAD 2010: one line in model space, the box on a layout sheet | no item |
| `hidden-face.dwg` | AutoCAD 2010, inches stated: the box in a block, and in the block a face 200 x 90 hidden in the CAD program | the box alone: 24; 18; 34.5 |
| `box-and-empty-mesh.dwg` | AutoCAD 2010, inches stated: the box, and a mesh with no points | the box alone: 24; 18; 34.5 |
| `box-yd.dwg` | AutoCAD 2010, yards stated: 0.6667 x 0.5 x 0.9583 | x 36: 24; 18; 34.5 |
| `box-dm.dwg` | AutoCAD 2010, decimetres stated: 6.096 x 4.572 x 8.763 | x 100/25.4: 24; 18; 34.5 |
| `box-usft.dwg` | AutoCAD 2010, US survey feet stated: 1.999996 x 1.499997 x 2.874994 | x 12.000024: 24; 18; 34.5 |
| `cut-past-model.dwg` | the first 5,225 bytes of `box-faces-in.dwg` (5,325): cut after its model | no size vouched for |

36. `tiny.dwg --as fixture`: an item is made; width, depth and height are
    each Unknown, "its body is under 0.0001 in in that direction (the
    file's x)", and y, and z. Today: "its body is flat in that direction".
37. The script copies `box-faces-in.dwg` as `box.pdf` and as `box` (no
    ending). `kind` says of each "a maker's model", as it says of the file
    under its own name. `import maker-model` of each: width 24 in, depth 18
    in, height 34 1/2 in. Today: `kind box.pdf` says "DWG is a closed
    format this program cannot read"; `kind box` says "not a kind BuildOS
    reads"; the import of each says "it is not an IFC file this can read".
38. The script writes a file that begins "AC1009" (a DWG saved before
    Release 13) as `old.dwg`. `kind` says "not read: the file is a DWG
    saved before AutoCAD Release 13, which is not read: save it as AutoCAD
    2004 or later". The import refuses in the same sentence and the job is
    byte for byte what it was. Today: `kind` says "a maker's model"; the
    import says "saved in a year that is not read (AC1009): save it as
    AutoCAD 2000 or later".
39. `sheet-only.dwg --as fixture`: refused, the job byte for byte: "nothing
    is in model space (1 layout sheet left out): put the body in model
    space in the CAD program and save". Today: "nothing in the file was
    read (1 layout sheet left out): save it again from the program that
    made it".
40. `lines-and-sheet-body.dwg --as fixture`: refused, the job byte for
    byte: "the file is a drawing, not a model: 1 line, and no body (1
    layout sheet left out)". Today the sheet is not said.
41. `hidden-face.dwg --as fixture`: width 24 in, depth 18 in, height 34 1/2
    in. The reply says "left out, hidden: 1 face" and nowhere "on layers
    not shown". Today: "left out, on layers not shown: 1 face".
42. `box-and-empty-mesh.dwg --as fixture`: width 24 in, depth 18 in, height
    34 1/2 in, Assumed. The reply says "left out of its sizes: 1 mesh of no
    size". Today the three sizes are Unknown, "1 mesh with no points not
    read: export the model as STEP or OBJ".
43. `mesh-ac1015.dwg --as fixture` (step 12's file): the reply says "1
    mesh, not vouched for" and nowhere "1 mesh read". The three sizes are
    Unknown as in step 12.
44. `box-yd.dwg`, `box-dm.dwg`, `box-usft.dwg`, each `--as fixture`: width
    24 in, depth 18 in, height 34 1/2 in, Assumed. Each size's source ends
    "the file states yards", "the file states decimetres", "the file
    states US survey feet". Today the three sizes of each are Unknown,
    "states a length unit that is not read".
45. `cut-past-model.dwg --as fixture`: an item is made; the three sizes are
    Unknown, "1 damaged part of the file not read: save it again from the
    program that made it". Today the sentence ends "export the model as
    STEP or OBJ".

The sentence a DWG is refused with as a plan is `demos/dxf.sh` step 6
(call 327 point 3).

Red before the mend: 36 to 45. Green after. Steps 1 to 35 say what they
said.

## What the second judge found (call 331): five steps more

A second cold judge (`research/judgment-dwg-1212b.md`) found the first
judge's wrong sizes gone (2,760 damaged files, none taken with a wrong
size) and these. Three more made-up files, forty in all.

| file | what is in it | by hand |
|---|---|---|
| `face-set-at-no-size.dwg` | the box of six faces, and a block holding one 10 by 10 face, set at (5000, 0, 0) at a scale of 0 each way | the face is one point once it is set: 24 x 18 x 34.5 in, 1 body |
| `mesh-in-a-row.dwg` | a block holding the box as one mesh, set as a row of 3, 30 apart | 24 + 30 + 30 = 84 x 18 x 34.5 in, 3 bodies |
| `mesh-face-no-point.dwg` | the box as one mesh, one face of it naming point 99 of a mesh of 8 | the mesh is damaged: no size is given from it |

46. `face-set-at-no-size.dwg --as fixture`: width 24 in, depth 18 in, height
    34 1/2 in, Assumed. The reply says "left out of its sizes: 1 face of no
    size" and has no line of bodies. **A face is of no size as it stands in
    the model, after every block it is in is set.** Today: width 5000 in,
    "the file holds 2 bodies".
47. `mesh-in-a-row.dwg --as fixture`: width 84 in, depth 18 in, height 34
    1/2 in, Assumed, and "the file holds 3 bodies, and the sizes are of the
    box round all of them". **A mesh set more than once is a body each
    time**, as loose faces are. Today the sizes are right and the line is
    missing.
48. `mesh-face-no-point.dwg --as fixture`: an item is made; width, depth
    and height are Unknown, "1 damaged part of the file not read: save it
    again from the program that made it" (call 327, point 10). **A mesh
    with a face that names a point it does not hold is a damaged part.**
    Today: 24 x 18 x 34 1/2 in and "1 mesh read", the face dropped without
    a word.
49. The script writes `box-faces-in.dwg` with its first six bytes as
    "AC1099" (a year no program has written), named `later.dwg`. `kind`
    says what the import says, and the import says: "the file is a DWG
    saved in a year that is not read (AC1099): save it as AutoCAD 2004 or
    later". Nothing is written. **`kind` says of every DWG the reader
    refuses by its first six bytes what the import says, and the year
    advised is one year everywhere: 2004.** Today `kind` says "a maker's
    model" and the import advises 2000.
50. The script writes a file `not-a.dwg` that holds the words "AC10AB and
    words" and a file that begins "AC1009", and brings each in as a plan
    (`drawing`, on a level). The first: "the file is not what its ending
    says: it is not written as a DWG file", as `kind` says of it. The
    second: "... is an AutoCAD drawing (DWG, before Release 13). To trace
    over it, save it as a DXF in the CAD program (Save As, DXF) and bring
    that in". **The plan's road asks the same question of the first bytes
    as the other two, and names a year as the reader does** ("Release 13",
    "Release 14"). Today the first is called an AutoCAD drawing and the
    second "(DWG, version AC1009)".

Red before the mend: 46 to 50. Green after. Steps 1 to 45 say what they
said.

## What the third judge found (call 335): one step more

`research/judgment-dwg-1212c.md`. Steps 46 to 50 hold. One made-up file
more, forty-one in all.

51. `face-flattened-to-a-line.dwg --as fixture`: the base cabinet's six
    faces, and a block holding one face 10 by 10 set at (5000, 0, 0) at a
    scale of 0 across and 1 the other two ways: as it stands the face is a
    line 10 in long, 5000 in from the cabinet. By hand: width 24 in, depth
    18 in, height 34 1/2 in, one body (no line of bodies), and "left out of
    its sizes: 1 face of no size". (Call 335: width 5000 in and "the file
    holds 2 bodies".)

Red before the mend: 51. Green after. Steps 1 to 50 say what they said.

**Files cut short, counted** (call 325, point 7; the second judge's sweeps
on the programs of c9e9435): no cut gave a wrong size. A file cut by up to
about 128 bytes off its end still reads whole with right sizes (128 of the
last 200 cuts of the 2004, 2010 and 2018 files and of the 2013 file of
blocks; 213 cuts of the 2007 file); the 2000 file's cuts off its end come
in with sizes Unknown. What is lost in those bytes is not the model.

## Not in this piece

A DXF file. A DWG written out. A DWG of plans brought in as a plan to trace
over (it is a drawing; this piece reads a model). The window's entry under
Bring in, which waits with the OBJ and STEP entry for the words' lane to
leave those files. A solid in a DWG (step 11 says so to the person).
