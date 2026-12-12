# Second judgment of the DWG piece (F1c), cold, on the programs of c9e9435 (2026-12-12)

A judge that did not build the piece and did not judge it before. It changed
nothing in the repository, built nothing and ran no window. It ran the four
pages (`maker-dwg.sh`, `maker-shape.sh`, `dxf.sh`, `kind.sh`: all pass on the
frozen programs), about 120 made-up files of its own with each size worked by
hand first, 2,760 files with one or two bits turned (12 bases, six years of
the format), six sweeps of files cut short, and the 9 real files kept in
scratch. What is decided about it is call 331.

## Findings, worst first

1. **A wrong size given as right, on the OBJ road (not the DWG reader).** An
   OBJ in metres at site coordinates: a box 0.6103 by 0.4572 by 0.8763 m set
   at (500000, 4500000, 0). By hand 24.0276 by 18 by 34.5 in. With `--unit m`
   the program says width 24.6063 in, depth 19.685 in, height 34 1/2 in, all
   Assumed, nothing said. A 24.01 in box at x = 1,000,000.3 in reads 24 in.
   The OBJ library keeps a point in single width and `crates/bodies/src/obj.rs`
   widens it afterwards. The same box in a DWG reads right.
2. **A wrong size given as right.** The six-face box plus a block holding one
   10 by 10 face, set at (5000, 0, 0) at scale 0, 0, 0 (the scale written
   into the DXF by hand; the outside converter confirms the file holds 0). By
   hand the face is a point once placed: 24 by 18 by 34.5. The program: "the
   file holds 2 bodies, and the sizes are of the box round all of them",
   width 5000 in. The test for a face of no size compares its corners before
   the block's placement. (At scale 1e-9 the same, which is the ruled sliver
   with length.) Both say "2 bodies".
3. **Not said.** A block holding a mesh box, set as an array of 3 columns 30
   apart. By hand 84 by 18 by 34.5 in, 3 bodies. The program gives the sizes
   and "3 meshes read, in 1 block set in the model", and no "the file holds 3
   bodies" line. The same array of loose faces does say 3 bodies. A mesh is
   counted a body per entity at the top, so an array is one.
4. **One file, two answers.**
   - Files named `.dwg` that are not written as one ("AC1", "AC101",
     "AC10AB", "AC1O15"): `kind` and `import maker-model` say "the file is
     not what its ending says: it is not written as a DWG file"; `drawing`
     says "... is an AutoCAD drawing (DWG). To trace over it, save it as a
     DXF ...".
   - Files beginning AC1013 or AC1099: `kind` says "a maker's model"; the
     import refuses by the first bytes, "saved in a year that is not read
     (AC1099): save it as AutoCAD 2000 or later". Against call 327 point 2's
     rule, and "2000" against the one year advised everywhere else (2004).
   - The plan road says "AutoCAD R13" and "R14" where the reader says
     "Release 13" and "Release 14", and of a file before Release 13 "(DWG,
     version AC1009)".
5. **Not done: call 325 point 7.** The count of cut files that still read as
   whole was to be written in STATUS.md and is not there. The judge's count:
   no cut ever gave a wrong size; the 2004, 2010 and 2018 rows and the 2013
   blocks file each read whole with right sizes in 128 of their last 200
   cuts (cut by up to about 128 bytes); the 2007 row in 213 cuts; the 2000
   row's tail cuts come in with sizes Unknown.
6. **Words.**
   - The reader's own words in a refusal where a file that is not a DWG
     begins "AC10" and two digits: "(unsupported: password-encrypted DWG
     data sections)" of a STEP file that was not, "(invalid data at offset
     21: ... section-locator records)", "(R2004 file header id is not ...)".
   - A DWG under another road's ending: `import ifc box.ifc` says "not a
     STEP file: it has no HEADER section"; `import spec box.pdf` "a picture
     of a sheet is read by eye"; `estimate box.json` "stream did not contain
     valid UTF-8".
   - An xref beside a solid: "1 xref and 1 solid not read: export the model
     as STEP or OBJ"; the bind is not said.
   - Six one-face meshes making one box say "the file holds 6 bodies"; loose
     faces 0.00002 apart are 2 bodies where 0.00004 apart is 1 (they sit
     either side of the rounding).
   - A mesh whose only face has no size is counted in "6 faces and 1 mesh
     read". **A mesh face that names a point the mesh does not hold is
     dropped without a word** ("1 mesh read"); the OBJ road refuses the same.
   - Unit code 22 (US survey inch) is "a unit of another kind"; code 25 (no
     such code) is "no unit stated" and `--unit` is then taken.
   - A 0.00005 in box is "0.0001 in" in a DWG and "under 0.0001 in" in an
     OBJ (finding 1's cause).

## The first judge's F1 to F11

F1 (a damaged file read as whole): gone. Of 2,760 damaged files none was
taken with a size or a count of bodies other than the whole file's; most
were refused by their own check; about 16 in 100 of the 2000-format turns
came in with sizes Unknown ("damaged part ... save it again"); many of the
2007 turns with right sizes. No whole file was refused as damaged. F2: gone
(a point inside the box is said too). F3: gone as written; still there
through a block's placement (finding 2). F4: gone for loose faces (corner,
edge, 0.00004 apart: 1 body; 0.0002 apart, blocks set twice, no unit: 2);
still there for an array of meshes (finding 3). F5: gone (one xref, two,
beside a solid, on a layer off, in a block, frozen, hidden). F6: as ruled,
never a wrong size; the count owed (finding 5). F7: gone. F8: gone for
`kind` and `import maker-model` (15 endings and none agree); still there on
the plan road and for AC1013 and AC1099 (finding 4). F9, F10, F11: gone;
what was put off to V5 still stands ("as its sheet says; not yet checked",
24 in against 2' 0", no thousands mark).

## What held

The page's 45 steps and the three other pages. Yards, decimetres and US
survey feet by hand (1 US survey foot and 1 foot both 12 in; 1,000 US survey
feet 12000.024 in); `--unit` refused where the file states its unit; every
unit not read said. 0.00005 and 0.00006 in round to 0.0001 in. Hidden: a
face, a block, hidden and on a layer off, all hidden. Sheets: two, model and
sheet. AC1000 and AC1009 refused as before Release 13 under every ending.
Nothing written on a refusal: the job unchanged after each. A DWG far from
the origin right. Brought in, placed, counted, estimated, saved and read
back the same; a second import under the same name in another case refused.

## The judge's one line

Findings 2, 3, 4 and 5 stand in the way of accepting F1c as it is; finding 1
is a wrong size on the OBJ road, outside this reader, and needs its own
ruling.
