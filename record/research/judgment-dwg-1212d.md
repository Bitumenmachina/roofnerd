# Judgment: a maker's DWG or OBJ model as an item, fourth and last narrow reading (piece F1c, mend fix6)

2026-12-12. A Sonnet judge that did not build it and had not read it
before, cold, on frozen programs: NEW is the mend (the programs of
daa7e2c's code), OLD the third mend (7b8b81d). Every expected figure was
worked by hand and written before the file was run. The files it made are
in scratch, not in the repository. What is decided about it is call 340.

**In a line:** no wrong size given as right by the mend, and no good file
the mend refuses or wrongly flags. Five findings, all low: words, or
limits that were there before.

## Findings, worst first

1. **A block at a scale of 1e-9 is not "no size", and widens the box**
   (not new: OLD and NEW the same). A 24 x 18 x 34.5 box in the model and
   a 3 x 3 x 3 block set at (500, 600, 700) with all three scales 1e-9:
   "the file holds 2 bodies, and the sizes are of the box round all of
   them", 500 x 600 x 700 in. Only an exact 0 is flattened.
2. **A file whose only body is in a block at scale 0 is refused in the
   wrong words** (new with the mend; OLD gave half a size). "nothing in
   the file was read: save it again from the program that made it": the
   file was read whole and is not damaged.
3. **A mesh set at scale 0 still counts as "read"** (the family of the
   kept F7). Sizes and "faces of no size" are right; "3 meshes read"
   counts the flattened one.
4. **A face before its points, with a group or object line between, is
   refused as "damaged"** (not new; the reader closes an object at `g`
   and `o`). The file does hold the point, later. A `usemtl` alone
   between comes in.
5. **An `l` or `p` line is passed over with no word** (as the worker
   said). Sizes and "12 triangles read" are right.

## Each point of call 335

1. **An OBJ's size is of the points its faces use: holds.** Faces first,
   negative and positive corners mixed, `v/vt/vn`, 1.2 million out, 1e9
   out: sizes right to four places and "points no face uses" counted
   right (OLD gave a depth of 128 and a height of 512 for 100 and 700 at
   1e9 out). A face naming a point the file never holds is still refused;
   a point that is no number, used, is refused; unused, left out and
   counted.
2. **The two readings held against each other: broken in neither
   direction.** No file made gave a size from differing readings, and no
   good file was called disagreeing (far out, large, tiny, in mm). The
   sentence was never seen from a file: only the test
   (`crates/files/tests/readtwoways.rs`) shows that branch.
3. **Lines and points are no faces: holds.** A box and lines counts 12
   triangles; a file of only lines or points is refused as a file with no
   faces and the job's `cksum` is as it was; an `f` of one or two corners
   is no face.
4. **A face or mesh in a block at scale 0: holds for sizes and counts.**
   In x, y, z, two, all three; nested with the outer or the inner at 0;
   a polyface mesh; a good block beside it. Every size was the good
   body's; OLD gave 500 to 900 across for most.

## What the mend may have broken

Nothing found. The four pages pass on NEW. Of 40 made-up DWG files, the
made-up OBJ files and 9 real DWG files, OLD against NEW: only the five new
OBJ files differ, each by point 1 or point 3. No real file changed by a
line.

## Does anything stand in the way of closing the piece

No.
