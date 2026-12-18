# Contract 301F1b-fix: what the judge found in the OBJ and STEP import

`research/judgment-makershape-1211.md` (eighteen findings, one that blocks),
ruled in `DECISIONS.md` call 310. The piece is not accepted until these are
built and run. Same files, same rules and same machine's rules as
`contract-301F1b.md`, in the same worktree. The page is
`/home/user/roofnerd/plumbline/demos/maker-shape.md` as the lead has changed
it in the main tree (copy it over your worktree's; do not edit it): the
"shown" column is in the program's decimals, and steps 7, 11, 12 and 13 are
new or changed.

## What is built

1. **M1, blocks. A STEP file's length unit is the one its shape's context
   names** (`GLOBAL_UNIT_ASSIGNED_CONTEXT`, the entity in its list that is a
   length unit), never the first length-unit statement in the text. A unit
   given by conversion (`CONVERSION_BASED_UNIT`) is read by its name and
   checked against the measure it is given in where that is an SI length:
   INCH is 25.4 mm, FOOT is 304.8 mm; a name and a measure that disagree
   leave the sizes Unknown and the reply says what the file gives. Where the
   file's contexts name different length units, or none can be followed to a
   unit, the sizes are Unknown and the reply says so (two units named; or the
   unit not found). New made-up file `demos/maker-shape/base-box-inch.step`
   (`base-box.step` with the unit stated as inches the usual way: the
   millimetre statement first, the inch given in it, the context naming the
   inch; numbers unchanged), and a test with the two statements in the other
   order. Step 11 of the page. Seen red on your program of before.
2. **M3.** A unit the file states and the program does not read is said in
   words ("kilometres"; or its prefix and its base word), never as the file's
   own statement; the reply's head says the file states a unit that is not
   read, not "no unit stated".
3. **M5.** An OBJ file with more than one object or group that has faces, and
   a STEP file with more than one solid: the reply says how many and that the
   sizes are of the box round all of them. Step 12.
4. **M6.** A flat body: the two sizes that are there are given, Assumed; the
   third is Unknown and says the body is flat in that direction, naming the
   file's axis. Step 13.
5. **M7, M11, M16. A refusal is one plain line first, in a builder's words,
   saying what to do, then the reader's own words in brackets**, cut to its
   message: no name of a library, no wrapper of the program's own (`Parse(`,
   `TokenizeFailed(`), no path into the source, no "exit status". At least:
   points and no faces ("there is no body to size"); a face that names a
   point the file does not have ("the file is damaged; export it again"); a
   number that was not read, a comma for a decimal point among them
   ("numbers are written with a decimal point"); a point that is not a number
   the program holds (1e308, NaN, infinity: refused, never dropped: M8); a
   STEP file not whole or damaged ("export it again from the program that
   made it"; a line number only where it is the fault's); a reader that ends
   any other way ("the reader stopped without an answer: the file was not
   read"). Only a failed allocation or the limit itself is said as the limit
   on memory.
6. **M4, M8.** Only faces make a body: a file of lines and no faces is
   refused as a file with no faces. Points no face uses are left out of the
   extent and the reply says how many were.
7. **M15.** A STEP face whose reference points to nothing is counted with the
   faces that could not be read: the three sizes are Unknown, as for a face
   that could not be meshed, because the extent could be short.
8. **M13.** The line that says which way is up was taken ("taken as standing
   on z ...") is said above the sizes, not under them.
9. **M9, M12.** `--as` with a flag after it says what `--as` takes. `--name`
   on a model written as IFC is refused with its reason beside `--unit` and
   `--up` ("a model written as IFC names its own things").
10. **The source of a STEP size says how near a curve is read**: "curves read
    to within 0.1 mm" (0.1 of the file's unit, in the file's unit's word).
11. **`demos/maker-shape.sh`** follows the page: step 7's words, steps 11 to
    13, and the hinge leaf's height checked as a number within 0.004 in of
    0.3937, not as a string of the program's.

## Left, with the reason (do not build)

M2 and M14 (an item's size in decimals where a placed thing's place is in
sixteenths): an item's size written as the trade writes it is its own piece,
the lead's, because it moves what every item shows. M10 (`kind` says a
maker's model of a file the import then refuses): `kind` reads what a file is
written as, and the import says why it cannot be read. M17 and M18 (the
counts of triangles, faces and solids): they say how much was read; their
words are piece V5's.

## Done when

Every point has a test that was red on your program of before and is green;
no test is removed, renamed or made easier (the checks of step 7 and of the
hinge leaf's height move by this contract and call 310, and are listed);
`demos/maker-shape.sh` passes steps 1 to 13; `maker-model.sh` and `kind.sh`
pass; the tests of every package but the window's pass (say each count); the
three gates, `tools/licenses.sh` and `tools/portmap.sh` pass. A new patch at
`scratch/301F1b/patch2.diff` (the whole of your worktree against 835da7a, as
the first was), and a short report: each point built or not, each test's
name, what was red before, anything you saw and did not touch. **Do not
delete anything in the shared build folder but your own test programs of
this run; if the disk is short, stop and say so.**
