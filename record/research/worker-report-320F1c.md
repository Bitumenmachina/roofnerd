# Worker's report: contract 320F1c (a maker's DWG model as an item)

Handed back 2026-12-12. Written down here by the lead from the worker's own
text (the worker's report file was not written). The worker built in its own
copy of the tree; nothing was committed by it. What the lead ran and ruled is
call 322.

## What the worker ran

| check | result |
|---|---|
| `cargo test -p plumbline-bodies -p plumbline-files -p plumbline` | before 175 passed; after 193 passed, 0 failed |
| `cargo build -p plumbline-app` | passes |
| `demos/maker-dwg.sh` | every step passed; red at step 1 on the programs of before ("not a kind BuildOS reads") |
| `demos/maker-shape.sh`, `demos/kind.sh` | passed |
| the three gates, `tools/licenses.sh`, `tools/portmap.sh` | pass |

18 new tests: 14 in `crates/bodies/tests/dwg.rs`, 4 in
`crates/cli/tests/makerdwg.rs`. No test that was there is changed, removed or
renamed. The build gained `cadkit-dwg` 0.5.8 and `cadkit-core` 0.5.8, both MIT
OR Apache-2.0, and nothing else.

## How it reads a DWG

- The reader's answer gains one part, what only a DWG says (the year saved
  as, meshes, blocks, sheets, what was left out, meshes of an early year). A
  saved job is unchanged.
- Its own walk of the model: sizes from the points of 3D faces and meshes
  only, each block placed by the reader crate's own placement (which lays a
  tilted block by AutoCAD's rule), a block in a block followed. The reader's
  own box is not used.
- The notes are one table (`NOTES` in `crates/bodies/src/dwg.rs`).
- Bodies are counted as each mesh in the model, each block set that gives a
  point, and the loose 3D faces together as one.

## Every new sentence a person reads

1. "(DWG saved as AutoCAD 2000, the file states inches)" in the first line of
   the reply. Years named: Release 13, Release 14, 2000, 2004, 2007, 2010,
   2013, 2018.
2. "6 faces read", "1 mesh read", "6 faces read, in 1 block set in the model".
3. "the file holds 2 bodies, and the sizes are of the box round all of them".
4. "not the thing, and left out of its sizes: 2 lines, 1 circle, 1 text, 1
   label and 1 construction line".
5. "1 sheet for printing was left out: what is on it is not the thing".
6. "1 solid is in the file, and a solid in a DWG is not read: export the model
   as a mesh or as STEP".
7. "{things} could be part of the body and was not read: export the model as a
   mesh or as STEP" (region, body, surface, mesh of the newer kind, proxy
   object, thing named X, mesh with no points, block that could not be found
   or followed, damaged part of the file).
8. "a mesh in a DWG saved as AutoCAD 2000 is not vouched for: save it as
   AutoCAD 2004 or later".
9. "the file is a drawing, not a model: 8 lines and 1 circle, and no body".
10. "nothing in the file was read: save it again from the program that made
    it".
11. "the file is not a whole DWG file, or it is damaged: save it again from
    the program that made it (the reader's words)".
12. "the file is more than is read at once: save the thing alone in a file of
    its own".
13. "the file is a DWG saved in a year that is not read (AC1009): save it as
    AutoCAD 2000 or later".
14. In `kind`: "the file is not what its ending says: it is not written as a
    DWG file (AC10 and two digits first)".
15. On import of a file ending `.dwg` that is not one: "...; save it again as
    a DWG file, or give it the ending of what it is".
16. A unit stated and not read: "the file states a length unit that is not
    read (yards)".

## Where the page was not built as written

- 34.5 in is shown "34 1/2 in": the program shows a length that is a whole
  sixteenth that way today, and any other in decimals. No display code was
  changed; the script and the tests check "34 1/2 in".
- Step 13's refusal does not hold the words "no item was made", as a STEP
  refusal does not; no item is made and the job is byte for byte.

## The worker's own choices, for the lead

- A mesh in a file saved as Release 13 or 14 is treated as one in a 2000 file.
- A part of the file the reader warns it could not read costs the file its
  sizes; a warning of a kind not read does not (that is the two cases of call
  320).
- Bodies on layers that are off or frozen are taken in.
- A tilted block's place is given to the reader crate's placement as the file
  has it; none of the four block files could show whether that is right for a
  tilted block set away from the origin.

## Not right, and not touched

The first line of `crates/bodies/src/lib.rs` still says "an OBJ file or a STEP
file". The reader program's own line "the reader reads obj or step, not ..."
is as it was. Five warnings in the window's crate and one of a crate to come
were there before.

## Second part: the mend of contract 320F1c-fix (handed back 2026-12-12)

Written by the lead from the worker's hand-back (a worker cannot write a
file here). The worker's own words are kept where they are figures or
sentences of the program.

