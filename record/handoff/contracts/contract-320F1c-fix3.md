# Contract 320F1c-fix3: the DWG reader gives no wrong size (call 325, points 1 to 7)

The judge's first seven rulings, sizes only. Words are a later contract: do
not mend a sentence that is not named here.

## What you may touch

- `crates/bodies/src/dwg.rs`, `crates/bodies/src/lib.rs`,
  `crates/bodies/tests/dwg.rs`
- `crates/files/src/body.rs` (the reply's lines for points 2, 3, 5 and 6
  only)
- `crates/cli/tests/makerdwg.rs`
- `demos/maker-dwg.sh` (steps 29 to 35 added; steps 1 to 28 as they are)

Nothing else. No number, meaning, file format or expectation of any other
part moves. No test that is there is removed, renamed or made easier. The
page `demos/maker-dwg.md` and the files in `demos/maker-dwg/` are the
lead's: if the page is wrong, say so and stop on that point.

## The check, written first

`demos/maker-dwg.md` steps 29 to 35, with the seven files of
`demos/maker-dwg/` and their figures by hand. Each is red on today's
program (the lead saw: 302 in, 340 in, 5000 in, 500 in, no line of two
bodies, no word of the xref, no line of 150 bodies). Show them red with
your script's new steps before you mend, then green after. Steps 1 to 28
and the 201 tests of the three crates stay green and unchanged.

## What is ruled (DECISIONS.md call 325)

1. A file that fails its own check is refused, nothing written: "the file
   is damaged (it fails its own check): save it again from the program that
   made it". The reading crate's warnings of a failed check
   (`dwg.crc_mismatch`, `dwg.checksum_mismatch`) count. **Before you trust
   it, run the real files in scratch** (the two makers' files, the three
   AutoCAD 2000 samples, the Release 11 and 14 samples; the lead's brief
   names where they lie) and every file of `demos/maker-dwg/`: none that is
   whole may trip it. If one does, stop and report which warning on which
   file; do not narrow the rule to pass it.
2. A point of a mesh that no face uses is left out of the sizes and said in
   the list the reply has already: "left out of its sizes: 1 point no face
   uses" (2 points no face uses).
3. A face whose corners are all one point is left out and said in the same
   list: "1 face of no size" (2 faces of no size). A face with length and
   no area stays in.
4. Loose 3D faces that share a corner (the same point, as the file gives
   it after the block's turns and stretches, to the place the sizes are
   kept at) are one body; the count of bodies is meshes and solids as today
   and such groups of loose faces. More than one: the line the reply says
   today for two meshes. If this adds the line to the reply of any file of
   steps 1 to 28, name the step in your report and leave the page to the
   lead; do not change an earlier step's expectation yourself.
5. An xref (a block whose body is in another file) that shows is a body not
   read: the three sizes Unknown with "1 xref not read: bind it in the CAD
   program and save" (2 xrefs). With a solid as well, the list names both
   and keeps today's advice. An xref on a frozen layer or made not to show
   is left out and counted as a block is.
6. "and the sizes are of the box round all of them" is said only where a
   size is given; with no size the line is "the file holds 2 bodies".
7. When 1 to 6 are green, run the judge's cut sweeps again (its folder,
   read only, is in the lead's brief) and report, for each file swept, how
   many cuts still read as whole and whether any gives a wrong size. Mend
   nothing for it.

## How it is handed back

As text: what you changed, file by file; the red run and the green run of
steps 29 to 35; the tests' count; what the real files did under point 1;
any earlier step whose reply gained the line of point 4; the sweeps of
point 7; what you saw that is not right and did not touch.
