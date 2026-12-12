# Judgment: a maker's DWG model brought in as an item (piece F1c), cold

A judge (Opus) that did not build it, on programs frozen from the tree of
59c4b54, 2026-12-12. It built nothing, wrote only in a scratch folder of its
own, and worked every size by hand before reading a file. Its report came
back as text and is written here by the lead the turn it arrived; what is
decided about it is `DECISIONS.md` call 325. Every file it made is made up
(boxes and rows of cubes). Its files and the scripts that made them stay in
scratch; those that became demonstration files are in `demos/maker-dwg/`.

## Findings, worst first

**F1. A wrong size given as right: a file damaged by one bit is read as
whole.** A row of 150 cubes of 1 in, one every 2 in (900 3D faces; by hand
299 x 1 x 1 in), with one bit turned. The program, on five such files: width
340 in; width 302 in; depth 1.0392 in; height 1 1/2 in; width 299.0001 in.
Each Assumed, "the file states inches", nothing said of damage. LibreDWG's
`dwg2dxf` reports a failed check on the same files (1, 47 and 8 objects) and
none on the undamaged ones. The reading crate does warn (an object's check
fails; a section's check fails) and `damage()` in `crates/bodies/src/dwg.rs`
counts only warnings whose name holds error, missing, truncated, out_of_file
or no_model_space, so these are thrown away. The file carries its own check
and the program does not read it.

**F2. A wrong size given as right: a point no face uses is in the extent.**
The box as a polyface mesh with one point at (500, 0, 0) that no face uses:
by hand 24 x 18 x 34.5; the program gives width 500 in, "1 mesh read", no
word. The OBJ road leaves such points out and says so; the DWG road takes
every point.

**F3. A wrong size given as right: a face of no size far away sets the
width.** The box of six faces and one 3D face whose four corners are all at
(5000, 0, 0): by hand 24 x 18 x 34.5; the program gives width 5000 in, "7
faces read", Assumed, no word.

**F4. Not said: two things of loose 3D faces are one.** Two boxes of faces
at x 0 to 24 and 100 to 124: 124 x 18 x 34.5 is given and the line "the file
holds 2 bodies" is not (it is, for two meshes). Loose faces are all counted
as one body. Loose 3D faces are the commonest way a maker's file holds a
thing.

**F5. Not said: an outside reference (xref).** The box and an xref to
another file set at (50, 0, 0): 24 x 18 x 34.5, "6 faces read", nothing
about the xref.

**F6. Taken where the page says refused: a file cut short reads as whole.**
A 2007 file of 19,840 bytes cut anywhere from 14,452 bytes up; a 2004 file
cut by 2 to 113 bytes; 2010, 2013 and 2018 files cut by up to about 120
bytes: each reads as whole, sizes right, no word. In every sweep the sizes
were never wrong.

**F7. Said wrong: a tiny body is called flat.** A box 0.00004 in each way:
all three "its body is flat in that direction". It is not flat; the size
was rounded away at four places.

**F8. Said wrong: one file is called two ways by its ending.** `kind` on a
DWG named `.pdf`: "is an AutoCAD drawing (DWG, AutoCAD 2000). DWG is a
closed format this program cannot read. Open it in the CAD program and save
it as a DXF ..." (`crates/plans/src/dxf.rs`). Named `.dwg`: "a maker's
model". `import maker-model` of the `.pdf` copy or of a copy with no ending:
"it is not an IFC file this can read (not a STEP file: it has no HEADER
section)". `kind` also says "a maker's model" of the drawing-only file, the
cut file, a Release 12 file and a 17-byte text file that begins "AC1015".

**F9. Said wrong: a line about sizes where there are none.** On a file of a
solid and a region: "the file holds 2 bodies, and the sizes are of the box
round all of them", with all three sizes Unknown.

**F10. Said wrong, three smaller.** A body only on a layout sheet: "nothing
in the file was read (1 layout sheet left out): save it again from the
program that made it" (it was read; saving again changes nothing). Lines in
the model and a body on a sheet: "the file is a drawing, not a model: 1
line, and no body", the sheet not said. A Release 12 file: "save it as
AutoCAD 2000 or later", though Release 13 and 14 are read.