**Its results, by its own run in its copy of the tree.**

- Tests of the three crates (`plumbline-bodies`, `plumbline-files`,
  `plumbline`): 197 passed, 0 failed (175 before the piece; 193 after the
  first round). Three tests added in `crates/bodies/tests/dwg.rs` (17 now),
  one in `crates/cli/tests/makerdwg.rs` (5 now).
- `cargo build -p plumbline-app` passes.
- `demos/maker-dwg.sh`: every step, 24 and 25 among them (step 24: 74 1/2 x
  34 x 34 1/2 in, 2 bodies, the placement not touched; step 25: 24 x 18 x
  34 1/2 in and "left out, on layers not shown: 7 faces"). Red at step 1 on
  the programs of before.
- `demos/maker-shape.sh` and `demos/kind.sh` pass. The three gates,
  `tools/licenses.sh` and `tools/portmap.sh` pass.

**What it mended.**

1. What is not shown: a thing made not to show, or on a layer that is off
   or frozen. Inside a block, a thing on layer 0 takes the layer of the
   block it is set in. A face, a mesh or a block not shown is left out and
   counted; a block is left out whole (call 323 rules otherwise for a layer
   that is only off). A not-shown thing that could be part of the body is
   left out and counted and does not cost the sizes (its own step past the
   contract; call 323 point 2 lets it stand). A file whose bodies are all
   not shown is refused (call 323 point 3 gives it its own sentence). The
   reader's answer gains `Dwg.hidden`, with a default; no saved job moves.
2. More notes in the one table, with `note_words(name)` and a test at the
   table: MULTILEADER and MLEADER (leader); ARC_DIMENSION and
   LARGE_RADIAL_DIMENSION (dimension); HELIX (spiral); LIGHT, CAMERA, SUN;
   GEOPOSITIONMARKER (position marker, its word); SECTIONOBJECT (section
   plane, its word); PDFUNDERLAY, DWFUNDERLAY, DGNUNDERLAY (underlay).
3. The lines that named only OBJ and STEP name DWG.

**Each sentence that changed.**

| was | now |
|---|---|
| not the thing, and left out of its sizes: ... | left out of its sizes: ... |
| 1 sheet for printing was left out: what is on it is not the thing | 1 layout sheet left out |
| 1 solid is in the file, and a solid in a DWG is not read: export the model as a mesh or as STEP | 1 solid not read: export the model as STEP or OBJ |
| {things} could be part of the body and was not read: export the model as a mesh or as STEP | {things} not read: export the model as STEP or OBJ |
| mesh of the newer kind | mesh object |
| ...it is not written as a DWG file (AC10 and two digits first) | ...it is not written as a DWG file |

New: "left out, on layers not shown: 7 faces"; the drawing's refusal with
what was left out after it.

**Files it changed.** `crates/bodies/src/dwg.rs`, `lib.rs`, `apart.rs`,
`bin/plumbline-body-reader.rs`; `crates/files/src/body.rs`, `kind.rs`;
`crates/bodies/tests/dwg.rs`, `crates/cli/tests/makerdwg.rs`;
`demos/maker-dwg.sh`.

**Not right, and not touched (its words).** A line, circle or polyline
drawn with a thickness is still counted with the lines. The doc comment of
`Body.unread_first` describes OBJ's use only (in the second mend).

