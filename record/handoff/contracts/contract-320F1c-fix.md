# Contract 320F1c, the fixes of call 322

The DWG import is built and is a checkpoint, not accepted (call 322). Read
call 322 in `DECISIONS.md`, then `demos/maker-dwg.md` again (it has two new
paragraphs, two new files and steps 24 and 25; its sizes now read "34 1/2 in"
as the program shows them). The first contract's rules all stand
(`contract-320F1c.md`): the files you may touch, no test removed, renamed,
skipped or made easier, nothing of OBJ or STEP moved, no commit.

## What is mended

1. **What is not shown is not the thing** (page, step 25;
   `demos/maker-dwg/box-and-hidden.dwg`). A face or a mesh on a layer that is
   off or frozen, or made not to show, is left out of the sizes and counted;
   a block set on such a layer, or made not to show, is left out whole and
   counted as a block. Inside a block, a thing on such a layer is left out
   too. The reply says it in one line, by count: "left out, on layers not
   shown: 7 faces" (and "1 mesh", "1 block" where they are). Today the file
   reads 100 in x 60 in x 60 in; it is 24 in x 18 in x 34 1/2 in. A file
   whose bodies are all on layers not shown has no body: it is refused as a
   drawing is, and the refusal says how many were left out on layers not
   shown.
2. **Step 24** (`block-tilted-away.dwg`): it reads right today (74 1/2 in x
   34 in x 34 1/2 in; the lead ran it). Put it in the script and the tests.
3. **More notes** in the one table: MULTILEADER and MLEADER (a leader),
   ARC_DIMENSION and LARGE_RADIAL_DIMENSION (a dimension), HELIX (a line of
   its own kind: say "spiral"), LIGHT, CAMERA, SUN, GEOPOSITIONMARKER,
   SECTIONOBJECT, PDFUNDERLAY, DWFUNDERLAY, DGNUNDERLAY (say "underlay").
   A sample file saved as Release 14 with one MULTILEADER and no body came in
   as an item with no sizes; it is a drawing and is refused as one. Add a
   test at the table: each of these names is a note.
4. **The words**, each cut to what it must say (call 322, point 4):
   - "left out of its sizes: 2 lines, 1 circle, 1 text, 1 label and 1
     construction line" (was "not the thing, and left out ...");
   - "1 layout sheet left out of its sizes" / "N layout sheets left out of
     their sizes" is wrong twice over: say "1 layout sheet left out" / "N
     layout sheets left out" (was "1 sheet for printing was left out: what is
     on it is not the thing");
   - "1 solid not read: export the model as STEP or OBJ" (was "1 solid is in
     the file, and a solid in a DWG is not read: export the model as a mesh
     or as STEP");
   - "{things} not read: export the model as STEP or OBJ" (was "... could be
     part of the body and was not read: export the model as a mesh or as
     STEP"); "mesh of the newer kind" is "mesh object", AutoCAD's own word
     for it;
   - in `kind` and in the reader: "the file is not what its ending says: it
     is not written as a DWG file" (the brackets and what was in them go).
5. `crates/bodies/src/lib.rs`'s first line and the reader program's own line
   name DWG with OBJ and STEP.

## Not this round's

A line, a circle or a polyline drawn with a thickness (a surface in the old
way of drawing in 3D): it is counted with the lines and left out, and that is
said in STATUS as not right. Do not build it.

## Where and how

In your own copy of the tree, which the lead has brought to the checkpoint
commit (your work is in it; `git status` is clean before you start). The
machine's rules of your brief stand. Done when: the tests of the three crates
pass (say the counts), `demos/maker-dwg.sh` passes with steps 24 and 25,
`demos/maker-shape.sh` and `demos/kind.sh` pass (`kind.sh` needs the two
example programs beside the programs it runs: `examples/made-up-scan-files`
and `examples/taken-by`), the three gates, `tools/licenses.sh` and
`tools/portmap.sh` pass. Hand back as text: files changed, counts, each
sentence that changed word for word, anything not right that you did not
touch.