**F11. Words.**
- A face made not to show (not by its layer) is said "left out, on layers
  not shown: 1 face".
- "1 thing named 3DFACE and 1 damaged part of the file not read: export the
  model as STEP or OBJ" (from the damaged files): a software name, and the
  advice is wrong for damage.
- "1 mesh with no points not read: export the model as STEP or OBJ".
- The AutoCAD 2000 mesh file says "1 mesh read" beside three "not vouched
  for" lines.
- "states a length unit that is not read (yards)", and decimetres and US
  survey feet: each converts plainly; with `--unit` refused on such a file
  the person has no way to give a size but `measure`.
- A fixture placed from a model file reads "(as its sheet says; not yet
  checked)": there is no sheet.
- One size is "24 in" on the import and "2' 0\" wide" on the place.
- A face of 300,000,000 mm is taken as "11811023.622 in" wide: no thousands
  mark, three places, no word.

## What held

- All 21 of the page's files give the page's figures and refusals word for
  word.
- Its own block files, each as worked by hand: a block set in rows and
  columns 3 by 2 (84 x 43); the same turned a quarter and stretched by 2 (43
  x 168: the spacing turns and does not stretch, as AutoCAD has it);
  mirrored and turned 30 degrees (29.7846 x 27.5885); a block in a block
  stretched unevenly (18 x 144); tilts up y and down z; a block's base
  point; a body far from the origin in mm; sizes of 0.0004 in; cm, m and
  ft; mile, yard, micro-inch, decimetre and US survey foot said and left
  Unknown.
- Sixty random block files (blocks in blocks with random base points,
  turns, stretches, mirrors, tilts, rows and columns with negative spacing):
  all sixty match its own matrix reader to four places. ezdxf's
  `virtual_entities` differs on fifteen of them (a block in a block
  stretched unevenly and turned: ezdxf approximates a sheared block), so
  ezdxf is not a sound second reader for those.
- Layers: a frozen block in a block; a block on layer 0 inside a block on a
  layer that is only off (the case call 323 had no file for); frozen and
  off at once; layer 0 off; a body on layer 0 in a block on layer 0: each as
  by hand, at 2004 and 2018. A solid on a frozen layer is left out and the
  sizes given. A region that shows makes the sizes Unknown. Labels and
  paragraphs of text are counted.
- A block set 20,000 by 20,000 times is refused as more than is read;
  310,000,000 mm is refused as more than a job holds.
- A second import of the same name, in any case of letters, is refused and
  the job is the same byte for byte. `--unit` on a file that states one is
  refused; on a file with none, ft and mm give the right sizes. No `--as` is
  refused.
- Placed twice, counted ("2 fixtures"), the estimate says nothing is priced
  on 2 things, `check` says saving back writes the same file.
- The real files in scratch read as call 322 says (the first reads the sizes
  its own second reader works out), but that the Release 14 sample with a
  leader is now refused as a drawing, as call 323 meant.

## What it ran of the page, and did not

Ran, each as the page says: steps 1 to 18 (18: `check`'s write-back only)
and 20 to 28. Not run: step 19 (the sample house, `demos/maker-shape.sh`)
and the script `demos/maker-dwg.sh` itself.

## Sentences an estimator with no software background would not trust

- "1 thing named 3DFACE and 1 damaged part of the file not read: export the
  model as STEP or OBJ"
- "the file states a length unit that is not read (yards), so its sizes are
  not given"
- "a mesh in a DWG saved as AutoCAD 2000 is not vouched for: save it as
  AutoCAD 2004 or later", beside "1 mesh read"
- "its body is flat in that direction (the file's x)", of a box that is not
- "nothing in the file was read (1 layout sheet left out): save it again
  from the program that made it"
- "DWG is a closed format this program cannot read ... save it as a DXF",
  against "a maker's model" on another reply
- "it is not an IFC file this can read (not a STEP file: it has no HEADER
  section)", of a DWG
- "the file holds 2 bodies, and the sizes are of the box round all of them",
  with no sizes
- "(as its sheet says; not yet checked)", of an item from a 3D file
- "taken as standing on z: across x, front to back y, up z (say --up y for a
  file that stands on y)"
- "the file is a drawing, not a model: 1 line, and no body", the body being
  on a layout sheet
- "11811023.622 in"