**The lead's reading** (call 323): no test removed or renamed; four asserts
moved to the ruled words, each stricter. The lead's own run of it is owed
(a window run held the machine when it came back).

## Third part: the second mend, contract 320F1c-fix2 (handed back 2026-12-12)

Written by the lead from the worker's hand-back.

- Tests of the three crates, its own run: 201 passed, 0 failed (197 after
  the first mend). Three tests added in `crates/bodies/tests/dwg.rs` (20
  now), one in `crates/cli/tests/makerdwg.rs` (6 now).
- `demos/maker-dwg.sh` through step 28: step 26 24 x 18 x 34 1/2 in and
  "left out, on layers not shown: 6 faces"; step 27 the same sizes and "1
  block"; step 28 refused, the job byte for byte what it was.
  `demos/maker-shape.sh`, `demos/kind.sh`, the gates, the licences and the
  port map pass.
- The reader: a block set on a frozen layer, or made not to show, is left
  out whole; on a layer only switched off it is walked, its parts on layer
  0 taking that layer. A block counts among the blocks only if it gave the
  sizes a point (it was so already).
- One sentence changed: "the file is a drawing, not a model: no body (left
  out, on layers not shown: ...)" is "nothing in the file is shown (left
  out, on layers not shown: ...)".
- Files: `crates/bodies/src/dwg.rs`, `lib.rs` (a doc comment),
  `crates/bodies/tests/dwg.rs`, `crates/cli/tests/makerdwg.rs`,
  `demos/maker-dwg.sh`.
- Not right, not touched (its words): thickness, as before; no file shows a
  block on layer 0 inside a block on a layer that is only off.

## Fourth part: contract 320F1c-fix3 (the wrong sizes of call 325), handed back 2026-12-12

Written by the lead from the worker's text. The worker's results are its
own; the lead's run is in `DECISIONS.md`.

**What it changed.** `crates/bodies/src/dwg.rs`: a file whose reading warns
of a failed check (an object's or a section's) is refused before anything
is walked; a mesh's point goes into the sizes only if a face uses it, the
others counted; a 3D face, or a face of a mesh, whose corners are all one
point is left out and counted; loose 3D faces are joined into bodies by
their corners (after the blocks' turns and stretches, in inches at four
places); an insert whose block is an xref is a thing not read ("xref",
"xrefs"), or "1 block" where its layer is frozen or it is made not to show.
`crates/bodies/src/lib.rs`: the DWG's facts gain a count of xrefs (not in
the saved job). `crates/files/src/body.rs`: where every thing not read is
an xref the reason is "1 xref not read: bind it in the CAD program and
save" ("bind them" for more); "the file holds N bodies" alone where no
size is given, for a DWG. Five new tests in `crates/bodies/tests/dwg.rs`,
one in `crates/cli/tests/makerdwg.rs`; steps 29 to 35 in
`demos/maker-dwg.sh`. No test removed, renamed or made easier; steps 1 to
28 untouched.

**What it ran, by its own account.** Red first, on the reader of before
with the new steps: steps 1 to 28 pass, twenty checks of steps 29 to 35
fail (302 in, 340 in, 5000 in, 500 in, no line of bodies, no word of the
xref). Green after: `demos/maker-dwg.sh` passes through step 35; the whole
output of steps 1 to 28 is the same as before, so no earlier step gained or
lost the line of bodies. `cargo test -p plumbline-bodies -p
plumbline-files -p plumbline`: 207 passed, 0 failed (201 and 6 new). The
three gates, the licences and the port map (477 items) pass;
`demos/maker-shape.sh` passes; `demos/kind.sh` not run.

**The real files under the check.** None trips it: the two makers' files,
the three AutoCAD 2000 samples, the Release 11 sample, the three Release 14
samples. Their replies are as before but for the sample of a solid and a
region, which now says "the file holds 2 bodies" alone. Of the 35 files in
`demos/maker-dwg/` only the two damaged rows are refused by it.

**The judge's cut sweeps, run again.** The counts of cuts still read as
whole are the judge's own, unchanged: 3 of 144, 4 of 180, 6 of 311, 5 of
316, 6 of 321, 235 of 863 (the 2007 file), and of the rows 1 of 201, 1 of
201, 31 of 201 (2007), 1 of 202, 1 of 201. No cut gives a wrong size: each
item made gives the hand figure or Unknown; every other cut is refused. The
file's own check does not catch a file cut short: the reader does not warn
on those cuts.

**Not right, not touched.** An xref on a layer that is only off is counted
as an xref not read (sizes Unknown), not walked; no file tests it. A mesh
with points and no faces now gives no point to the sizes, and alone is
refused as nothing read; no file tests it. The line of bodies without sizes
is the DWG's only: OBJ and STEP still say the longer line where no size is
given. Two things that touch at a corner are one body, as ruled.

## Fifth part: contract 320F1c-fix4 (the words of call 327), handed back 2026-12-12

In the worker's copy with a build folder of its own; no demonstration run
while a window demonstration ran.

**Changed.** `crates/bodies/src/dwg.rs`: the sentence for a DWG saved before
Release 13, refused before the year is looked up (a code not known keeps
its words); "nothing is in model space (1 layout sheet left out): ..." where
nothing is read and there is a sheet; the drawing refusal ends with its
sheets; a count of things hidden by their own mark, apart from what a layer
leaves out; a mesh with no points counted and said "1 mesh of no size"; the
count of damaged parts kept; yards, decimetres and US survey feet read.
`crates/bodies/src/lib.rs`: three units with 36, 100/25.4 and 12.000024,
the centimetre written 10/25.4; `format_of` takes a file that begins as a
DWG under any ending. `crates/files/src/body.rs`: the damage's advice where
only damaged parts are unread; "under 0.0001 in in that direction"; "N
mesh(es), not vouched for"; "left out, hidden: ...". `crates/files/src/kind.rs`:
a file of an ending not known is opened for its first six bytes only; a DWG
under any ending is answered as one; one saved before Release 13 is "not
read" in the import's sentence. `crates/files/src/bring.rs`: the check
through `kind` for a `.dwg` runs only for a file not written as one.
`crates/plans/src/dxf.rs`: the one sentence. `demos/maker-dwg.sh` steps 36
to 45; `demos/dxf.sh` step 6's three lines. Tests: the Release 12 line
moved (call 327 point 4); six added in `crates/bodies/tests/dwg.rs`, two in
`crates/cli/tests/makerdwg.rs` (one holds the two readers to one figure for
in, ft, mm, cm, m, yd, dm and US survey ft).

**Red, then green.** On the program of fix3 every step from 36 to 45 failed
as the page says after "Today", and steps 1 to 35 had no failure. With the
mend the script passes through step 45. Steps 1 to 35, compared output to
output: one line differs, step 12's "1 mesh read" now "1 mesh, not vouched
for" (point 9), on which the step holds nothing. One of its own new checks
was too broad and it narrowed it before the green run (step 44 looked for
"not read" anywhere; it looks for "a length unit that is not read").

**Its checks.** 446 tests pass in the four crates (215 in the three of the
DWG road: 207 and 8). `dxf.sh`, `maker-shape.sh`, `kind.sh` pass; the three
gates, the licences and the port map (477 items) pass. No other test or
step held a changed sentence.

**The real files in scratch** (by number, sizes and counts only): no size
changed. One sample of AutoCAD 2000 says "1 face read" and "1 mesh, not
vouched for" where it said "1 face and 1 mesh read". The Release 11 sample
is "not read" to `kind` and to the import in the one new sentence.

**Its choices, kept (call 327, as built).** The centimetre as 10/25.4; the
joined form of a refusal with both left-out lists; "yd", "dm", "US survey
ft" as the short words.

**Not right, and not touched.** A file holding only a face of no size or an
empty mesh is refused as "nothing in the file was read" without naming it.
A DWG saved before Release 13 under an `.obj` or `.step` ending has the OBJ
and STEP advice added to its sentence.
